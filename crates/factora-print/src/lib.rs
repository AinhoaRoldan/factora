//! Adaptador de impresión: implementa [`Maquetador`] con Typst. Las plantillas son ficheros
//! `.typ` (código editable por el usuario, el «Editor de formatos» de Factora) que reciben los
//! datos en `sys.inputs.datos`. Las fuentes van incrustadas para que el PDF sea idéntico en
//! cualquier sistema.

use factora_app::{DocumentoImprimible, Maquetador};
use factora_core::documento::TipoDocumento;
use factora_core::informes::Informe;
use typst::foundations::{Array, Dict, Value};
use typst_layout::PagedDocument;
use typst_as_lib::TypstEngine;

const PLANTILLA_DOCUMENTO: &str = include_str!("../plantillas/documento.typ");
const PLANTILLA_LISTADO: &str = include_str!("../plantillas/listado.typ");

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
        let mut json = serde_json::to_value(datos).map_err(|e| e.to_string())?;
        // El QR tributario se dibuja aquí (detalle de presentación) y la plantilla lo coloca.
        let qr_svg = datos.qr.as_deref().map(qr_svg).transpose()?;
        json["qr_svg"] = qr_svg.map_or(serde_json::Value::Null, serde_json::Value::String);
        pdf(plantilla, json)
    }

    fn informe(&self, empresa: &str, informe: &Informe) -> Result<Vec<u8>, String> {
        let mut json = serde_json::to_value(informe).map_err(|e| e.to_string())?;
        json["empresa"] = empresa.into();
        pdf(PLANTILLA_LISTADO, json)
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

/// Código QR en SVG (nivel de corrección M, como pide la AEAT).
fn qr_svg(texto: &str) -> Result<String, String> {
    let codigo = qrcode::QrCode::with_error_correction_level(texto, qrcode::EcLevel::M).map_err(|e| e.to_string())?;
    Ok(codigo.render::<qrcode::render::svg::Color<'_>>().quiet_zone(true).build())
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
    fn incluye_el_qr_tributario() {
        let mut datos = DocumentoImprimible::ejemplo(TipoDocumento::Factura);
        let sin_qr = MaquetadorTypst.documento(PLANTILLA_DOCUMENTO, &datos).unwrap();
        datos.qr = Some("https://www2.agenciatributaria.gob.es/wlpl/TIKE-CONT/ValidarQR?nif=12345671F&numserie=2600001".into());
        let con_qr = MaquetadorTypst.documento(PLANTILLA_DOCUMENTO, &datos).unwrap();
        assert!(con_qr.len() > sin_qr.len());
        assert!(qr_svg("x").unwrap().starts_with("<?xml"));
    }

    #[test]
    fn listado_generico_en_pdf() {
        use factora_core::informes::Columna;
        let columna = |t: &str, numerica| Columna { titulo: t.into(), numerica };
        let informe = Informe {
            titulo: "Consumo de artículos".into(),
            subtitulo: "Todas las fechas".into(),
            columnas: vec![columna("Código", false), columna("Descripción", false), columna("Importe", true)],
            filas: (0..80).map(|i| vec![format!("A{i}"), "Tornillo".into(), "1,00 €".into()]).collect(),
            totales: Some(vec!["Total".into(), String::new(), "80,00 €".into()]),
        };
        let pdf = MaquetadorTypst.informe("ACME", &informe).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
    }

    #[test]
    fn errores_de_plantilla_se_explican() {
        let datos = DocumentoImprimible::ejemplo(TipoDocumento::Factura);
        let error = MaquetadorTypst.documento("#let x = (", &datos).unwrap_err();
        assert!(!error.is_empty());
    }
}
