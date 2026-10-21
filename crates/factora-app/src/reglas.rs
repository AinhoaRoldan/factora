//! Reglas adicionales que [`crate::ServicioDocumentos`] comprueba antes de guardar o borrar, y
//! efectos que ejecuta después de guardar.
//!
//! Permiten que otros módulos (ejercicios cerrados, límite de tiques de la configuración, precio
//! de compra de los artículos…) impongan condiciones o reaccionen a los cambios sin que el
//! servicio de documentos dependa de ellos.

use factora_core::documento::Documento;

use crate::ErrorApp;

pub trait ReglaDocumentos: Send + Sync {
    /// `anterior` es el documento tal como está guardado (`None` en altas) y `nuevo` el que se
    /// va a guardar (`None` al borrar).
    fn comprobar(&self, anterior: Option<&Documento>, nuevo: Option<&Documento>) -> Result<(), ErrorApp>;
}

pub trait EfectoDocumentos: Send + Sync {
    /// Se ejecuta tras guardar `documento` (alta, modificación, conversión o recepción de un pedido).
    fn aplicar(&self, documento: &Documento) -> Result<(), ErrorApp>;
}
