//! Caso de uso: dar de alta muchas empresas de golpe desde un CSV (nombre, NIF y datos básicos).
//!
//! Como la importación de maestros: primero se analiza (vista previa con lo que se hará con cada
//! fila y por qué se rechaza) y luego se importa con las mismas opciones. Una empresa cuyo NIF ya
//! existe, o se repite en el fichero, **no se duplica**: se salta y queda en el informe.

use std::collections::{HashMap, HashSet};

use chrono::Datelike;
use factora_core::empresa::{DatosEmpresa, ResumenEmpresa};
use factora_core::empresas_csv::{self as csv, FilaEmpresa};
use factora_core::importacion_csv::{CampoCsv, Codificacion};
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::multiempresa::{Avance, Progreso, texto_error};
use crate::GestorEmpresas;

/// Filas de la vista previa (el resumen y los problemas cuentan todas).
pub const FILAS_VISTA_PREVIA: usize = 200;

/// Cómo leer el fichero. Lo que no se indica se deduce.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesEmpresasCsv {
    /// `;`, `,` o tabulador; sin indicar, el que más aparece en la cabecera.
    pub separador: Option<char>,
    /// Sin indicar: UTF-8 si el fichero lo es, si no Windows-1252.
    pub codificacion: Option<Codificacion>,
    /// Campo de Factora de cada columna, en orden (vacío = no se importa). Sin indicar, se
    /// reconocen por el nombre de la cabecera.
    pub columnas: Option<Vec<String>>,
    /// Ejercicio en curso de las empresas sin columna de ejercicio; sin indicar, el año actual.
    pub ejercicio: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum AccionEmpresaCsv {
    Nueva,
    /// Ya existe una empresa con ese NIF (o se repite en el fichero): no se crea otra.
    Duplicada,
    /// No pasa la validación (ver el motivo).
    Rechazada,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FilaEmpresaCsv {
    /// Línea del fichero (la cabecera es la 1).
    pub linea: usize,
    pub nombre: String,
    pub nif: String,
    /// Código que tendrá la empresa (vacío si la fila no se importa).
    pub codigo: String,
    pub accion: AccionEmpresaCsv,
    /// Por qué se salta o se rechaza.
    pub motivo: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenEmpresasCsv {
    pub filas: usize,
    pub nuevas: usize,
    pub duplicadas: usize,
    pub rechazadas: usize,
}

/// Análisis del fichero antes de importar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct VistaPreviaEmpresasCsv {
    pub codificacion: Codificacion,
    pub separador: char,
    pub cabeceras: Vec<String>,
    /// Campo asignado a cada columna (vacío = no se importa).
    pub columnas: Vec<String>,
    /// Campos a los que puede ir una columna.
    pub campos: Vec<CampoCsv>,
    /// Las primeras filas, con lo que se hará con cada una.
    pub filas: Vec<FilaEmpresaCsv>,
    /// Todas las filas que no se importan (duplicadas y rechazadas).
    pub problemas: Vec<FilaEmpresaCsv>,
    pub resumen: ResumenEmpresasCsv,
}

/// Resultado de la importación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeEmpresasCsv {
    pub resumen: ResumenEmpresasCsv,
    pub creadas: Vec<ResumenEmpresa>,
    /// Filas que no se importaron (duplicadas, rechazadas o que fallaron al crearse).
    pub problemas: Vec<FilaEmpresaCsv>,
}

struct Plan {
    lectura: csv::LecturaEmpresas,
    filas: Vec<(FilaEmpresaCsv, Option<DatosEmpresa>)>,
}

/// Valor sin tratar de un campo en la fila (para mostrar también las filas rechazadas).
fn crudo(f: &FilaEmpresa, columnas: &[String], campo: &str) -> String {
    columnas.iter().position(|c| c == campo).and_then(|i| f.valores.get(i)).map_or_else(String::new, |v| v.trim().to_string())
}

fn fila(f: &FilaEmpresa, columnas: &[String], accion: AccionEmpresaCsv, codigo: &str, motivo: String) -> FilaEmpresaCsv {
    let (nombre, nif) = match &f.datos {
        Some(d) => (d.nombre.clone(), d.nif.clone()),
        None => (crudo(f, columnas, "nombre"), crudo(f, columnas, "nif")),
    };
    FilaEmpresaCsv { linea: f.linea, nombre, nif, codigo: codigo.into(), accion, motivo }
}

fn resumir(filas: &[FilaEmpresaCsv]) -> ResumenEmpresasCsv {
    let cuenta = |a| filas.iter().filter(|f| f.accion == a).count();
    ResumenEmpresasCsv {
        filas: filas.len(),
        nuevas: cuenta(AccionEmpresaCsv::Nueva),
        duplicadas: cuenta(AccionEmpresaCsv::Duplicada),
        rechazadas: cuenta(AccionEmpresaCsv::Rechazada),
    }
}

impl GestorEmpresas {
    pub fn campos_csv_empresas(&self) -> Vec<CampoCsv> {
        csv::campos()
    }

    /// Lee el fichero y decide qué se hará con cada fila, sin crear nada.
    fn planificar_csv_empresas(&self, bytes: &[u8], opciones: &OpcionesEmpresasCsv) -> Result<Plan, ErrorApp> {
        let ejercicio = opciones.ejercicio.unwrap_or_else(|| chrono::Local::now().year());
        let lectura = csv::leer_empresas(bytes, opciones.separador, opciones.codificacion, opciones.columnas.as_deref(), ejercicio)
            .map_err(|mensaje| ErrorApp::Validacion { errores: vec![factora_core::validacion::ErrorCampo { campo: "fichero", mensaje }] })?;
        let existentes = self.listar()?;
        let por_nif: HashMap<&str, &ResumenEmpresa> = existentes.iter().map(|e| (e.nif.as_str(), e)).collect();
        let mut codigos: HashSet<String> = existentes.iter().map(|e| e.codigo.clone()).collect();

        // Primero se reservan los códigos explícitos válidos y libres; los automáticos van después
        // para no chocar con uno que el fichero pide más abajo.
        let mut decisiones: Vec<(Option<DatosEmpresa>, AccionEmpresaCsv, String)> = Vec::new();
        let mut nifs_vistos: HashMap<String, usize> = HashMap::new();
        for f in &lectura.filas {
            let decision = match &f.datos {
                None => (None, AccionEmpresaCsv::Rechazada, f.motivo.clone()),
                Some(d) => {
                    if let Some(e) = por_nif.get(d.nif.as_str()) {
                        (None, AccionEmpresaCsv::Duplicada, format!("ya existe la empresa {} · {} con este NIF", e.codigo, e.nombre))
                    } else if let Some(linea) = nifs_vistos.get(&d.nif) {
                        (None, AccionEmpresaCsv::Duplicada, format!("este NIF ya aparece en la línea {linea} del fichero"))
                    } else if !d.codigo.is_empty() && !codigos.insert(d.codigo.clone()) {
                        (None, AccionEmpresaCsv::Rechazada, format!("el código {} ya lo tiene otra empresa", d.codigo))
                    } else {
                        nifs_vistos.insert(d.nif.clone(), f.linea);
                        (Some(d.clone()), AccionEmpresaCsv::Nueva, String::new())
                    }
                }
            };
            decisiones.push(decision);
        }
        let mut siguiente = existentes.iter().filter_map(|e| e.codigo.parse::<u32>().ok()).max().map_or(1, |n| n + 1);
        let mut filas = Vec::with_capacity(decisiones.len());
        for (f, (datos, accion, motivo)) in lectura.filas.iter().zip(decisiones) {
            let datos = datos.map(|mut d| {
                if d.codigo.is_empty() {
                    while codigos.contains(&format!("{siguiente:05}")) {
                        siguiente += 1;
                    }
                    d.codigo = format!("{siguiente:05}");
                    codigos.insert(d.codigo.clone());
                }
                d
            });
            let codigo = datos.as_ref().map_or("", |d| d.codigo.as_str());
            filas.push((fila(f, &lectura.columnas, accion, codigo, motivo), datos));
        }
        Ok(Plan { lectura, filas })
    }

    /// Vista previa de la importación de empresas desde un CSV: no crea nada.
    pub fn analizar_csv_empresas(&self, bytes: &[u8], opciones: &OpcionesEmpresasCsv) -> Result<VistaPreviaEmpresasCsv, ErrorApp> {
        let plan = self.planificar_csv_empresas(bytes, opciones)?;
        let todas: Vec<FilaEmpresaCsv> = plan.filas.into_iter().map(|(f, _)| f).collect();
        Ok(VistaPreviaEmpresasCsv {
            codificacion: plan.lectura.codificacion,
            separador: plan.lectura.separador,
            cabeceras: plan.lectura.cabeceras,
            columnas: plan.lectura.columnas,
            campos: csv::campos(),
            resumen: resumir(&todas),
            problemas: todas.iter().filter(|f| f.accion != AccionEmpresaCsv::Nueva).cloned().collect(),
            filas: todas.into_iter().take(FILAS_VISTA_PREVIA).collect(),
        })
    }

    /// Crea las empresas nuevas del fichero. Ninguna queda abierta.
    pub fn importar_csv_empresas(
        &self,
        bytes: &[u8],
        opciones: &OpcionesEmpresasCsv,
        progreso: Progreso<'_>,
    ) -> Result<InformeEmpresasCsv, ErrorApp> {
        let plan = self.planificar_csv_empresas(bytes, opciones)?;
        let total = plan.filas.iter().filter(|(_, d)| d.is_some()).count();
        let mut hechas = 0;
        let (mut creadas, mut filas) = (Vec::new(), Vec::new());
        for (mut f, datos) in plan.filas {
            if let Some(datos) = datos {
                progreso(&Avance { hecho: hechas, total, empresa: format!("{} · {}", datos.codigo, datos.nombre) });
                hechas += 1;
                match self.crear(datos) {
                    Ok(app) => creadas.push(app.empresa.obtener()?.resumen()),
                    Err(e) => {
                        f.accion = AccionEmpresaCsv::Rechazada;
                        f.motivo = texto_error(&e);
                        f.codigo.clear();
                    }
                }
            }
            filas.push(f);
        }
        progreso(&Avance { hecho: total, total, empresa: String::new() });
        Ok(InformeEmpresasCsv {
            resumen: resumir(&filas),
            creadas,
            problemas: filas.into_iter().filter(|f| f.accion != AccionEmpresaCsv::Nueva).collect(),
        })
    }
}
