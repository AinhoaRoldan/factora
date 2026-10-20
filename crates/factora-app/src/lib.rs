//! Casos de uso de Factora.
//!
//! Los servicios dependen solo de los puertos definidos aquí ([`RepositorioClientes`]…), nunca
//! de una base de datos concreta. Los adaptadores (SQLite, interfaz Tauri, servidor MCP) se
//! conectan a través de [`Aplicacion`], de modo que la interfaz y el MCP ejecutan exactamente
//! la misma lógica.

mod calculo;
mod clientes;
mod error;

use std::sync::Arc;

use factora_core::calculo::RecargoVigente;

pub use calculo::ServicioCalculo;
pub use clientes::{RepositorioClientes, ServicioClientes};
pub use error::{ErrorApp, ErrorRepositorio};

/// Punto de entrada de los adaptadores: agrupa todos los casos de uso.
#[derive(Clone)]
pub struct Aplicacion {
    pub clientes: ServicioClientes,
    pub calculo: ServicioCalculo,
}

impl Aplicacion {
    pub fn new(clientes: Arc<dyn RepositorioClientes>) -> Self {
        Self {
            clientes: ServicioClientes::new(clientes),
            calculo: ServicioCalculo::new(Arc::new(RecargoVigente)),
        }
    }
}
