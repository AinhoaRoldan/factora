//! Casos de uso de Factora.
//!
//! Los servicios dependen solo de los puertos definidos aquí ([`RepositorioClientes`]…), nunca
//! de una base de datos concreta. Los adaptadores (SQLite, interfaz Tauri, servidor MCP) se
//! conectan a través de [`Aplicacion`], de modo que la interfaz y el MCP ejecutan exactamente
//! la misma lógica.

mod bienes;
mod calculo;
mod clientes;
mod documentos;
mod empresa;
mod error;
mod fiscal;
#[cfg(test)]
mod pruebas;
mod reloj;

use std::sync::Arc;

use factora_core::calculo::RecargoVigente;
use factora_core::fiscal::epigrafes::ClasificadorPorNombre;

pub use bienes::{RepositorioBienes, ServicioBienes};
pub use calculo::ServicioCalculo;
pub use clientes::{RepositorioClientes, ServicioClientes};
pub use documentos::{OpcionesConversion, PropuestaTercero, RepositorioDocumentos, ServicioDocumentos};
pub use empresa::{AlmacenEmpresas, GestorEmpresas, RepositorioEmpresa, ServicioEmpresa};
pub use error::{ErrorApp, ErrorRepositorio};
pub use fiscal::{Exportacion, FicheroExportado, RepositorioFiscal, ServicioFiscal};
pub use reloj::{Reloj, RelojFijo, RelojSistema};

/// Todos los puertos de persistencia de una empresa. Un adaptador (p. ej. la base SQLite)
/// implementa cada trait; al añadir un módulo nuevo se añade aquí su repositorio.
pub trait Repositorios: RepositorioEmpresa + RepositorioClientes + RepositorioDocumentos + RepositorioBienes + RepositorioFiscal + 'static {}

impl<T: RepositorioEmpresa + RepositorioClientes + RepositorioDocumentos + RepositorioBienes + RepositorioFiscal + 'static> Repositorios for T {}

/// Casos de uso de la empresa abierta. Es lo único que ven los adaptadores.
#[derive(Clone)]
pub struct Aplicacion {
    pub empresa: ServicioEmpresa,
    pub clientes: ServicioClientes,
    pub documentos: ServicioDocumentos,
    pub calculo: ServicioCalculo,
    pub bienes: ServicioBienes,
    pub fiscal: ServicioFiscal,
}

impl Aplicacion {
    pub fn new<R: Repositorios>(repositorios: Arc<R>) -> Self {
        Self::con_reloj(repositorios, Arc::new(RelojSistema))
    }

    /// Como [`Aplicacion::new`] pero con otro reloj (pruebas, simulaciones).
    pub fn con_reloj<R: Repositorios>(repositorios: Arc<R>, reloj: Arc<dyn Reloj>) -> Self {
        let recargos = Arc::new(RecargoVigente);
        let fiscal = ServicioFiscal::new(
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            Arc::new(ClasificadorPorNombre),
            reloj.clone(),
        );
        let bienes = ServicioBienes::new(repositorios.clone(), repositorios.clone());
        Self {
            empresa: ServicioEmpresa::new(repositorios.clone()),
            clientes: ServicioClientes::new(repositorios.clone()),
            documentos: ServicioDocumentos::new(
                repositorios.clone(),
                repositorios.clone(),
                repositorios,
                recargos.clone(),
                reloj,
            ),
            calculo: ServicioCalculo::new(recargos),
            bienes,
            fiscal,
        }
    }
}
