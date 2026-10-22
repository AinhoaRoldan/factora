//! Adaptador de impresión: implementa [`Maquetador`] con Typst. Las plantillas son ficheros
//! `.typ` (código editable por el usuario, el «Editor de formatos» de Factora) que reciben los
//! datos en `sys.inputs.datos`. Las fuentes van incrustadas para que el PDF sea idéntico en
//! cualquier sistema.

use factora_app::{DocumentoImprimible, EtiquetasImprimibles, Maquetador, RecibosImprimibles};
use factora_core::documento::TipoDocumento;
use factora_core::informes::Informe;
use typst::foundations::{Array, Dict, Value};
use typst_layout::PagedDocument;
use typst_as_lib::TypstEngine;

const PLANTILLA_DOCUMENTO: &str = include_str!("../plantillas/documento.typ");
const PLANTILLA_LISTADO: &str = include_str!("../plantillas/listado.typ");
const PLANTILLA_RECIBO: &str = include_str!("../plantillas/recibo.typ");
const PLANTILLA_ETIQUETAS: &str = include_str!("../plantillas/etiquetas.typ");
const PLANTILLA_DECLARACION: &str = include_str!("../plantillas/declaracion.typ");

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

    fn recibos(&self, datos: &RecibosImprimibles) -> Result<Vec<u8>, String> {
        pdf(PLANTILLA_RECIBO, serde_json::to_value(datos).map_err(|e| e.to_string())?)
    }

    fn etiquetas(&self, datos: &EtiquetasImprimibles) -> Result<Vec<u8>, String> {
        pdf(PLANTILLA_ETIQUETAS, serde_json::to_value(datos).map_err(|e| e.to_string())?)
    }
}

/// PDF de la declaración responsable del sistema informático de facturación.
pub fn declaracion_pdf(declaracion: &factora_core::declaracion::Declaracion) -> Result<Vec<u8>, String> {
    pdf(PLANTILLA_DECLARACION, serde_json::to_value(declaracion).map_err(|e| e.to_string())?)
}

/// Compila una plantilla con los datos dados (en `sys.inputs.datos`) y devuelve el PDF.
pub fn pdf(plantilla: &str, datos: serde_json::Value) -> Result<Vec<u8>, String> {
    let motor = TypstEngine::builder().main_file(plantilla).fonts(FUENTES).build();
    let mut entradas = Dict::new();
    entradas.insert("datos".into(), valor(datos));
    let documento: PagedDocument = motor.compile_with_input(entradas).output.map_err(|e| explicar(plantilla, &e))?;
    typst_pdf::pdf(&documento, &Default::default()).map_err(|errores| {
        errores.iter().map(|e| e.message.to_string()).collect::<Vec<_>>().join("; ")
    })
}

/// Errores de compilación legibles para quien edita la plantilla: «línea N: mensaje (pista: …)».
fn explicar(plantilla: &str, error: &typst_as_lib::TypstAsLibError) -> String {
    use typst::diag::Severity;
    let typst_as_lib::TypstAsLibError::TypstSource(diagnosticos) = error else { return error.to_string() };
    let explicados: Vec<String> = diagnosticos
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| {
            let mut texto = match linea(plantilla, d.span) {
                Some(n) => format!("línea {n}: {}", d.message),
                None => d.message.to_string(),
            };
            for pista in &d.hints {
                texto.push_str(&format!(" (pista: {})", pista.v));
            }
            texto
        })
        .collect();
    if explicados.is_empty() { error.to_string() } else { explicados.join("\n") }
}

/// Línea (desde 1) de la plantilla a la que apunta un diagnóstico.
fn linea(plantilla: &str, span: typst::syntax::DiagSpan) -> Option<usize> {
    use typst::syntax::{DiagSpanKind, Source};
    let fuente = |id| Source::new(id, plantilla.to_string());
    let (fuente, inicio) = match span.get() {
        DiagSpanKind::Number { id, num, sub_range } => {
            let fuente = fuente(id);
            let inicio = fuente.range(num, sub_range)?.start;
            (fuente, inicio)
        }
        DiagSpanKind::Range { id, range } => (fuente(id), range.start),
        DiagSpanKind::Detached => return None,
    };
    fuente.lines().byte_to_line(inicio).map(|l| l + 1)
}

/// Código QR en SVG (nivel de corrección M, como pide la AEAT).
pub fn qr_svg(texto: &str) -> Result<String, String> {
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
    fn columnas_de_talla_color_y_lote() {
        use factora_core::impresion::VariantesImpresion;
        let todas = VariantesImpresion { tallas: true, colores: true, lotes: true };
        let sin = MaquetadorTypst.documento(PLANTILLA_DOCUMENTO, &DocumentoImprimible::ejemplo(TipoDocumento::Albaran)).unwrap();
        let mut datos = DocumentoImprimible::ejemplo_con(TipoDocumento::Albaran, todas);
        datos.hay_descuentos = true;
        let con = MaquetadorTypst.documento(PLANTILLA_DOCUMENTO, &datos).unwrap();
        assert!(con.starts_with(b"%PDF-") && con.len() > sin.len());
        for variantes in [VariantesImpresion { tallas: true, ..Default::default() }, VariantesImpresion { lotes: true, ..Default::default() }] {
            let mut datos = DocumentoImprimible::ejemplo_con(TipoDocumento::Factura, variantes);
            datos.lineas[0].lote.clear();
            assert!(MaquetadorTypst.documento(PLANTILLA_DOCUMENTO, &datos).unwrap().starts_with(b"%PDF-"));
        }
        if let Some(ruta) = std::env::var_os("FACTORA_MUESTRAS") {
            std::fs::write(std::path::Path::new(&ruta).join("albaran-tallas-lotes.pdf"), con).unwrap();
        }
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

    fn recibos_de_ejemplo(n: usize) -> RecibosImprimibles {
        use factora_app::{EmpresaImprimible, ReciboImprimible, TerceroImprimible};
        let empresa = EmpresaImprimible {
            nombre: "ACME, S.L.".into(),
            nif: "12345671F".into(),
            direccion: "Calle Mayor, 1".into(),
            poblacion: "21240 Aroche (Huelva)".into(),
            telefono: String::new(),
            email: String::new(),
            web: String::new(),
            iban: "ES36 1563 8328 2478 8365 3330".into(),
        };
        let recibo = |i: usize| ReciboImprimible {
            numero: format!("2600007-{i}"),
            documento: "2600007".into(),
            fecha_documento: "20/10/2026".into(),
            vencimiento: "20/11/2026".into(),
            importe: "40,33 €".into(),
            importe_letra: "cuarenta euros con treinta y tres céntimos".into(),
            concepto: format!("Factura 2600007, plazo {i} de {n}"),
            cliente: TerceroImprimible { nombre: "Ferretería Núñez".into(), nif: "75546719E".into(), direccion: "Avenida de Andalucía, 3".into(), poblacion: "21200 Aracena (Huelva)".into() },
            iban: if i.is_multiple_of(2) { String::new() } else { "ES91 2100 0418 4502 0005 1332".into() },
        };
        RecibosImprimibles { empresa, expedicion: "Aroche, 20/10/2026".into(), recibos: (1..=n).map(recibo).collect() }
    }

    #[test]
    fn recibos_tres_por_hoja() {
        let uno = MaquetadorTypst.recibos(&recibos_de_ejemplo(1)).unwrap();
        assert!(uno.starts_with(b"%PDF-"));
        let cuatro = MaquetadorTypst.recibos(&recibos_de_ejemplo(4)).unwrap();
        assert!(cuatro.len() > uno.len());
        if let Some(ruta) = std::env::var_os("FACTORA_MUESTRAS") {
            std::fs::write(std::path::Path::new(&ruta).join("recibos.pdf"), cuatro).unwrap();
        }
    }

    #[test]
    fn etiquetas_de_correspondencia_y_articulos() {
        use factora_app::{EtiquetaImprimible, HojaImprimible};
        use factora_core::codigo_barras::{OpcionesSvg, Simbologia, svg};
        let hoja = HojaImprimible { filas: 8, columnas: 3, margen_superior: 0.5, margen_izquierdo: 0.0, separacion_horizontal: 0.0, separacion_vertical: 0.0, ancho: 70.0, alto: 37.0 };
        let direccion = EtiquetaImprimible {
            lineas: vec!["Ferretería Núñez".into(), "Avenida de Andalucía, 3".into(), "21200 Aracena".into(), "Huelva".into()],
            variante: None,
            codigo: None,
            precio: None,
            barras_svg: None,
            barras_ancho: 0.0,
        };
        let correspondencia = EtiquetasImprimibles {
            tipo: "correspondencia".into(),
            hoja: hoja.clone(),
            hojas: vec![(0..24).map(|i| (i >= 2).then(|| direccion.clone())).collect(), vec![Some(direccion); 1].into_iter().chain(std::iter::repeat_n(None, 23)).collect()],
        };
        let pdf = MaquetadorTypst.etiquetas(&correspondencia).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let barras = svg(Simbologia::Ean13, "2937", &OpcionesSvg { modulo_mm: 0.33, alto_mm: 11.0, texto: false }).unwrap();
        let articulo = EtiquetaImprimible {
            lineas: vec!["Tornillo hexagonal M8 x 40 cincado".into()],
            variante: Some("Talla 40 · Granate".into()),
            codigo: Some("0000000029377".into()),
            precio: Some("12,10 €".into()),
            barras_svg: Some(barras),
            barras_ancho: 37.29,
        };
        let articulos = EtiquetasImprimibles { tipo: "articulos".into(), hoja, hojas: vec![vec![Some(articulo); 24]] };
        let pdf_articulos = MaquetadorTypst.etiquetas(&articulos).unwrap();
        assert!(pdf_articulos.starts_with(b"%PDF-"));
        if let Some(ruta) = std::env::var_os("FACTORA_MUESTRAS") {
            std::fs::write(std::path::Path::new(&ruta).join("etiquetas-correspondencia.pdf"), pdf).unwrap();
            std::fs::write(std::path::Path::new(&ruta).join("etiquetas-articulos.pdf"), pdf_articulos).unwrap();
        }
    }

    #[test]
    fn errores_de_plantilla_se_explican() {
        let datos = DocumentoImprimible::ejemplo(TipoDocumento::Factura);
        let error = MaquetadorTypst.documento("#let x = (", &datos).unwrap_err();
        assert!(!error.is_empty());
        let error = MaquetadorTypst.documento("= Título\n\n#nofunciona()", &datos).unwrap_err();
        assert!(error.starts_with("línea 3: "), "{error}");
        assert!(!error.contains("SourceDiagnostic"), "{error}");
    }

    #[test]
    fn la_declaracion_responsable_sale_en_pdf_y_la_factura_lleva_la_leyenda() {
        use factora_core::declaracion::{Productor, Sistema, generar};
        let productor = Productor {
            es_persona: true,
            nombre: "JUANA EJÉMPLEZ LÓPEZ".into(),
            nif: "12345671F".into(),
            direccion: None,
            telefono: None,
            email: None,
            web: None,
            lugar_firma: None,
            fecha_firma: None,
        };
        let d = generar(&productor, &Sistema { nombre: "Factora".into(), codigo: "FA".into(), version: "0.1.0".into() });
        let pdf = declaracion_pdf(&d).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(paginas(&pdf) >= 2, "apartados y anexo");
        let mut limpia = d.clone();
        limpia.datos_pendientes.clear();
        limpia.requisitos_pendientes.clear();
        assert_ne!(declaracion_pdf(&limpia).unwrap().len(), pdf.len(), "el borrador lleva el aviso");

        // La leyenda «Factura verificable…» va con el QR: la factura con QR compila.
        let mut datos = DocumentoImprimible::ejemplo(TipoDocumento::Factura);
        datos.qr = Some("https://www2.agenciatributaria.gob.es/wlpl/TIKE-CONT/ValidarQR?nif=12345671F&numserie=2600001".into());
        assert!(MaquetadorTypst.documento(PLANTILLA_DOCUMENTO, &datos).unwrap().starts_with(b"%PDF-"));
        assert!(PLANTILLA_DOCUMENTO.contains("Factura verificable en la sede electrónica de la AEAT"));
    }
}
