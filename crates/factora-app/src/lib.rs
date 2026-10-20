//! Casos de uso de Factora.
//!
//! Los servicios dependen solo de los puertos definidos aquí ([`RepositorioClientes`]…), nunca
//! de una base de datos concreta. Los adaptadores (SQLite, interfaz Tauri, servidor MCP) se
//! conectan a través de [`Aplicacion`], de modo que la interfaz y el MCP ejecutan exactamente
//! la misma lógica.

mod calculo;
mod clientes;
mod correo;
mod documentos;
mod empresa;
mod error;
mod impresion;
mod informes;
#[cfg(test)]
mod pruebas;
mod reloj;
mod verifactu;

use std::sync::Arc;

use factora_core::calculo::RecargoVigente;

pub use calculo::ServicioCalculo;
pub use clientes::{RepositorioClientes, ServicioClientes};
pub use correo::{EnviadorCorreo, RepositorioCorreo, ResultadoEnvio, ServicioCorreo};
pub use documentos::{OpcionesConversion, PropuestaTercero, RepositorioDocumentos, ServicioDocumentos};
pub use empresa::{AlmacenEmpresas, GestorEmpresas, RepositorioEmpresa, ServicioEmpresa};
pub use error::{ErrorApp, ErrorRepositorio};
pub use impresion::{
    DocumentoImprimible, EmpresaImprimible, GrupoImprimible, LineaImprimible, Maquetador, PlazoImprimible,
    RepositorioImpresion, ServicioImpresion, TerceroImprimible,
};
pub use informes::{ServicioInformes, SolicitudInforme};
pub use reloj::{Reloj, RelojFijo, RelojSistema};
pub use verifactu::{RegistroFiscal, RepositorioVerifactu, ServicioVerifactu};

/// Todos los puertos de persistencia de una empresa. Un adaptador (p. ej. la base SQLite)
/// implementa cada trait; al añadir un módulo nuevo se añade aquí su repositorio.
pub trait Repositorios:
    RepositorioEmpresa
    + RepositorioClientes
    + RepositorioDocumentos
    + RepositorioImpresion
    + RepositorioVerifactu
    + RepositorioCorreo
    + 'static
{
}

impl<T> Repositorios for T where
    T: RepositorioEmpresa
    + RepositorioClientes
    + RepositorioDocumentos
    + RepositorioImpresion
    + RepositorioVerifactu
    + RepositorioCorreo
    + 'static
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
    pub verifactu: ServicioVerifactu,
    pub informes: ServicioInformes,
    pub correo: ServicioCorreo,
}

impl Aplicacion {
    pub fn new<R: Repositorios>(repositorios: Arc<R>) -> Self {
        Self::con_reloj(repositorios, Arc::new(RelojSistema))
    }

    /// Como [`Aplicacion::new`] pero con otro reloj (pruebas, simulaciones).
    pub fn con_reloj<R: Repositorios>(repositorios: Arc<R>, reloj: Arc<dyn Reloj>) -> Self {
        let recargos = Arc::new(RecargoVigente);
        let verifactu =
            ServicioVerifactu::new(repositorios.clone(), repositorios.clone(), repositorios.clone(), reloj.clone());
        let impresion =
            ServicioImpresion::new(repositorios.clone(), repositorios.clone(), repositorios.clone(), repositorios.clone());
        Self {
            empresa: ServicioEmpresa::new(repositorios.clone()),
            clientes: ServicioClientes::new(repositorios.clone()),
            documentos: ServicioDocumentos::new(
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                recargos.clone(),
                reloj.clone(),
            )
            .con_registro_fiscal(Arc::new(verifactu.clone())),
            impresion: impresion.clone(),
            correo: ServicioCorreo::new(
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                impresion,
                reloj.clone(),
            ),
            informes: ServicioInformes::new(repositorios),
            verifactu,
            calculo: ServicioCalculo::new(recargos),
        }
    }

    /// Inyecta el maquetador de PDF (lo hacen los adaptadores de escritorio y MCP).
    pub fn con_maquetador(mut self, maquetador: Arc<dyn Maquetador>) -> Self {
        self.impresion = self.impresion.con_maquetador(maquetador);
        self.correo = self.correo.con_impresion(self.impresion.clone());
        self
    }

    /// Inyecta el transporte de correo (SMTP o carpeta).
    pub fn con_enviador_correo(mut self, enviador: Arc<dyn EnviadorCorreo>) -> Self {
        self.correo = self.correo.con_enviador(enviador);
        self
    }
}
