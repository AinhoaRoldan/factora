//! Certificados electrónicos para Factora: lectura de ficheros PKCS#12 ([`LectorPkcs12`]),
//! almacén en disco ([`ArchivoEnDisco`]) y contraseñas en el llavero del sistema
//! ([`LlaveroSistema`]).

mod archivo;
mod ber;
mod llavero;
mod pkcs12;
mod x509;

use std::path::PathBuf;
use std::sync::Arc;

pub use archivo::{ArchivoEnDisco, leer_carpeta};
use factora_app::{CustodioClaves, ErrorRepositorio, GestorCertificados, RelojSistema, SinCustodio};
pub use llavero::LlaveroSistema;
pub use pkcs12::LectorPkcs12;

/// Variable de entorno para no tocar el llavero del sistema (pruebas): las contraseñas no se
/// recuerdan.
pub const VARIABLE_SIN_LLAVERO: &str = "FACTORA_SIN_LLAVERO";

/// Gestor de certificados con los adaptadores de este crate, guardando en `directorio`.
pub fn gestor(directorio: impl Into<PathBuf>) -> Result<GestorCertificados, ErrorRepositorio> {
    let custodio: Arc<dyn CustodioClaves> = if std::env::var_os(VARIABLE_SIN_LLAVERO).is_some_and(|v| !v.is_empty()) {
        Arc::new(SinCustodio)
    } else {
        Arc::new(LlaveroSistema::new())
    };
    Ok(GestorCertificados::new(Arc::new(LectorPkcs12), Arc::new(ArchivoEnDisco::new(directorio)?), custodio, Arc::new(RelojSistema)))
}
