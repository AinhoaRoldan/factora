//! Adeudos directos SEPA (esquema CORE): identificador de acreedor, BIC, mandatos y el fichero
//! XML ISO 20022 `pain.008.001.02` que se entrega al banco.
//!
//! FactuCont genera remesas en las normas AEB 19.14/19.15 y AEB 19/58. **Diferencia intencionada**:
//! las normas AEB están obsoletas y COR1 desapareció en 2017, así que Factora solo genera el XML
//! `pain.008` del esquema CORE. Todos los adeudos van como recurrentes (`RCUR`): desde noviembre
//! de 2016 el reglamento del EPC ya no exige marcar el primero como `FRST` (lo recoge la guía de
//! implantación de la banca española, «Órdenes en formato ISO 20022 para emisión de Adeudos
//! Directos SEPA — Esquema básico», versión RB 2019, histórico de cambios de noviembre de 2016).
//!
//! El XML se valida contra el esquema oficial de ISO 20022 (`esquemas/pain.008.001.02.xsd`) en
//! una prueba que usa `xmllint` y además sigue las reglas de esa guía: juego de caracteres latino
//! básico, identificadores sin «/» al principio ni al final ni «//», importes con dos decimales
//! entre 0,01 y 999.999.999,99 y «NOTPROVIDED» cuando no se indica el BIC.

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::dinero::redondear;
use crate::nif;

/// Código de actividad («sufijo») por omisión del identificador de acreedor.
pub const SUFIJO_POR_OMISION: &str = "ZZZ";
/// Longitud máxima de los identificadores del XML (MsgId, EndToEndId, MndtId…).
pub const LONGITUD_IDENTIFICADOR: usize = 35;
/// Longitud máxima de los nombres (Nm).
pub const LONGITUD_NOMBRE: usize = 70;
/// Longitud máxima del concepto no estructurado (Ustrd).
pub const LONGITUD_CONCEPTO: usize = 140;
/// Importe máximo de un adeudo (11 dígitos, 2 de ellos decimales).
pub const IMPORTE_MAXIMO: Decimal = Decimal::from_parts(0x4876_E7FF, 0x17, 0, false, 2);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorSepa {
    #[error("el identificador de acreedor «{0}» no tiene un formato válido (p. ej. ES98ZZZ12345671F)")]
    Formato(String),
    #[error("los dígitos de control del identificador «{0}» no son correctos (deberían ser {1:02})")]
    Control(String, u32),
    #[error("el BIC «{0}» no es válido: 8 u 11 caracteres (banco, país, localidad y oficina)")]
    Bic(String),
    #[error("la referencia del mandato admite hasta 35 letras, cifras y / - ? : ( ) . , ' + o espacio")]
    Mandato,
}

/// Dígitos de control (AT-02) del identificador de acreedor: ISO 7064 mod 97-10 sobre el
/// identificador nacional seguido del país y «00» (el sufijo no interviene).
pub fn control_acreedor(pais: &str, identificador_nacional: &str) -> u32 {
    let texto = format!("{identificador_nacional}{pais}00");
    let resto = texto.chars().filter(char::is_ascii_alphanumeric).fold(0u32, |resto, c| {
        let valor = c.to_digit(36).unwrap_or_default();
        if valor >= 10 { (resto * 100 + valor) % 97 } else { (resto * 10 + valor) % 97 }
    });
    98 - resto
}

/// Identificador de acreedor español a partir del NIF de la empresa y su sufijo («ZZZ» si va vacío).
pub fn identificador_acreedor(nif: &str, sufijo: &str) -> String {
    let nif: String = nif.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase();
    let sufijo = if sufijo.trim().is_empty() { SUFIJO_POR_OMISION.to_string() } else { sufijo.trim().to_uppercase() };
    format!("ES{:02}{sufijo}{nif}", control_acreedor("ES", &nif))
}

/// Cambia el sufijo (código de actividad, posiciones 5 a 7) de un identificador de acreedor ya
/// válido. Los dígitos de control no dependen del sufijo, así que el resultado sigue siendo válido.
/// Un sufijo vacío deja el identificador como estaba.
pub fn con_sufijo(identificador: &str, sufijo: &str) -> String {
    let sufijo = sufijo.trim().to_uppercase();
    if sufijo.is_empty() || identificador.len() < 7 || !identificador.is_char_boundary(7) {
        return identificador.to_string();
    }
    format!("{}{sufijo}{}", &identificador[..4], &identificador[7..])
}

/// Normaliza (sin espacios, en mayúsculas) y valida un identificador de acreedor SEPA.
/// En España el identificador nacional es el NIF, que también se comprueba.
pub fn validar_identificador_acreedor(entrada: &str) -> Result<String, ErrorSepa> {
    let id: String = entrada.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    let formato = || ErrorSepa::Formato(entrada.trim().to_string());
    let b = id.as_bytes();
    if !(8..=35).contains(&id.len())
        || !b[..2].iter().all(u8::is_ascii_uppercase)
        || !b[2..4].iter().all(u8::is_ascii_digit)
        || !b.iter().all(u8::is_ascii_alphanumeric)
    {
        return Err(formato());
    }
    let (pais, nacional) = (&id[..2], &id[7..]);
    if pais == "ES" && (nacional.len() != 9 || nif::validar(nacional).is_err()) {
        return Err(formato());
    }
    let control = control_acreedor(pais, nacional);
    if id[2..4].parse::<u32>().ok() != Some(control) {
        return Err(ErrorSepa::Control(id, control));
    }
    Ok(id)
}

/// Normaliza y valida un BIC (ISO 9362): 4 letras de banco, 2 de país, 2 de localidad y 3 opcionales
/// de oficina. Sigue el patrón `BICIdentifier` del esquema ISO 20022:
/// `[A-Z]{6}[A-Z2-9][A-NP-Z0-9]([A-Z0-9]{3})?`.
pub fn validar_bic(entrada: &str) -> Result<String, ErrorSepa> {
    let bic = entrada.trim().replace(' ', "").to_uppercase();
    let b = bic.as_bytes();
    let valido = matches!(bic.len(), 8 | 11)
        && b[..6].iter().all(u8::is_ascii_uppercase)
        && (b[6].is_ascii_uppercase() || (b'2'..=b'9').contains(&b[6]))
        && ((b[7].is_ascii_uppercase() && b[7] != b'O') || b[7].is_ascii_digit())
        && b[8..].iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    if valido { Ok(bic) } else { Err(ErrorSepa::Bic(entrada.trim().into())) }
}

/// Valida la referencia única del mandato (hasta 35 caracteres del juego SEPA).
pub fn validar_mandato(referencia: &str) -> Result<String, ErrorSepa> {
    let r = referencia.trim();
    if r.is_empty() || r.chars().count() > LONGITUD_IDENTIFICADOR || texto(r, LONGITUD_IDENTIFICADOR) != r {
        return Err(ErrorSepa::Mandato);
    }
    Ok(r.into())
}

/// Texto en el juego de caracteres latino básico de SEPA: quita tildes, cambia «ñ» por «n», los
/// demás caracteres no admitidos por espacios, y lo recorta a `maximo` caracteres.
pub fn texto(entrada: &str, maximo: usize) -> String {
    let convertido: String = entrada
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'Á' | 'À' | 'Ä' | 'Â' => 'A',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'É' | 'È' | 'Ë' | 'Ê' => 'E',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'Í' | 'Ì' | 'Ï' | 'Î' => 'I',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'Ó' | 'Ò' | 'Ö' | 'Ô' => 'O',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'Ú' | 'Ù' | 'Ü' | 'Û' => 'U',
            'ñ' => 'n',
            'Ñ' => 'N',
            'ç' => 'c',
            'Ç' => 'C',
            c if c.is_ascii_alphanumeric() || "/-?:().,'+ ".contains(c) => c,
            _ => ' ',
        })
        .collect();
    let compacto = convertido.split_whitespace().collect::<Vec<_>>().join(" ");
    compacto.chars().take(maximo).collect::<String>().trim_end().to_string()
}

/// Referencia o identificador del XML (MsgId, PmtInfId, EndToEndId, MndtId): texto SEPA de hasta
/// 35 caracteres que, según la guía española, no empieza ni termina por «/» ni contiene «//».
/// Si no queda nada, «NOTPROVIDED».
pub fn identificador(entrada: &str) -> String {
    let mut id = texto(entrada, LONGITUD_IDENTIFICADOR);
    while id.contains("//") {
        id = id.replace("//", "/");
    }
    let id = id.trim_matches(|c| c == '/' || c == ' ').to_string();
    if id.is_empty() { "NOTPROVIDED".into() } else { id }
}

/// Secuencia del adeudo dentro del mandato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Secuencia {
    /// Primer adeudo de un mandato recurrente.
    Primero,
    /// Adeudo recurrente.
    Recurrente,
    /// Adeudo único (mandato de un solo uso).
    Unico,
}

impl Secuencia {
    fn codigo(self) -> &'static str {
        match self {
            Self::Primero => "FRST",
            Self::Recurrente => "RCUR",
            Self::Unico => "OOFF",
        }
    }
}

/// Empresa que cobra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Acreedor {
    pub nombre: String,
    pub iban: String,
    /// Puede ir vacío: dentro de la zona SEPA el banco lo deduce del IBAN.
    pub bic: String,
    /// Identificador de acreedor (AT-02), p. ej. «ES98ZZZ12345671F».
    pub identificador: String,
}

/// Un recibo domiciliado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Adeudo {
    /// Referencia de extremo a extremo (vuelve en las devoluciones): número de factura y plazo.
    pub referencia: String,
    pub importe: Decimal,
    /// Fecha de cobro solicitada.
    pub fecha_cobro: NaiveDate,
    pub secuencia: Secuencia,
    pub mandato: String,
    pub fecha_firma: NaiveDate,
    pub deudor: String,
    pub iban: String,
    pub bic: String,
    pub concepto: String,
}

/// Remesa completa lista para convertirse en XML.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RemesaSepa {
    /// Identificador único del mensaje (MsgId).
    pub identificador: String,
    pub creacion: NaiveDateTime,
    pub acreedor: Acreedor,
    pub adeudos: Vec<Adeudo>,
}

fn escapar(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// Importe con punto decimal y siempre dos decimales («537.00»).
fn importe(valor: Decimal) -> String {
    format!("{:.2}", redondear(valor))
}

/// Nombre (Nm): obligatorio y de 1 a 70 caracteres.
fn nombre(entrada: &str) -> String {
    let n = texto(entrada, LONGITUD_NOMBRE);
    escapar(if n.is_empty() { "NOTPROVIDED" } else { &n })
}

/// Entidad: el BIC si es válido; si no (o no se sabe), «NOTPROVIDED», como pide la guía.
fn agente(bic: &str) -> String {
    match validar_bic(bic) {
        Ok(bic) => format!("<FinInstnId><BIC>{bic}</BIC></FinInstnId>"),
        Err(_) => "<FinInstnId><Othr><Id>NOTPROVIDED</Id></Othr></FinInstnId>".into(),
    }
}

/// Comprueba que el importe de un adeudo está entre 0,01 y 999.999.999,99 €.
pub fn importe_admitido(valor: Decimal) -> bool {
    let v = redondear(valor);
    v >= Decimal::new(1, 2) && v <= IMPORTE_MAXIMO
}

/// Identificador del bloque de pago `indice` (desde 0) de una remesa: «MsgId-1», «MsgId-2»…
pub fn id_bloque_pago(identificador_remesa: &str, indice: usize) -> String {
    format!("{identificador_remesa}-{}", indice + 1)
}

/// Fichero `pain.008.001.02`. Los adeudos se agrupan en un bloque de pago (PmtInf) por fecha de
/// cobro y secuencia, en ese orden; dentro de cada bloque conservan el orden recibido.
pub fn pain008(remesa: &RemesaSepa) -> String {
    let a = &remesa.acreedor;
    let total: Decimal = remesa.adeudos.iter().map(|d| redondear(d.importe)).sum();
    let mut bloques: BTreeMap<(NaiveDate, Secuencia), Vec<&Adeudo>> = BTreeMap::new();
    for d in &remesa.adeudos {
        bloques.entry((d.fecha_cobro, d.secuencia)).or_default().push(d);
    }
    let nombre_acreedor = nombre(&a.nombre);
    let mut x = String::new();
    x.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    x.push_str("<Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:pain.008.001.02\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n");
    x.push_str("  <CstmrDrctDbtInitn>\n");
    x.push_str("    <GrpHdr>\n");
    x.push_str(&format!("      <MsgId>{}</MsgId>\n", escapar(&identificador(&remesa.identificador))));
    x.push_str(&format!("      <CreDtTm>{}</CreDtTm>\n", remesa.creacion.format("%Y-%m-%dT%H:%M:%S")));
    x.push_str(&format!("      <NbOfTxs>{}</NbOfTxs>\n", remesa.adeudos.len()));
    x.push_str(&format!("      <CtrlSum>{}</CtrlSum>\n", importe(total)));
    x.push_str(&format!(
        "      <InitgPty><Nm>{nombre_acreedor}</Nm><Id><OrgId><Othr><Id>{}</Id></Othr></OrgId></Id></InitgPty>\n",
        escapar(&a.identificador)
    ));
    x.push_str("    </GrpHdr>\n");
    for (i, ((fecha, secuencia), adeudos)) in bloques.iter().enumerate() {
        let suma: Decimal = adeudos.iter().map(|d| redondear(d.importe)).sum();
        x.push_str("    <PmtInf>\n");
        x.push_str(&format!("      <PmtInfId>{}</PmtInfId>\n", escapar(&identificador(&id_bloque_pago(&remesa.identificador, i)))));
        x.push_str("      <PmtMtd>DD</PmtMtd>\n");
        x.push_str("      <BtchBookg>true</BtchBookg>\n");
        x.push_str(&format!("      <NbOfTxs>{}</NbOfTxs>\n", adeudos.len()));
        x.push_str(&format!("      <CtrlSum>{}</CtrlSum>\n", importe(suma)));
        x.push_str(&format!(
            "      <PmtTpInf><SvcLvl><Cd>SEPA</Cd></SvcLvl><LclInstrm><Cd>CORE</Cd></LclInstrm><SeqTp>{}</SeqTp></PmtTpInf>\n",
            secuencia.codigo()
        ));
        x.push_str(&format!("      <ReqdColltnDt>{}</ReqdColltnDt>\n", fecha.format("%Y-%m-%d")));
        x.push_str(&format!("      <Cdtr><Nm>{nombre_acreedor}</Nm></Cdtr>\n"));
        x.push_str(&format!("      <CdtrAcct><Id><IBAN>{}</IBAN></Id></CdtrAcct>\n", escapar(&a.iban)));
        x.push_str(&format!("      <CdtrAgt>{}</CdtrAgt>\n", agente(&a.bic)));
        x.push_str("      <ChrgBr>SLEV</ChrgBr>\n");
        x.push_str(&format!(
            "      <CdtrSchmeId><Id><PrvtId><Othr><Id>{}</Id><SchmeNm><Prtry>SEPA</Prtry></SchmeNm></Othr></PrvtId></Id></CdtrSchmeId>\n",
            escapar(&a.identificador)
        ));
        for d in adeudos {
            x.push_str("      <DrctDbtTxInf>\n");
            x.push_str(&format!(
                "        <PmtId><EndToEndId>{}</EndToEndId></PmtId>\n",
                escapar(&identificador(&d.referencia))
            ));
            x.push_str(&format!("        <InstdAmt Ccy=\"EUR\">{}</InstdAmt>\n", importe(d.importe)));
            x.push_str(&format!(
                "        <DrctDbtTx><MndtRltdInf><MndtId>{}</MndtId><DtOfSgntr>{}</DtOfSgntr></MndtRltdInf></DrctDbtTx>\n",
                escapar(&identificador(&d.mandato)),
                d.fecha_firma.format("%Y-%m-%d")
            ));
            x.push_str(&format!("        <DbtrAgt>{}</DbtrAgt>\n", agente(&d.bic)));
            x.push_str(&format!("        <Dbtr><Nm>{}</Nm></Dbtr>\n", nombre(&d.deudor)));
            x.push_str(&format!("        <DbtrAcct><Id><IBAN>{}</IBAN></Id></DbtrAcct>\n", escapar(&d.iban)));
            let concepto = texto(&d.concepto, LONGITUD_CONCEPTO);
            if !concepto.is_empty() {
                x.push_str(&format!("        <RmtInf><Ustrd>{}</Ustrd></RmtInf>\n", escapar(&concepto)));
            }
            x.push_str("      </DrctDbtTxInf>\n");
        }
        x.push_str("    </PmtInf>\n");
    }
    x.push_str("  </CstmrDrctDbtInitn>\n");
    x.push_str("</Document>\n");
    x
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    fn fecha(d: u32, m: u32, a: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    #[test]
    fn identificador_de_acreedor() {
        assert_eq!(identificador_acreedor("12345671F", ""), "ES98ZZZ12345671F");
        assert_eq!(identificador_acreedor("12345671-f", "001"), "ES9800112345671F");
        assert_eq!(validar_identificador_acreedor("es98 zzz 12345671f"), Ok("ES98ZZZ12345671F".into()));
        assert_eq!(validar_identificador_acreedor("ES70000B12345678").unwrap_err(), ErrorSepa::Formato("ES70000B12345678".into()), "NIF incorrecto");
        assert_eq!(validar_identificador_acreedor("ES71ZZZ12345671F"), Err(ErrorSepa::Control("ES71ZZZ12345671F".into(), 98)));
        assert!(matches!(validar_identificador_acreedor("ES7"), Err(ErrorSepa::Formato(_))));
        assert_eq!(con_sufijo("ES98ZZZ12345671F", "a01"), "ES98A0112345671F");
        assert_eq!(validar_identificador_acreedor(&con_sufijo("ES98ZZZ12345671F", "000")), Ok("ES9800012345671F".into()));
        assert_eq!(con_sufijo("ES98ZZZ12345671F", " "), "ES98ZZZ12345671F");
        assert_eq!(control_acreedor("ES", "75546719E"), 41);
    }

    #[test]
    fn bic_y_mandato() {
        assert_eq!(validar_bic("caix es bb xxx"), Ok("CAIXESBBXXX".into()));
        assert_eq!(validar_bic("BSCHESMM"), Ok("BSCHESMM".into()));
        assert!(validar_bic("CAIX12BB").is_err());
        assert!(validar_bic("CAIXESBBX").is_err());
        // Patrón BICIdentifier del XSD: la 7.ª no puede ser 0 ni 1 y la 8.ª no puede ser «O».
        assert!(validar_bic("CAIXES1B").is_err());
        assert!(validar_bic("CAIXESBO").is_err());
        assert_eq!(validar_bic("CAIXES2A"), Ok("CAIXES2A".into()));
        assert!(validar_bic("CAIXESBBxx-").is_err());
        assert_eq!(validar_mandato(" M-000001 "), Ok("M-000001".into()));
        assert!(validar_mandato("ÑU").is_err());
        assert!(validar_mandato(&"X".repeat(36)).is_err());
    }

    #[test]
    fn texto_en_juego_latino() {
        assert_eq!(texto("Ferretería Núñez & Cía. «S.L.»", 70), "Ferreteria Nunez Cia. S.L.");
        assert_eq!(texto("abcdef", 3), "abc");
    }

    #[test]
    fn identificadores_segun_la_guia_espanola() {
        assert_eq!(identificador("/A//B///C/"), "A/B/C");
        assert_eq!(identificador("Nº 7 «ñ»"), "N 7 n");
        assert_eq!(identificador("//"), "NOTPROVIDED");
        assert_eq!(identificador(&"9".repeat(40)).len(), 35);
        assert!(importe_admitido(dec!(0.01)) && importe_admitido(dec!(999999999.99)));
        assert!(!importe_admitido(dec!(0.004)) && !importe_admitido(dec!(-5)) && !importe_admitido(dec!(1000000000)));
    }

    /// Remesa con todo lo que puede salir raro: caracteres no SEPA, nombres vacíos, BIC no
    /// válidos, conceptos vacíos, varias fechas y secuencias.
    fn remesa_completa() -> RemesaSepa {
        let adeudo = |n: u32, secuencia, bic: &str, deudor: &str, concepto: &str| Adeudo {
            referencia: format!("/26000{n}//{n}/"),
            importe: Decimal::new(i64::from(n) * 1001, 2),
            fecha_cobro: fecha(20 + n % 3, 11, 2026),
            secuencia,
            mandato: format!("M-{n}"),
            fecha_firma: fecha(1, 1, 2026),
            deudor: deudor.into(),
            iban: "ES9121000418450200051332".into(),
            bic: bic.into(),
            concepto: concepto.into(),
        };
        RemesaSepa {
            identificador: "FACTORA-00001-20261020-1".into(),
            creacion: fecha(20, 10, 2026).and_hms_opt(9, 5, 7).unwrap(),
            acreedor: Acreedor {
                nombre: "Peña & Hijos <S.L.> «Ñandú»".into(),
                iban: "ES3615638328247883653330".into(),
                bic: "CAIXESBBXXX".into(),
                identificador: "ES98ZZZ12345671F".into(),
            },
            adeudos: vec![
                adeudo(1, Secuencia::Recurrente, "", "José Muñoz", "Factura 1"),
                adeudo(2, Secuencia::Primero, "CAIXESBB", "€€€", ""),
                adeudo(3, Secuencia::Unico, "MAL", &"X".repeat(90), &"á".repeat(200)),
                adeudo(4, Secuencia::Recurrente, "BSCHESMMXXX", "O'Brien \"Jr\"", "a//b"),
            ],
        }
    }

    #[test]
    fn xml_pain008_sigue_las_reglas_de_longitud_y_caracteres() {
        let xml = pain008(&remesa_completa());
        assert!(xml.contains("<EndToEndId>260001/1</EndToEndId>") && !xml.contains("<EndToEndId>/"));
        assert!(xml.contains("<Dbtr><Nm>NOTPROVIDED</Nm></Dbtr>"), "un nombre que se queda vacío");
        assert!(xml.contains(&format!("<Dbtr><Nm>{}</Nm></Dbtr>", "X".repeat(70))));
        assert!(xml.contains("<Nm>Pena Hijos S.L. Nandu</Nm>"));
        assert!(xml.contains("<Dbtr><Nm>O&apos;Brien Jr</Nm></Dbtr>"));
        assert!(xml.contains("<InstdAmt Ccy=\"EUR\">10.01</InstdAmt>") && xml.contains("<InstdAmt Ccy=\"EUR\">40.04</InstdAmt>"));
        assert!(xml.contains("<CtrlSum>100.10</CtrlSum>"));
        assert_eq!(xml.matches("<RmtInf>").count(), 3, "sin concepto no va RmtInf (Ustrd no puede ir vacío)");
        assert_eq!(xml.matches("<Othr><Id>NOTPROVIDED</Id></Othr>").count(), 2, "BIC vacío y BIC no válido");
        assert!(xml.contains("<SeqTp>FRST</SeqTp>") && xml.contains("<SeqTp>OOFF</SeqTp>"));
    }

    /// Valida el XML generado contra el XSD oficial de ISO 20022 (`esquemas/pain.008.001.02.xsd`).
    #[test]
    #[ignore = "necesita xmllint (libxml2): cargo test -p factora-core -- --ignored xsd"]
    fn xsd_pain008_valida_contra_el_esquema_oficial() {
        crate::pruebas_xsd::validar("pain.008.001.02", &pain008(&remesa_completa()));
        let una = RemesaSepa { adeudos: remesa_completa().adeudos[..1].to_vec(), ..remesa_completa() };
        crate::pruebas_xsd::validar("pain.008.001.02", &pain008(&una));
    }

    #[test]
    fn xml_pain008() {
        let adeudo = |referencia: &str, importe, dia, deudor: &str| Adeudo {
            referencia: referencia.into(),
            importe,
            fecha_cobro: fecha(dia, 11, 2026),
            secuencia: Secuencia::Recurrente,
            mandato: "000001".into(),
            fecha_firma: fecha(1, 1, 2026),
            deudor: deudor.into(),
            iban: "ES9121000418450200051332".into(),
            bic: if dia == 20 { "CAIXESBBXXX".into() } else { String::new() },
            concepto: format!("Factura {referencia}"),
        };
        let remesa = RemesaSepa {
            identificador: "REM-20261020-1".into(),
            creacion: fecha(20, 10, 2026).and_hms_opt(12, 0, 0).unwrap(),
            acreedor: Acreedor {
                nombre: "ACME Ñandú, S.L.".into(),
                iban: "ES3615638328247883653330".into(),
                bic: String::new(),
                identificador: "ES98ZZZ12345671F".into(),
            },
            adeudos: vec![adeudo("2600007-2", dec!(40.33), 25, "Luis"), adeudo("2600007-1", dec!(40.335), 20, "Ana & Cía")],
        };
        let esperado = r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.008.001.02" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <CstmrDrctDbtInitn>
    <GrpHdr>
      <MsgId>REM-20261020-1</MsgId>
      <CreDtTm>2026-10-20T12:00:00</CreDtTm>
      <NbOfTxs>2</NbOfTxs>
      <CtrlSum>80.67</CtrlSum>
      <InitgPty><Nm>ACME Nandu, S.L.</Nm><Id><OrgId><Othr><Id>ES98ZZZ12345671F</Id></Othr></OrgId></Id></InitgPty>
    </GrpHdr>
    <PmtInf>
      <PmtInfId>REM-20261020-1-1</PmtInfId>
      <PmtMtd>DD</PmtMtd>
      <BtchBookg>true</BtchBookg>
      <NbOfTxs>1</NbOfTxs>
      <CtrlSum>40.34</CtrlSum>
      <PmtTpInf><SvcLvl><Cd>SEPA</Cd></SvcLvl><LclInstrm><Cd>CORE</Cd></LclInstrm><SeqTp>RCUR</SeqTp></PmtTpInf>
      <ReqdColltnDt>2026-11-20</ReqdColltnDt>
      <Cdtr><Nm>ACME Nandu, S.L.</Nm></Cdtr>
      <CdtrAcct><Id><IBAN>ES3615638328247883653330</IBAN></Id></CdtrAcct>
      <CdtrAgt><FinInstnId><Othr><Id>NOTPROVIDED</Id></Othr></FinInstnId></CdtrAgt>
      <ChrgBr>SLEV</ChrgBr>
      <CdtrSchmeId><Id><PrvtId><Othr><Id>ES98ZZZ12345671F</Id><SchmeNm><Prtry>SEPA</Prtry></SchmeNm></Othr></PrvtId></Id></CdtrSchmeId>
      <DrctDbtTxInf>
        <PmtId><EndToEndId>2600007-1</EndToEndId></PmtId>
        <InstdAmt Ccy="EUR">40.34</InstdAmt>
        <DrctDbtTx><MndtRltdInf><MndtId>000001</MndtId><DtOfSgntr>2026-01-01</DtOfSgntr></MndtRltdInf></DrctDbtTx>
        <DbtrAgt><FinInstnId><BIC>CAIXESBBXXX</BIC></FinInstnId></DbtrAgt>
        <Dbtr><Nm>Ana Cia</Nm></Dbtr>
        <DbtrAcct><Id><IBAN>ES9121000418450200051332</IBAN></Id></DbtrAcct>
        <RmtInf><Ustrd>Factura 2600007-1</Ustrd></RmtInf>
      </DrctDbtTxInf>
    </PmtInf>
    <PmtInf>
      <PmtInfId>REM-20261020-1-2</PmtInfId>
      <PmtMtd>DD</PmtMtd>
      <BtchBookg>true</BtchBookg>
      <NbOfTxs>1</NbOfTxs>
      <CtrlSum>40.33</CtrlSum>
      <PmtTpInf><SvcLvl><Cd>SEPA</Cd></SvcLvl><LclInstrm><Cd>CORE</Cd></LclInstrm><SeqTp>RCUR</SeqTp></PmtTpInf>
      <ReqdColltnDt>2026-11-25</ReqdColltnDt>
      <Cdtr><Nm>ACME Nandu, S.L.</Nm></Cdtr>
      <CdtrAcct><Id><IBAN>ES3615638328247883653330</IBAN></Id></CdtrAcct>
      <CdtrAgt><FinInstnId><Othr><Id>NOTPROVIDED</Id></Othr></FinInstnId></CdtrAgt>
      <ChrgBr>SLEV</ChrgBr>
      <CdtrSchmeId><Id><PrvtId><Othr><Id>ES98ZZZ12345671F</Id><SchmeNm><Prtry>SEPA</Prtry></SchmeNm></Othr></PrvtId></Id></CdtrSchmeId>
      <DrctDbtTxInf>
        <PmtId><EndToEndId>2600007-2</EndToEndId></PmtId>
        <InstdAmt Ccy="EUR">40.33</InstdAmt>
        <DrctDbtTx><MndtRltdInf><MndtId>000001</MndtId><DtOfSgntr>2026-01-01</DtOfSgntr></MndtRltdInf></DrctDbtTx>
        <DbtrAgt><FinInstnId><Othr><Id>NOTPROVIDED</Id></Othr></FinInstnId></DbtrAgt>
        <Dbtr><Nm>Luis</Nm></Dbtr>
        <DbtrAcct><Id><IBAN>ES9121000418450200051332</IBAN></Id></DbtrAcct>
        <RmtInf><Ustrd>Factura 2600007-2</Ustrd></RmtInf>
      </DrctDbtTxInf>
    </PmtInf>
  </CstmrDrctDbtInitn>
</Document>
"#;
        assert_eq!(pain008(&remesa), esperado);
    }
}
