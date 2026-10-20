//! Herramientas MCP por módulo. Cada fichero define un `#[tool_router(router = r_<módulo>)]`
//! que se suma en [`crate::ServidorFactora::new`].

mod agentes;
mod articulos;
mod calculo;
mod catalogos;
mod clientes;
mod correo;
mod documentos;
mod edicion;
mod empresas;
mod impresion;
mod informes;
mod proveedores;
mod verifactu;
mod fiscal;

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
