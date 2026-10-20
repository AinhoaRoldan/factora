use factora_core::cliente::ErrorCampo;
use serde::Serialize;
use thiserror::Error;

/// Fallo de un adaptador de persistencia (disco, SQL…).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("error de almacenamiento: {0}")]
pub struct ErrorRepositorio(pub String);

/// Errores que devuelven los casos de uso. Se serializa para la interfaz y el MCP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Error)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum ErrorApp {
    #[error("datos no válidos")]
    Validacion { errores: Vec<ErrorCampo> },
    #[error("no existe {entidad} con id {id}")]
    NoEncontrado { entidad: &'static str, id: i64 },
    #[error("ya existe {entidad} con {campo} «{valor}»")]
    Duplicado { entidad: &'static str, campo: &'static str, valor: String },
    #[error("{mensaje}")]
    Almacenamiento { mensaje: String },
}

impl From<ErrorRepositorio> for ErrorApp {
    fn from(e: ErrorRepositorio) -> Self {
        Self::Almacenamiento { mensaje: e.0 }
    }
}
