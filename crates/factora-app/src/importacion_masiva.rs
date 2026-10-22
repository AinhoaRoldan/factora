//! Importar de una vez todas las empresas de una instalación de FactuCont.
//!
//! Cada empresa se importa exactamente igual que con [`ServicioImportacion::importar`] (una
//! empresa nueva de Factora por cada una; los ficheros de FactuCont solo se leen). Una empresa
//! cuyo NIF ya existe en Factora se **salta** (importar dos veces la misma carpeta no duplica
//! nada) salvo que se pida lo contrario, y un fallo en una no detiene a las demás.

use std::collections::HashMap;

use factora_core::empresa::ResumenEmpresa;
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::importacion::{EmpresaFactuCont, InformeImportacion, ServicioImportacion};
use crate::multiempresa::{Avance, Progreso, texto_error};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesImportacionMasiva {
    /// Carpeta de datos de FactuCont (la que contiene EMPRESA.dbf).
    pub carpeta: String,
    /// Códigos de FactuCont de las empresas a importar; sin indicar, todas.
    pub empresas: Option<Vec<String>>,
    /// Importar también las que ya existen en Factora con el mismo NIF (se crea otra empresa).
    pub incluir_existentes: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoImportacionEmpresa {
    Importada,
    /// Ya existía una empresa con ese NIF.
    Saltada,
    Fallida,
}

/// Cifras del informe de una empresa (el informe completo se obtiene importándola sola).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CifrasImportacion {
    /// Registros importados, de todos los tipos.
    pub registros: usize,
    pub omitidos: usize,
    pub descuadres: usize,
    pub avisos: usize,
}

impl From<&InformeImportacion> for CifrasImportacion {
    fn from(i: &InformeImportacion) -> Self {
        Self {
            registros: i.importados.iter().filter(|r| r.elemento != "empresa").map(|r| r.importados).sum(),
            omitidos: i.omitidos.len(),
            descuadres: i.descuadres.len(),
            avisos: i.avisos.len(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoImportacionEmpresa {
    /// La empresa tal como está en FactuCont.
    pub origen: EmpresaFactuCont,
    pub estado: EstadoImportacionEmpresa,
    /// La empresa creada en Factora.
    pub empresa: Option<ResumenEmpresa>,
    pub cifras: Option<CifrasImportacion>,
    /// Por qué se saltó o falló.
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeImportacionMasiva {
    pub carpeta: String,
    pub empresas: Vec<ResultadoImportacionEmpresa>,
    pub importadas: usize,
    pub saltadas: usize,
    pub fallidas: usize,
}

impl ServicioImportacion {
    /// Importa las empresas de la carpeta (todas o las elegidas) y devuelve un informe por empresa.
    /// Ninguna queda abierta.
    pub fn importar_todas(&self, opciones: &OpcionesImportacionMasiva, progreso: Progreso<'_>) -> Result<InformeImportacionMasiva, ErrorApp> {
        let analisis = self.analizar(&opciones.carpeta)?;
        let elegidas: Vec<EmpresaFactuCont> = analisis
            .empresas
            .into_iter()
            .filter(|e| opciones.empresas.as_ref().is_none_or(|codigos| codigos.contains(&e.codigo)))
            .collect();
        if let Some(codigos) = &opciones.empresas
            && let Some(falta) = codigos.iter().find(|c| !elegidas.iter().any(|e| &e.codigo == *c))
        {
            return Err(ErrorApp::NoPermitido { mensaje: format!("la carpeta no tiene la empresa {falta} de FactuCont") });
        }
        let mut nifs: HashMap<String, ResumenEmpresa> =
            self.empresas.listar()?.into_iter().map(|e| (e.nif.clone(), e)).collect();
        let total = elegidas.len();
        let mut resultados = Vec::with_capacity(total);
        for (hecho, origen) in elegidas.into_iter().enumerate() {
            progreso(&Avance { hecho, total, empresa: format!("{} · {}", origen.codigo, origen.nombre) });
            let nif = origen.nif.trim().to_uppercase();
            let resultado = if let Some(existente) = nifs.get(&nif).filter(|_| !opciones.incluir_existentes && !nif.is_empty()) {
                ResultadoImportacionEmpresa {
                    motivo: format!("ya existe la empresa {} · {} con este NIF", existente.codigo, existente.nombre),
                    origen,
                    estado: EstadoImportacionEmpresa::Saltada,
                    empresa: None,
                    cifras: None,
                }
            } else {
                match self.importar(&opciones.carpeta, &origen.codigo, None) {
                    Ok(importacion) => {
                        nifs.insert(importacion.informe.empresa.nif.clone(), importacion.informe.empresa.clone());
                        ResultadoImportacionEmpresa {
                            cifras: Some((&importacion.informe).into()),
                            empresa: Some(importacion.informe.empresa),
                            origen,
                            estado: EstadoImportacionEmpresa::Importada,
                            motivo: String::new(),
                        }
                    }
                    Err(e) => ResultadoImportacionEmpresa {
                        motivo: texto_error(&e),
                        origen,
                        estado: EstadoImportacionEmpresa::Fallida,
                        empresa: None,
                        cifras: None,
                    },
                }
            };
            resultados.push(resultado);
        }
        progreso(&Avance { hecho: total, total, empresa: String::new() });
        let cuenta = |estado| resultados.iter().filter(|r| r.estado == estado).count();
        Ok(InformeImportacionMasiva {
            carpeta: analisis.carpeta,
            importadas: cuenta(EstadoImportacionEmpresa::Importada),
            saltadas: cuenta(EstadoImportacionEmpresa::Saltada),
            fallidas: cuenta(EstadoImportacionEmpresa::Fallida),
            empresas: resultados,
        })
    }
}
