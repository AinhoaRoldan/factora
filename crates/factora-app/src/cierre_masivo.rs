//! Cerrar (archivar) un ejercicio en las empresas que se elijan.
//!
//! Cada cierre es el de siempre ([`crate::ServicioEjercicios::archivar`]): hace antes una copia de
//! seguridad de la empresa, marcada con el ejercicio, y después lo cierra; no se borra nada.
//! **Sin confirmar no se toca ninguna empresa**: solo se informa de qué pasaría con cada una.

use factora_core::empresa::ResumenEmpresa;
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::multiempresa::{Progreso, texto_error};
use crate::{Aplicacion, GestorEmpresas};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SolicitudCierre {
    /// Ejercicio a archivar.
    pub ejercicio: i32,
    /// Códigos de las empresas. Obligatorio: no existe «todas» a ciegas para una operación que
    /// cierra ejercicios.
    pub empresas: Vec<String>,
    /// Confirmación expresa. `false` (por omisión): solo simula y no cambia nada.
    #[serde(default)]
    pub confirmar: bool,
    /// Si el ejercicio a cerrar es el ejercicio en curso de la empresa, pasar antes el ejercicio
    /// en curso al siguiente (un ejercicio en curso no se puede archivar).
    #[serde(default)]
    pub avanzar_en_curso: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoCierre {
    /// Simulación: se podría archivar.
    Archivable,
    /// Archivado ahora (con su copia).
    Archivado,
    /// Ya estaba archivado: no se hace nada.
    YaArchivado,
    /// No se puede archivar (ver el motivo).
    NoArchivable,
    Fallido,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoCierreEmpresa {
    pub empresa: ResumenEmpresa,
    pub estado: EstadoCierre,
    pub motivo: String,
    /// Fichero de la copia hecha antes de cerrar.
    pub copia: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeCierre {
    pub ejercicio: i32,
    /// Era una simulación: no se cambió nada.
    pub simulado: bool,
    pub empresas: Vec<ResultadoCierreEmpresa>,
    pub archivadas: usize,
    pub fallidas: usize,
}

fn decidir(app: &Aplicacion, s: &SolicitudCierre) -> Result<(EstadoCierre, String), ErrorApp> {
    let estado = app.ejercicios.estado()?;
    Ok(if estado.cerrado(s.ejercicio) {
        (EstadoCierre::YaArchivado, format!("el ejercicio {} ya estaba archivado", s.ejercicio))
    } else if s.ejercicio < estado.en_curso {
        (EstadoCierre::Archivable, String::new())
    } else if s.ejercicio == estado.en_curso && s.avanzar_en_curso {
        (EstadoCierre::Archivable, format!("el ejercicio en curso pasará a {}", s.ejercicio + 1))
    } else {
        (
            EstadoCierre::NoArchivable,
            format!("el ejercicio {} no es anterior al ejercicio en curso ({})", s.ejercicio, estado.en_curso),
        )
    })
}

fn cerrar(app: &Aplicacion, s: &SolicitudCierre) -> Result<(EstadoCierre, String, Option<String>), ErrorApp> {
    let (estado, motivo) = decidir(app, s)?;
    if estado != EstadoCierre::Archivable {
        return Ok((estado, motivo, None));
    }
    let en_curso = app.ejercicios.estado()?.en_curso;
    let avanzado = s.ejercicio == en_curso;
    if avanzado {
        app.ejercicios.cambiar_en_curso(s.ejercicio + 1)?;
    }
    match app.ejercicios.archivar(s.ejercicio, None) {
        Ok(cierre) => Ok((EstadoCierre::Archivado, motivo, Some(cierre.copia))),
        Err(e) => {
            if avanzado {
                // Se deja la empresa como estaba.
                let _ = app.ejercicios.cambiar_en_curso(en_curso);
            }
            Err(e)
        }
    }
}

impl GestorEmpresas {
    /// Archiva el ejercicio en las empresas elegidas (o lo simula si no se confirma).
    pub fn cerrar_ejercicio_en(&self, solicitud: &SolicitudCierre, progreso: Progreso<'_>) -> Result<InformeCierre, ErrorApp> {
        if solicitud.empresas.is_empty() {
            return Err(ErrorApp::NoPermitido { mensaje: "elige al menos una empresa".into() });
        }
        let empresas = self.elegir(Some(&solicitud.empresas))?;
        let resultados = self.recorrer(empresas, progreso, |_, app| {
            if solicitud.confirmar { cerrar(app, solicitud) } else { decidir(app, solicitud).map(|(e, m)| (e, m, None)) }
        });
        let empresas: Vec<ResultadoCierreEmpresa> = resultados
            .into_iter()
            .map(|(empresa, r)| match r {
                Ok((estado, motivo, copia)) => ResultadoCierreEmpresa { empresa, estado, motivo, copia },
                Err(e) => ResultadoCierreEmpresa { empresa, estado: EstadoCierre::Fallido, motivo: texto_error(&e), copia: None },
            })
            .collect();
        let cuenta = |estado| empresas.iter().filter(|e| e.estado == estado).count();
        Ok(InformeCierre {
            ejercicio: solicitud.ejercicio,
            simulado: !solicitud.confirmar,
            archivadas: cuenta(EstadoCierre::Archivado),
            fallidas: cuenta(EstadoCierre::Fallido),
            empresas,
        })
    }
}
