//! Herramientas MCP por módulo. Cada fichero define un `#[tool_router(router = r_<módulo>)]`
//! que se suma en [`crate::ServidorFactora::new`].

mod bancos;
mod calculo;
mod clientes;
mod codigo_barras;
mod configuracion;
mod documentos;
mod empresas;
mod utilidades;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorId {
    pub id: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Filtro {
    /// Texto a buscar. Vacío = todos.
    #[serde(default)]
    pub filtro: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Listado<T> {
    pub total: usize,
    pub elementos: Vec<T>,
}

impl<T> From<Vec<T>> for Listado<T> {
    fn from(elementos: Vec<T>) -> Self {
        Self { total: elementos.len(), elementos }
    }
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Codigo {
    pub codigo: String,
}
