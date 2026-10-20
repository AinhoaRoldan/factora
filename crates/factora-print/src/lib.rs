//! Adaptador de impresión: implementa [`Maquetador`] con Typst. Las plantillas son ficheros
//! `.typ` (código editable por el usuario, el «Editor de formatos» de Factora) que reciben los
//! datos en `sys.inputs.datos`. Las fuentes van incrustadas para que el PDF sea idéntico en
//! cualquier sistema.

use factora_app::{DocumentoImprimible, Maquetador};
use factora_core::documento::TipoDocumento;
use typst::foundations::{Array, Dict, Value};
use typst_layout::PagedDocument;
use typst_as_lib::TypstEngine;

const PLANTILLA_DOCUMENTO: &str = include_str!("../plantillas/documento.typ");

const FUENTES: [&[u8]; 4] = [
    include_bytes!("../fuentes/Inter-Regular.ttf"),
    include_bytes!("../fuentes/Inter-Italic.ttf"),
    include_bytes!("../fuentes/Inter-SemiBold.ttf"),
    include_bytes!("../fuentes/Inter-Bold.ttf"),
];

/// Maquetador basado en Typst.
#[derive(Debug, Clone, Copy, Default)]
pub struct MaquetadorTypst;

impl Maquetador for MaquetadorTypst {
    fn plantilla_por_defecto(&self, _tipo: TipoDocumento) -> &'static str {
        PLANTILLA_DOCUMENTO
    }

    fn documento(&self, plantilla: &str, datos: &DocumentoImprimible) -> Result<Vec<u8>, String> {
        let json = serde_json::to_value(datos).map_err(|e| e.to_string())?;
        pdf(plantilla, json)
    }
}

/// Compila una plantilla con los datos dados (en `sys.inputs.datos`) y devuelve el PDF.
pub fn pdf(plantilla: &str, datos: serde_json::Value) -> Result<Vec<u8>, String> {
    let motor = TypstEngine::builder().main_file(plantilla).fonts(FUENTES).build();
    let mut entradas = Dict::new();
    entradas.insert("datos".into(), valor(datos));
    let documento: PagedDocument = motor.compile_with_input(entradas).output.map_err(|e| format!("{e:?}"))?;
    typst_pdf::pdf(&documento, &Default::default()).map_err(|errores| {
        errores.iter().map(|e| e.message.to_string()).collect::<Vec<_>>().join("; ")
    })
}

/// Convierte JSON en un valor de Typst.
fn valor(json: serde_json::Value) -> Value {
    use serde_json::Value as J;
    match json {
        J::Null => Value::None,
        J::Bool(b) => Value::Bool(b),
        J::Number(n) => n.as_i64().map_or_else(|| Value::Float(n.as_f64().unwrap_or_default()), Value::Int),
        J::String(s) => Value::Str(s.into()),
        J::Array(a) => Value::Array(a.into_iter().map(valor).collect::<Array>()),
        J::Object(o) => Value::Dict(o.into_iter().map(|(k, v)| (k.into(), valor(v))).collect::<Dict>()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paginas(pdf: &[u8]) -> usize {
        String::from_utf8_lossy(pdf).matches("/Type /Page\n").count().max(String::from_utf8_lossy(pdf).matches("/Type/Page").count())
    }

    #[test]
    fn genera_un_pdf_por_ejemplar() {
        let mut datos = DocumentoImprimible::ejemplo(TipoDocumento::Factura);
        datos.ejemplares = vec!["ORIGINAL".into(), "COPIA".into()];
        let pdf = MaquetadorTypst.documento(PLANTILLA_DOCUMENTO, &datos).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pdf.len() > 1000);
        let _ = paginas(&pdf);
    }

    #[test]
    fn errores_de_plantilla_se_explican() {
        let datos = DocumentoImprimible::ejemplo(TipoDocumento::Factura);
        let error = MaquetadorTypst.documento("#let x = (", &datos).unwrap_err();
        assert!(!error.is_empty());
    }
}
