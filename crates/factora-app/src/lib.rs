//! Casos de uso de Factora.
//!
//! Los servicios dependen solo de los puertos definidos aquí ([`RepositorioClientes`]…), nunca
//! de una base de datos concreta. Los adaptadores (SQLite, interfaz Tauri, servidor MCP) se
//! conectan a través de [`Aplicacion`], de modo que la interfaz y el MCP ejecutan exactamente
//! la misma lógica.

mod calculo;
mod clientes;
mod documentos;
mod empresa;
mod error;
mod impresion;
#[cfg(test)]
mod pruebas;
mod reloj;

use std::sync::Arc;

use factora_core::calculo::RecargoVigente;

pub use calculo::ServicioCalculo;
pub use clientes::{RepositorioClientes, ServicioClientes};
pub use documentos::{OpcionesConversion, PropuestaTercero, RepositorioDocumentos, ServicioDocumentos};
pub use empresa::{AlmacenEmpresas, GestorEmpresas, RepositorioEmpresa, ServicioEmpresa};
pub use error::{ErrorApp, ErrorRepositorio};
pub use impresion::{
    DocumentoImprimible, EmpresaImprimible, GrupoImprimible, LineaImprimible, Maquetador, PlazoImprimible,
    RepositorioImpresion, ServicioImpresion, TerceroImprimible,
};
pub use reloj::{Reloj, RelojFijo, RelojSistema};

/// Todos los puertos de persistencia de una empresa. Un adaptador (p. ej. la base SQLite)
/// implementa cada trait; al añadir un módulo nuevo se añade aquí su repositorio.
pub trait Repositorios:
    RepositorioEmpresa + RepositorioClientes + RepositorioDocumentos + RepositorioImpresion + 'static
{
}

impl<T> Repositorios for T where
    T: RepositorioEmpresa + RepositorioClientes + RepositorioDocumentos + RepositorioImpresion + 'static
{
}

/// Casos de uso de la empresa abierta. Es lo único que ven los adaptadores.
#[derive(Clone)]
pub struct Aplicacion {
    pub empresa: ServicioEmpresa,
    pub clientes: ServicioClientes,
    pub documentos: ServicioDocumentos,
    pub calculo: ServicioCalculo,
    pub impresion: ServicioImpresion,
}

impl Aplicacion {
    pub fn new<R: Repositorios>(repositorios: Arc<R>) -> Self {
        Self::con_reloj(repositorios, Arc::new(RelojSistema))
    }

    /// Como [`Aplicacion::new`] pero con otro reloj (pruebas, simulaciones).
    pub fn con_reloj<R: Repositorios>(repositorios: Arc<R>, reloj: Arc<dyn Reloj>) -> Self {
        let recargos = Arc::new(RecargoVigente);
        Self {
            empresa: ServicioEmpresa::new(repositorios.clone()),
            clientes: ServicioClientes::new(repositorios.clone()),
            documentos: ServicioDocumentos::new(
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                recargos.clone(),
                reloj,
            ),
            impresion: ServicioImpresion::new(repositorios.clone(), repositorios.clone(), repositorios),
            calculo: ServicioCalculo::new(recargos),
        }
    }

    /// Inyecta el maquetador de PDF (lo hacen los adaptadores de escritorio y MCP).
    pub fn con_maquetador(mut self, maquetador: Arc<dyn Maquetador>) -> Self {
        self.impresion = self.impresion.con_maquetador(maquetador);
        self
    }
}
