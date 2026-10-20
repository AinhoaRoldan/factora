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
#[cfg(test)]
mod pruebas;
mod reloj;
mod agentes;
mod articulos;
mod catalogos;
mod edicion;
mod proveedores;

use std::sync::Arc;

use factora_core::calculo::RecargoVigente;

pub use calculo::ServicioCalculo;
pub use clientes::{RepositorioClientes, ServicioClientes};
pub use documentos::{OpcionesConversion, PropuestaTercero, RepositorioDocumentos, ServicioDocumentos};
pub use empresa::{AlmacenEmpresas, GestorEmpresas, RepositorioEmpresa, ServicioEmpresa};
pub use error::{ErrorApp, ErrorRepositorio};
pub use reloj::{Reloj, RelojFijo, RelojSistema};
pub use agentes::{RepositorioAgentes, ServicioAgentes};
pub use articulos::{RepositorioArticulos, ServicioArticulos};
pub use catalogos::{RepositorioFormasPago, RepositorioListas, ServicioFormasPago, ServicioListas};
pub use edicion::{ResultadoEdicion, ServicioEdicion};
pub use proveedores::{RepositorioProveedores, ServicioProveedores};

/// Todos los puertos de persistencia de una empresa. Un adaptador (p. ej. la base SQLite)
/// implementa cada trait; al añadir un módulo nuevo se añade aquí su repositorio.
pub trait Repositorios:
    RepositorioEmpresa
    + RepositorioClientes
    + RepositorioDocumentos
    + RepositorioArticulos
    + RepositorioProveedores
    + RepositorioAgentes
    + RepositorioFormasPago
    + RepositorioListas
    + 'static
{
}

impl<
    T: RepositorioEmpresa
        + RepositorioClientes
        + RepositorioDocumentos
        + RepositorioArticulos
        + RepositorioProveedores
        + RepositorioAgentes
        + RepositorioFormasPago
        + RepositorioListas
        + 'static,
> Repositorios for T
{
}

/// Casos de uso de la empresa abierta. Es lo único que ven los adaptadores.
#[derive(Clone)]
pub struct Aplicacion {
    pub empresa: ServicioEmpresa,
    pub clientes: ServicioClientes,
    pub documentos: ServicioDocumentos,
    pub calculo: ServicioCalculo,
    pub articulos: ServicioArticulos,
    pub proveedores: ServicioProveedores,
    pub agentes: ServicioAgentes,
    pub formas_pago: ServicioFormasPago,
    pub listas: ServicioListas,
    pub edicion: ServicioEdicion,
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
            clientes: ServicioClientes::new(repositorios.clone())
                .con_agentes(repositorios.clone()),
            documentos: ServicioDocumentos::new(
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                recargos.clone(),
                reloj,
            )
            .con_maestros(repositorios.clone(), repositorios.clone()),
            calculo: ServicioCalculo::new(recargos),
            articulos: ServicioArticulos::new(repositorios.clone(), repositorios.clone(), repositorios.clone()),
            proveedores: ServicioProveedores::new(repositorios.clone()),
            agentes: ServicioAgentes::new(repositorios.clone()),
            formas_pago: ServicioFormasPago::new(repositorios.clone()),
            listas: ServicioListas::new(repositorios.clone()),
            edicion: ServicioEdicion::new(repositorios.clone(), repositorios.clone(), repositorios),
        }
    }
}
