//! Reglas adicionales que [`crate::ServicioDocumentos`] comprueba antes de guardar o borrar.
//!
//! Permiten que otros módulos (ejercicios cerrados, límite de tiques de la configuración…)
//! impongan condiciones sin que el servicio de documentos dependa de ellos.

use factora_core::documento::Documento;

use crate::ErrorApp;

pub trait ReglaDocumentos: Send + Sync {
    /// `anterior` es el documento tal como está guardado (`None` en altas) y `nuevo` el que se
    /// va a guardar (`None` al borrar).
    fn comprobar(&self, anterior: Option<&Documento>, nuevo: Option<&Documento>) -> Result<(), ErrorApp>;
}
