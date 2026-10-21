//! Rechazos y devoluciones de adeudos directos SEPA que comunica el banco del acreedor.
//!
//! Se leen dos formatos ISO 20022:
//!
//! - `pain.002.001.03` (CustomerPaymentStatusReport): la guía de implantación de la banca española
//!   («Órdenes en formato ISO 20022 para emisión de Adeudos Directos SEPA — Esquema básico»,
//!   anexos de rechazos y de devoluciones) lo usa para los **rechazos** (antes del cargo al
//!   deudor) y, con el prefijo «DA» en la identificación del mensaje, para las **devoluciones**
//!   (después). En las devoluciones, las 10 primeras posiciones de `OrgnlMsgId` son la fecha del
//!   apunte en cuenta (AAAA-MM-DD). Se admiten también versiones posteriores del mensaje con la
//!   misma estructura.
//! - `camt.054.001.02` (BankToCustomerDebitCreditNotification): apuntes de cargo (`DBIT`) cuyo
//!   detalle lleva información de devolución (`RtrInf`). La estructura sale del esquema oficial
//!   (`esquemas/camt.054.001.02.xsd`).
//!
//! Cada adeudo se identifica por su referencia de extremo a extremo (`EndToEndId`), que en Factora
//! es el número del recibo. Este módulo solo lee el fichero: localizar los recibos y reabrirlos
//! es cosa de la aplicación.

use chrono::NaiveDate;
use roxmltree::{Document, Node};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Motivos de rechazo y devolución (atributo AT-R3 del reglamento del EPC) que recoge el anexo de
/// códigos de la guía española, con una descripción breve en español.
pub const MOTIVOS: &[(&str, &str)] = &[
    ("AC01", "Número de cuenta incorrecto (IBAN no válido)"),
    ("AC04", "Cuenta cancelada"),
    ("AC06", "Cuenta bloqueada o bloqueada para adeudos directos"),
    ("AG01", "La cuenta no admite adeudos directos por razones normativas"),
    ("AG02", "Código de operación o tipo de secuencia incorrecto"),
    ("AM04", "Saldo insuficiente"),
    ("AM05", "Operación duplicada"),
    ("BE01", "El titular de la cuenta no coincide con el deudor"),
    ("BE05", "Identificador del acreedor incorrecto"),
    ("CNOR", "La entidad del acreedor no está registrada"),
    ("DNOR", "La entidad del deudor no está registrada"),
    ("FF01", "Formato no válido"),
    ("MD01", "Mandato no válido o inexistente"),
    ("MD02", "Faltan datos del mandato o son incorrectos"),
    ("MD06", "El deudor pide la devolución de un adeudo autorizado"),
    ("MD07", "Deudor fallecido"),
    ("MS02", "Razón no especificada por el deudor"),
    ("MS03", "Razón no especificada por la entidad del deudor"),
    ("RC01", "Identificador de la entidad incorrecto (BIC no válido)"),
    ("RR01", "Falta la cuenta o la identificación del deudor (razones regulatorias)"),
    ("RR02", "Falta el nombre o la dirección del deudor (razones regulatorias)"),
    ("RR03", "Falta el nombre o la dirección del acreedor (razones regulatorias)"),
    ("RR04", "Razones regulatorias"),
    ("SL01", "Servicios específicos de la entidad del deudor"),
];

/// Descripción de un código de motivo; los que no están en la tabla se muestran tal cual.
pub fn descripcion_motivo(codigo: &str) -> String {
    let codigo = codigo.trim();
    match MOTIVOS.iter().find(|(c, _)| c.eq_ignore_ascii_case(codigo)) {
        Some((_, d)) => (*d).to_string(),
        None if codigo.is_empty() => "Motivo no indicado".into(),
        None => format!("Motivo {codigo}"),
    }
}

/// Normaliza un código de motivo: 1 a 4 letras o cifras, en mayúsculas (`ExternalStatusReason1Code`).
pub fn validar_motivo(codigo: &str) -> Option<String> {
    let c = codigo.trim().to_uppercase();
    ((1..=4).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(c)
}

/// Rechazo (antes de cargar al deudor) o devolución (después).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum ClaseDevolucion {
    Rechazo,
    Devolucion,
}

/// Un adeudo rechazado o devuelto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct AvisoDevolucion {
    /// Referencia de extremo a extremo del adeudo original (el número del recibo).
    pub referencia: String,
    /// Importe del adeudo original, si el fichero lo trae.
    pub importe: Option<Decimal>,
    /// Código de motivo (AT-R3), p. ej. «AM04».
    pub motivo: String,
    pub clase: ClaseDevolucion,
    /// Identificador de la remesa original, cuando el fichero lo indica (en los rechazos).
    pub remesa: Option<String>,
}

/// Rechazo de un bloque entero sin detalle de operaciones: toda la remesa (`bloque` vacío) o un
/// bloque de pago (`PmtInfId`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RechazoBloque {
    /// Identificación del mensaje original (el identificador de la remesa).
    pub remesa: String,
    pub bloque: Option<String>,
    pub motivo: String,
}

/// Contenido de un fichero de rechazos o devoluciones.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FicheroDevoluciones {
    /// «pain.002.001.03», «camt.054.001.02»…
    pub formato: String,
    /// Identificación del mensaje (MsgId).
    pub identificador: String,
    /// Fecha del apunte de las devoluciones o, si no consta, de creación del fichero.
    pub fecha: Option<NaiveDate>,
    pub avisos: Vec<AvisoDevolucion>,
    pub bloques: Vec<RechazoBloque>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorFicheroBanco {
    #[error("el fichero no es un XML válido: {0}")]
    Xml(String),
    #[error("el fichero no es de rechazos ni de devoluciones SEPA (se esperaba pain.002 o camt.054, y es «{0}»)")]
    Formato(String),
}

const ESPACIO_ISO: &str = "urn:iso:std:iso:20022:tech:xsd:";

fn hijos<'a, 'i>(nodo: Node<'a, 'i>, nombre: &'static str) -> impl Iterator<Item = Node<'a, 'i>> {
    nodo.children().filter(move |n| n.is_element() && n.tag_name().name() == nombre)
}

/// Primer descendiente por una ruta de hijos («Rsn/Cd»).
fn en<'a, 'i>(nodo: Node<'a, 'i>, ruta: &str) -> Option<Node<'a, 'i>> {
    ruta.split('/').try_fold(nodo, |n, paso| n.children().find(|h| h.is_element() && h.tag_name().name() == paso))
}

fn texto_en(nodo: Node<'_, '_>, ruta: &str) -> Option<String> {
    en(nodo, ruta).and_then(|n| n.text()).map(str::trim).filter(|t| !t.is_empty()).map(str::to_string)
}

fn importe_en(nodo: Node<'_, '_>, ruta: &str) -> Option<Decimal> {
    texto_en(nodo, ruta).and_then(|t| t.parse().ok())
}

fn fecha_de(texto: &str) -> Option<NaiveDate> {
    texto.get(..10).and_then(|f| NaiveDate::parse_from_str(f, "%Y-%m-%d").ok())
}

/// Motivo de un `StsRsnInf` o `RtrInf`: el código o, si no hay, el propietario.
fn motivo(nodo: Option<Node<'_, '_>>, contenedor: &'static str) -> Option<String> {
    let nodo = nodo?;
    hijos(nodo, contenedor).find_map(|i| texto_en(i, "Rsn/Cd").or_else(|| texto_en(i, "Rsn/Prtry")))
}

fn documento(xml: &str) -> Result<Document<'_>, ErrorFicheroBanco> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    Document::parse(xml).map_err(|e| ErrorFicheroBanco::Xml(e.to_string()))
}

/// Lee un fichero de rechazos o devoluciones (pain.002 o camt.054; se distingue por el espacio
/// de nombres).
pub fn leer(xml: &str) -> Result<FicheroDevoluciones, ErrorFicheroBanco> {
    let doc = documento(xml)?;
    let raiz = doc.root_element();
    let espacio = raiz.tag_name().namespace().unwrap_or_default();
    let formato = espacio.strip_prefix(ESPACIO_ISO).unwrap_or(espacio).to_string();
    if formato.starts_with("pain.002.") {
        Ok(leer_pain002(raiz, formato))
    } else if formato.starts_with("camt.054.") {
        Ok(leer_camt054(raiz, formato))
    } else {
        Err(ErrorFicheroBanco::Formato(if formato.is_empty() { raiz.tag_name().name().to_string() } else { formato }))
    }
}

fn leer_pain002(raiz: Node<'_, '_>, formato: String) -> FicheroDevoluciones {
    let informe = raiz.children().find(Node::is_element).unwrap_or(raiz);
    let identificador = texto_en(informe, "GrpHdr/MsgId").unwrap_or_default();
    let creacion = texto_en(informe, "GrpHdr/CreDtTm").and_then(|f| fecha_de(&f));
    let clase = if identificador.starts_with("DA") { ClaseDevolucion::Devolucion } else { ClaseDevolucion::Rechazo };
    let grupo = en(informe, "OrgnlGrpInfAndSts");
    let remesa = grupo.and_then(|g| texto_en(g, "OrgnlMsgId")).unwrap_or_default();
    let fecha = match clase {
        ClaseDevolucion::Devolucion => fecha_de(&remesa).or(creacion),
        ClaseDevolucion::Rechazo => creacion,
    };
    let estado_grupo = grupo.and_then(|g| texto_en(g, "GrpSts"));
    let motivo_grupo = motivo(grupo, "StsRsnInf");

    let mut avisos = Vec::new();
    let mut bloques = Vec::new();
    let pagos: Vec<_> = hijos(informe, "OrgnlPmtInfAndSts").collect();
    for pago in &pagos {
        let estado_pago = texto_en(*pago, "PmtInfSts").or_else(|| estado_grupo.clone());
        let motivo_pago = motivo(Some(*pago), "StsRsnInf").or_else(|| motivo_grupo.clone());
        let operaciones: Vec<_> = hijos(*pago, "TxInfAndSts").collect();
        if operaciones.is_empty() {
            if estado_pago.as_deref() == Some("RJCT") {
                bloques.push(RechazoBloque {
                    remesa: remesa.clone(),
                    bloque: texto_en(*pago, "OrgnlPmtInfId"),
                    motivo: motivo_pago.unwrap_or_default(),
                });
            }
            continue;
        }
        for op in operaciones {
            // Sin estado propio, una operación de un informe de rechazos es un rechazo.
            let estado = texto_en(op, "TxSts").or_else(|| estado_pago.clone()).unwrap_or_else(|| "RJCT".into());
            if estado != "RJCT" {
                continue;
            }
            avisos.push(AvisoDevolucion {
                referencia: texto_en(op, "OrgnlEndToEndId").unwrap_or_default(),
                importe: importe_en(op, "OrgnlTxRef/Amt/InstdAmt"),
                motivo: motivo(Some(op), "StsRsnInf").or_else(|| motivo_pago.clone()).unwrap_or_default(),
                clase,
                // En las devoluciones, OrgnlMsgId no es el de la remesa (lleva la fecha del apunte).
                remesa: (clase == ClaseDevolucion::Rechazo && !remesa.is_empty()).then(|| remesa.clone()),
            });
        }
    }
    if pagos.is_empty() && estado_grupo.as_deref() == Some("RJCT") {
        bloques.push(RechazoBloque { remesa, bloque: None, motivo: motivo_grupo.unwrap_or_default() });
    }
    FicheroDevoluciones { formato, identificador, fecha, avisos, bloques }
}

fn leer_camt054(raiz: Node<'_, '_>, formato: String) -> FicheroDevoluciones {
    let aviso = raiz.children().find(Node::is_element).unwrap_or(raiz);
    let identificador = texto_en(aviso, "GrpHdr/MsgId").unwrap_or_default();
    let mut fecha = None;
    let mut avisos = Vec::new();
    for notificacion in hijos(aviso, "Ntfctn") {
        for apunte in hijos(notificacion, "Ntry") {
            if texto_en(apunte, "CdtDbtInd").as_deref() != Some("DBIT") || texto_en(apunte, "RvslInd").as_deref() == Some("true") {
                continue;
            }
            let fecha_apunte = texto_en(apunte, "BookgDt/Dt").or_else(|| texto_en(apunte, "BookgDt/DtTm")).and_then(|f| fecha_de(&f));
            let detalles: Vec<_> = hijos(apunte, "NtryDtls").flat_map(|d| hijos(d, "TxDtls")).collect();
            let unico = detalles.len() == 1;
            for detalle in detalles {
                let Some(codigo) = motivo(Some(detalle), "RtrInf") else {
                    continue;
                };
                fecha = fecha.or(fecha_apunte);
                let importe = importe_en(detalle, "AmtDtls/TxAmt/Amt")
                    .or_else(|| importe_en(detalle, "AmtDtls/InstdAmt/Amt"))
                    .or_else(|| importe_en(detalle, "Amt"))
                    .or_else(|| if unico { importe_en(apunte, "Amt") } else { None });
                avisos.push(AvisoDevolucion {
                    referencia: texto_en(detalle, "Refs/EndToEndId").unwrap_or_default(),
                    importe,
                    motivo: codigo,
                    clase: ClaseDevolucion::Devolucion,
                    remesa: None,
                });
            }
        }
    }
    let fecha = fecha.or_else(|| texto_en(aviso, "GrpHdr/CreDtTm").and_then(|f| fecha_de(&f)));
    FicheroDevoluciones { formato, identificador, fecha, avisos, bloques: Vec::new() }
}

/// Bloques de pago (PmtInfId) de un fichero pain.008 con las referencias de sus adeudos
/// (EndToEndId), para resolver un rechazo de bloque o de remesa entera.
pub fn referencias_pain008(xml: &str) -> Result<Vec<(String, Vec<String>)>, ErrorFicheroBanco> {
    let doc = documento(xml)?;
    let iniciacion = doc.root_element().children().find(Node::is_element).ok_or_else(|| ErrorFicheroBanco::Formato("vacío".into()))?;
    Ok(hijos(iniciacion, "PmtInf")
        .map(|p| {
            let refs = hijos(p, "DrctDbtTxInf").filter_map(|t| texto_en(t, "PmtId/EndToEndId")).collect();
            (texto_en(p, "PmtInfId").unwrap_or_default(), refs)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    const DEVOLUCIONES: &str = include_str!("../datos_prueba/devoluciones.pain.002.xml");
    const RECHAZOS: &str = include_str!("../datos_prueba/rechazos.pain.002.xml");
    const RECHAZO_TOTAL: &str = include_str!("../datos_prueba/rechazo_total.pain.002.xml");
    const CAMT: &str = include_str!("../datos_prueba/devoluciones.camt.054.xml");

    fn fecha(d: u32, m: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn aviso(referencia: &str, importe: Option<Decimal>, motivo: &str, clase: ClaseDevolucion) -> AvisoDevolucion {
        let remesa = (clase == ClaseDevolucion::Rechazo).then(|| "FACTORA-00001-20261020-1".to_string());
        AvisoDevolucion { referencia: referencia.into(), importe, motivo: motivo.into(), clase, remesa }
    }

    #[test]
    fn devoluciones_en_pain002() {
        let f = leer(DEVOLUCIONES).unwrap();
        assert_eq!((f.formato.as_str(), f.identificador.as_str()), ("pain.002.001.03", "DA2026112500001"));
        assert_eq!(f.fecha, Some(fecha(24, 11)), "fecha del apunte: 10 primeras posiciones de OrgnlMsgId");
        assert_eq!(
            f.avisos,
            [
                aviso("2600001-1", Some(dec!(60.50)), "AM04", ClaseDevolucion::Devolucion),
                aviso("RM00001", Some(dec!(25.00)), "MD06", ClaseDevolucion::Devolucion),
            ]
        );
        assert!(f.bloques.is_empty());
    }

    #[test]
    fn rechazos_en_pain002_por_operacion_y_por_bloque() {
        let f = leer(RECHAZOS).unwrap();
        assert_eq!(f.fecha, Some(fecha(21, 10)), "fecha de creación");
        assert_eq!(f.avisos, [aviso("2600002-1", Some(dec!(121.00)), "AC04", ClaseDevolucion::Rechazo)], "la aceptada no cuenta");
        assert_eq!(
            f.bloques,
            [RechazoBloque { remesa: "FACTORA-00001-20261020-1".into(), bloque: Some("FACTORA-00001-20261020-1-2".into()), motivo: "MS03".into() }]
        );
        let total = leer(RECHAZO_TOTAL).unwrap();
        assert!(total.avisos.is_empty());
        assert_eq!(total.bloques, [RechazoBloque { remesa: "FACTORA-00001-20261020-1".into(), bloque: None, motivo: "FF01".into() }]);
    }

    #[test]
    fn devoluciones_en_camt054() {
        let f = leer(CAMT).unwrap();
        assert_eq!((f.formato.as_str(), f.fecha), ("camt.054.001.02", Some(fecha(26, 11))));
        assert_eq!(
            f.avisos,
            [
                aviso("2600001-2", Some(dec!(60.50)), "AC04", ClaseDevolucion::Devolucion),
                aviso("RM00002", Some(dec!(10.00)), "MS02", ClaseDevolucion::Devolucion),
            ],
            "el abono y el cargo sin devolución no cuentan"
        );
    }

    #[test]
    fn ficheros_que_no_son_de_devoluciones() {
        assert!(matches!(leer("no es xml"), Err(ErrorFicheroBanco::Xml(_))));
        let pain008 = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.008.001.02"><CstmrDrctDbtInitn/></Document>"#;
        assert_eq!(leer(pain008), Err(ErrorFicheroBanco::Formato("pain.008.001.02".into())));
        assert_eq!(leer("<Hola/>"), Err(ErrorFicheroBanco::Formato("Hola".into())));
    }

    #[test]
    fn motivos() {
        assert_eq!(descripcion_motivo("am04"), "Saldo insuficiente");
        assert_eq!(descripcion_motivo("ZZ99"), "Motivo ZZ99");
        assert_eq!(descripcion_motivo(""), "Motivo no indicado");
        assert_eq!(validar_motivo(" md06 "), Some("MD06".into()));
        assert_eq!(validar_motivo("MD-6"), None);
        assert_eq!(validar_motivo("ABCDE"), None);
    }

    #[test]
    fn referencias_de_un_pain008() {
        let xml = crate::sepa::pain008(&crate::sepa::RemesaSepa {
            identificador: "R-1".into(),
            creacion: fecha(20, 10).and_hms_opt(0, 0, 0).unwrap(),
            acreedor: crate::sepa::Acreedor { nombre: "A".into(), iban: "ES3615638328247883653330".into(), bic: String::new(), identificador: "ES98ZZZ12345671F".into() },
            adeudos: ["1-1", "1-2"]
                .iter()
                .enumerate()
                .map(|(i, r)| crate::sepa::Adeudo {
                    referencia: (*r).into(),
                    importe: dec!(1),
                    fecha_cobro: fecha(21 + i as u32, 10),
                    secuencia: crate::sepa::Secuencia::Recurrente,
                    mandato: "M".into(),
                    fecha_firma: fecha(1, 1),
                    deudor: "D".into(),
                    iban: "ES9121000418450200051332".into(),
                    bic: String::new(),
                    concepto: String::new(),
                })
                .collect(),
        });
        assert_eq!(referencias_pain008(&xml).unwrap(), [("R-1-1".to_string(), vec!["1-1".to_string()]), ("R-1-2".into(), vec!["1-2".into()])]);
    }

    /// Los ficheros de ejemplo cumplen los esquemas oficiales de ISO 20022.
    #[test]
    #[ignore = "necesita xmllint (libxml2): cargo test -p factora-core -- --ignored xsd"]
    fn xsd_ficheros_de_ejemplo_validan() {
        crate::pruebas_xsd::validar("pain.002.001.03", DEVOLUCIONES);
        crate::pruebas_xsd::validar("pain.002.001.03", RECHAZOS);
        crate::pruebas_xsd::validar("pain.002.001.03", RECHAZO_TOTAL);
        crate::pruebas_xsd::validar("camt.054.001.02", CAMT);
    }
}
