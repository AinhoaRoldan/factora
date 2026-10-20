//! Casos de uso de Factora.
//!
//! Los servicios dependen solo de los puertos definidos aquí ([`RepositorioClientes`]…), nunca
//! de una base de datos concreta. Los adaptadores (SQLite, interfaz Tauri, servidor MCP) se
//! conectan a través de [`Aplicacion`], de modo que la interfaz y el MCP ejecutan exactamente
//! la misma lógica.

mod bancos;
mod borrado;
mod calculo;
mod clientes;
mod cobros;
mod codigos_barras;
mod configuracion;
mod copias;
mod documentos;
mod ejercicios;
mod empresa;
mod error;
#[cfg(test)]
mod pruebas;
mod reglas;
mod reloj;

use std::sync::Arc;

use factora_core::calculo::RecargoVigente;

pub use bancos::{CuentaConSaldo, RepositorioBancos, Saldo, ServicioBancos};
pub use borrado::{DocumentoOmitido, InformeBorrado, RangoDocumentos, ServicioBorradoRango};
pub use calculo::ServicioCalculo;
pub use clientes::{RepositorioClientes, ServicioClientes};
pub use cobros::{CobroPlazo, ResultadoCobro, ServicioCobros};
pub use codigos_barras::{CodigoBarras, ServicioCodigosBarras};
pub use configuracion::{ReglaLimiteTiques, RepositorioConfiguracion, ServicioConfiguracion};
pub use copias::{
    ArchivoCopias, DatosCopia, EXTENSION_COPIA, InfoCopia, InformeOptimizacion, MantenimientoBase, ManifiestoCopia,
    OpcionesRestauracion, ServicioMantenimiento,
};
pub use documentos::{OpcionesConversion, PropuestaTercero, RepositorioDocumentos, ServicioDocumentos};
pub use ejercicios::{ReglaEjercicioCerrado, RepositorioEjercicios, ServicioEjercicios};
pub use empresa::{AlmacenEmpresas, GestorEmpresas, RepositorioEmpresa, ServicioEmpresa};
pub use error::{ErrorApp, ErrorRepositorio};
pub use reglas::ReglaDocumentos;
pub use reloj::{Reloj, RelojFijo, RelojSistema};

/// Todos los puertos de persistencia de una empresa. Un adaptador (p. ej. la base SQLite)
/// implementa cada trait; al añadir un módulo nuevo se añade aquí su repositorio.
pub trait Repositorios: RepositorioEmpresa + RepositorioClientes + RepositorioDocumentos + RepositorioBancos + RepositorioConfiguracion + RepositorioEjercicios + MantenimientoBase + 'static {}

impl<T: RepositorioEmpresa + RepositorioClientes + RepositorioDocumentos + RepositorioBancos + RepositorioConfiguracion + RepositorioEjercicios + MantenimientoBase + 'static> Repositorios for T {}

/// Casos de uso de la empresa abierta. Es lo único que ven los adaptadores.
#[derive(Clone)]
pub struct Aplicacion {
    pub empresa: ServicioEmpresa,
    pub clientes: ServicioClientes,
    pub documentos: ServicioDocumentos,
    pub calculo: ServicioCalculo,
    pub bancos: ServicioBancos,
    pub cobros: ServicioCobros,
    pub configuracion: ServicioConfiguracion,
    pub ejercicios: ServicioEjercicios,
    pub mantenimiento: ServicioMantenimiento,
    pub borrado: ServicioBorradoRango,
}

impl Aplicacion {
    pub fn new<R: Repositorios>(repositorios: Arc<R>) -> Self {
        Self::con_reloj(repositorios, Arc::new(RelojSistema))
    }

    /// Como [`Aplicacion::new`] pero con otro reloj (pruebas, simulaciones).
    pub fn con_reloj<R: Repositorios>(repositorios: Arc<R>, reloj: Arc<dyn Reloj>) -> Self {
        let recargos = Arc::new(RecargoVigente);
        let ejercicio_cerrado = Arc::new(ReglaEjercicioCerrado::new(repositorios.clone()));
        let documentos = ServicioDocumentos::new(
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                recargos.clone(),
                reloj.clone(),
            )
            .con_regla(ejercicio_cerrado.clone())
            .con_regla(Arc::new(ReglaLimiteTiques::new(repositorios.clone())));
        let mantenimiento = ServicioMantenimiento::new(repositorios.clone(), repositorios.clone(), reloj.clone());
        let bancos = ServicioBancos::new(repositorios.clone(), repositorios.clone(), repositorios.clone(), reloj.clone());
        Self {
            empresa: ServicioEmpresa::new(repositorios.clone()),
            clientes: ServicioClientes::new(repositorios.clone()),
            documentos: documentos.clone(),
            calculo: ServicioCalculo::new(recargos),
            cobros: ServicioCobros::new(documentos.clone(), bancos.clone(), reloj.clone()),
            bancos,
            configuracion: ServicioConfiguracion::new(repositorios.clone()),
            ejercicios: ServicioEjercicios::new(repositorios.clone(), repositorios, mantenimiento.clone(), reloj),
            mantenimiento,
            borrado: ServicioBorradoRango::new(documentos, ejercicio_cerrado),
        }
    }
}
