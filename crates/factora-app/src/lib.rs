//! Casos de uso de Factora.
//!
//! Los servicios dependen solo de los puertos definidos aquí ([`RepositorioClientes`]…), nunca
//! de una base de datos concreta. Los adaptadores (SQLite, interfaz Tauri, servidor MCP) se
//! conectan a través de [`Aplicacion`], de modo que la interfaz y el MCP ejecutan exactamente
//! la misma lógica.

mod calculo;
mod clientes;
mod empresa;
mod error;
#[cfg(test)]
mod pruebas;

use std::sync::Arc;

use factora_core::calculo::RecargoVigente;

pub use calculo::ServicioCalculo;
pub use clientes::{RepositorioClientes, ServicioClientes};
pub use empresa::{AlmacenEmpresas, GestorEmpresas, RepositorioEmpresa, ServicioEmpresa};
pub use error::{ErrorApp, ErrorRepositorio};

/// Todos los puertos de persistencia de una empresa. Un adaptador (p. ej. la base SQLite)
/// implementa cada trait; al añadir un módulo nuevo se añade aquí su repositorio.
pub trait Repositorios: RepositorioClientes + RepositorioEmpresa + 'static {}

impl<T: RepositorioClientes + RepositorioEmpresa + 'static> Repositorios for T {}

/// Casos de uso de la empresa abierta. Es lo único que ven los adaptadores.
#[derive(Clone)]
pub struct Aplicacion {
    pub empresa: ServicioEmpresa,
    pub clientes: ServicioClientes,
    pub calculo: ServicioCalculo,
}

impl Aplicacion {
    pub fn new<R: Repositorios>(repositorios: Arc<R>) -> Self {
        Self {
            empresa: ServicioEmpresa::new(repositorios.clone()),
            clientes: ServicioClientes::new(repositorios),
            calculo: ServicioCalculo::new(Arc::new(RecargoVigente)),
        }
    }
}
