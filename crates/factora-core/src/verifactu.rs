//! Registros de facturación Veri*factu (RD 1007/2023, Orden HAC/1177/2024), sin envío a la AEAT.
//!
//! Cada factura o tique emitido genera un registro de alta, y cada anulación uno de anulación.
//! Los registros forman una cadena: la huella (SHA-256) de cada uno incluye la del anterior, de
//! modo que cualquier alteración posterior se detecta.
//!
//! La huella (orden y nombres de los campos, formatos, SHA-256 en hexadecimal mayúscula) sigue el
//! documento técnico «Detalle de las especificaciones técnicas para generación de la huella o hash
//! de los registros de facturación» v0.1.2 de la AEAT y se comprueba con sus tres ejemplos (ver
//! las pruebas); la AEAT, además, aceptó como correctos registros con estas huellas en su entorno
//! de pruebas. La URL del QR sigue «Detalle de las especificaciones técnicas del código QR» v0.5.0.
//! Los campos de la huella están aislados en [`cadena_alta`], [`cadena_anulacion`] y [`url_qr`].

use chrono::{DateTime, FixedOffset, NaiveDate, Timelike};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::dinero::redondear;
use crate::documento::{Documento, Estado, TipoDocumento};

/// Tipo de factura según Veri*factu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum TipoFactura {
    /// Factura completa.
    F1,
    /// Factura simplificada (tique).
    F2,
    /// Factura emitida en sustitución de facturas simplificadas.
    F3,
    /// Rectificativa (art. 80.1, 80.2 y 80.6 LIVA y error fundado de derecho).
    R1,
    /// Rectificativa (resto de casos).
    R4,
    /// Rectificativa de facturas simplificadas.
    R5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum TipoRegistro {
    Alta,
    Anulacion,
}

/// Registro de facturación guardado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RegistroFacturacion {
    pub id: i64,
    pub documento_id: i64,
    pub tipo: TipoRegistro,
    pub nif_emisor: String,
    /// Número y serie de la factura tal como figura en ella.
    pub num_serie: String,
    pub fecha_expedicion: NaiveDate,
    /// Solo en altas.
    pub tipo_factura: Option<TipoFactura>,
    pub cuota_total: Decimal,
    pub importe_total: Decimal,
    /// Huella del registro anterior de la cadena (vacía en el primero).
    pub huella_anterior: String,
    pub huella: String,
    pub fecha_hora: DateTime<FixedOffset>,
}

/// Origen de una factura que determina su tipo.
#[derive(Debug, Clone, Copy, Default)]
pub struct Contexto<'a> {
    /// Factura rectificada, si es una rectificativa.
    pub rectificada: Option<&'a Documento>,
    /// La factura sustituye a tiques (facturas simplificadas) ya emitidos.
    pub de_tiques: bool,
}

/// Tipo de factura de un documento fiscal emitido.
pub fn tipo_factura(doc: &Documento, contexto: Contexto<'_>) -> TipoFactura {
    match (doc.datos.tipo, contexto.rectificada) {
        (TipoDocumento::Tique, _) => TipoFactura::F2,
        (_, Some(original)) if original.datos.tipo == TipoDocumento::Tique => TipoFactura::R5,
        (_, Some(_)) => TipoFactura::R1,
        _ if contexto.de_tiques => TipoFactura::F3,
        _ => TipoFactura::F1,
    }
}

/// Importe con punto decimal y dos decimales, como en el XML de la AEAT.
pub fn importe(valor: Decimal) -> String {
    redondear(valor).to_string()
}

fn fecha(f: NaiveDate) -> String {
    f.format("%d-%m-%Y").to_string()
}

/// Texto sobre el que se calcula la huella de un registro de alta.
pub fn cadena_alta(r: &RegistroFacturacion) -> String {
    format!(
        "IDEmisorFactura={}&NumSerieFactura={}&FechaExpedicionFactura={}&TipoFactura={}&CuotaTotal={}&ImporteTotal={}&Huella={}&FechaHoraHusoGenRegistro={}",
        r.nif_emisor,
        r.num_serie,
        fecha(r.fecha_expedicion),
        r.tipo_factura.map(|t| format!("{t:?}")).unwrap_or_default(),
        importe(r.cuota_total),
        importe(r.importe_total),
        r.huella_anterior,
        r.fecha_hora.to_rfc3339(),
    )
}

/// Texto sobre el que se calcula la huella de un registro de anulación.
pub fn cadena_anulacion(r: &RegistroFacturacion) -> String {
    format!(
        "IDEmisorFacturaAnulada={}&NumSerieFacturaAnulada={}&FechaExpedicionFacturaAnulada={}&Huella={}&FechaHoraHusoGenRegistro={}",
        r.nif_emisor,
        r.num_serie,
        fecha(r.fecha_expedicion),
        r.huella_anterior,
        r.fecha_hora.to_rfc3339(),
    )
}

/// SHA-256 en hexadecimal mayúscula.
pub fn sha256(texto: &str) -> String {
    Sha256::digest(texto.as_bytes()).iter().map(|b| format!("{b:02X}")).collect()
}

/// Huella que corresponde a un registro según su tipo.
pub fn huella(r: &RegistroFacturacion) -> String {
    sha256(&match r.tipo {
        TipoRegistro::Alta => cadena_alta(r),
        TipoRegistro::Anulacion => cadena_anulacion(r),
    })
}

/// Prepara el registro de un documento fiscal emitido o anulado, encadenado al anterior.
pub fn registro(
    doc: &Documento,
    contexto: Contexto<'_>,
    nif_emisor: &str,
    anterior: Option<&RegistroFacturacion>,
    fecha_hora: DateTime<FixedOffset>,
) -> RegistroFacturacion {
    let tipo = if doc.estado == Estado::Anulado { TipoRegistro::Anulacion } else { TipoRegistro::Alta };
    // Sin fracciones de segundo: es el formato del mensaje y el de la huella.
    let fecha_hora = fecha_hora.with_nanosecond(0).unwrap_or(fecha_hora);
    let mut r = RegistroFacturacion {
        id: 0,
        documento_id: doc.id,
        tipo,
        nif_emisor: nif_emisor.to_string(),
        num_serie: doc.numero_visible(),
        fecha_expedicion: doc.datos.fecha,
        tipo_factura: (tipo == TipoRegistro::Alta).then(|| tipo_factura(doc, contexto)),
        cuota_total: doc.totales.cuota_iva + doc.totales.cuota_recargo,
        importe_total: doc.totales.total + doc.totales.retencion,
        huella_anterior: anterior.map(|a| a.huella.clone()).unwrap_or_default(),
        huella: String::new(),
        fecha_hora,
    };
    r.huella = huella(&r);
    r
}

/// Nuevo registro que repite, con la misma clave de factura, el de `original` y se encadena al
/// último de la cadena: sirve para subsanar un alta rechazada o aceptada con errores y para repetir
/// una anulación rechazada. El original no se toca (los registros son inalterables).
pub fn registro_repetido(
    original: &RegistroFacturacion,
    anterior: Option<&RegistroFacturacion>,
    fecha_hora: DateTime<FixedOffset>,
) -> RegistroFacturacion {
    let fecha_hora = fecha_hora.with_nanosecond(0).unwrap_or(fecha_hora);
    let mut r = RegistroFacturacion {
        id: 0,
        huella_anterior: anterior.map(|a| a.huella.clone()).unwrap_or_default(),
        huella: String::new(),
        fecha_hora,
        ..original.clone()
    };
    r.huella = huella(&r);
    r
}

/// Comprueba la cadena completa (en orden). Devuelve los ids de los registros incorrectos.
pub fn verificar(registros: &[RegistroFacturacion]) -> Vec<i64> {
    let mut anterior = "";
    let mut erroneos = Vec::new();
    for r in registros {
        if r.huella_anterior != anterior || r.huella != huella(r) {
            erroneos.push(r.id);
        }
        anterior = &r.huella;
    }
    erroneos
}

/// URL del código QR que se imprime en la factura para cotejarla en la sede de la AEAT.
pub fn url_qr(r: &RegistroFacturacion, produccion: bool) -> String {
    let servidor = if produccion { "www2.agenciatributaria.gob.es" } else { "prewww2.aeat.es" };
    format!(
        "https://{servidor}/wlpl/TIKE-CONT/ValidarQR?nif={}&numserie={}&fecha={}&importe={}",
        codificar(&r.nif_emisor),
        codificar(&r.num_serie),
        fecha(r.fecha_expedicion),
        importe(r.importe_total),
    )
}

/// Codificación de URL de los valores (RFC 3986, caracteres no reservados sin tocar).
fn codificar(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => char::from(b).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Lo que la AEAT dice de un registro, para filtrar la lista (el entorno va aparte).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoAeatFiltro {
    /// Sin situación en el entorno: todavía no se ha enviado.
    Pendiente,
    Aceptado,
    ConErrores,
    Rechazado,
}

impl EstadoAeatFiltro {
    /// Estado del filtro que corresponde a la situación de un registro (`None` = pendiente).
    pub fn de_situacion(estado: Option<crate::envio_aeat::EstadoRegistroAeat>) -> Self {
        use crate::envio_aeat::EstadoRegistroAeat as E;
        match estado {
            None => Self::Pendiente,
            Some(E::Correcto) => Self::Aceptado,
            Some(E::AceptadoConErrores) => Self::ConErrores,
            Some(E::Incorrecto) => Self::Rechazado,
        }
    }
}

/// Filtro de la lista de registros: se resuelve en la base de datos, página a página.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FiltroRegistros {
    #[serde(default)]
    pub desde: Option<NaiveDate>,
    #[serde(default)]
    pub hasta: Option<NaiveDate>,
    /// Texto que debe aparecer en el número de factura o en el importe.
    #[serde(default)]
    pub texto: Option<String>,
    /// Estado ante la AEAT en `entorno`.
    #[serde(default)]
    pub estado: Option<EstadoAeatFiltro>,
    /// Entorno de las situaciones (por omisión, pruebas).
    #[serde(default)]
    pub entorno: crate::envio_aeat::EntornoAeat,
    /// Máximo de registros devueltos (por omisión 200).
    #[serde(default)]
    pub limite: Option<usize>,
    #[serde(default)]
    pub desplazamiento: usize,
}

/// Registros por página si el filtro no dice otra cosa.
pub const REGISTROS_POR_PAGINA: usize = 200;
/// Tope de registros por página.
pub const MAXIMO_REGISTROS_POR_PAGINA: usize = 1000;

impl FiltroRegistros {
    pub fn limite_efectivo(&self) -> usize {
        self.limite.unwrap_or(REGISTROS_POR_PAGINA).clamp(1, MAXIMO_REGISTROS_POR_PAGINA)
    }

    /// Texto de búsqueda sin espacios sobrantes (`None` si queda vacío).
    pub fn texto_limpio(&self) -> Option<String> {
        self.texto.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(str::to_string)
    }

    /// Texto a buscar dentro del importe: el decimal se guarda con punto («121.00»), pero se
    /// puede escribir con coma.
    pub fn texto_importe(&self) -> Option<String> {
        self.texto_limpio().map(|t| t.replace(',', "."))
    }

    /// ¿Cumple el registro el filtro? Es la definición que la base de datos replica en SQL.
    pub fn coincide(&self, r: &RegistroFacturacion, situacion: Option<crate::envio_aeat::EstadoRegistroAeat>) -> bool {
        if self.desde.is_some_and(|d| r.fecha_expedicion < d) || self.hasta.is_some_and(|h| r.fecha_expedicion > h) {
            return false;
        }
        if self.estado.is_some_and(|e| e != EstadoAeatFiltro::de_situacion(situacion)) {
            return false;
        }
        match self.texto_limpio() {
            None => true,
            Some(t) => {
                let en_serie = r.num_serie.to_lowercase().contains(&t.to_lowercase());
                en_serie || r.importe_total.to_string().contains(&t.replace(',', "."))
            }
        }
    }
}

/// Una página de registros (los más recientes primero) y cuántos cumplen el filtro en total.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct PaginaRegistros {
    pub total: usize,
    pub registros: Vec<RegistroFacturacion>,
    /// Lo que dijo la AEAT (en el entorno del filtro) de los registros de la página; sin fila =
    /// pendiente de enviar.
    pub situaciones: Vec<crate::envio_aeat::SituacionRegistro>,
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::{Condiciones, RecargoVigente, calcular};
    use crate::documento::{DatosDocumento, Linea};

    fn factura(id: i64, numero: u32, serie: &str) -> Documento {
        let mut datos = DatosDocumento::nuevo(TipoDocumento::Factura, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        datos.serie = serie.into();
        datos.lineas = vec![Linea { descripcion: "x".into(), cantidad: dec!(2), precio: dec!(50), iva: dec!(21), ..Default::default() }];
        let totales = calcular(&datos.lineas_calculo(), &Condiciones::default(), &RecargoVigente);
        Documento {
            id,
            ejercicio: 2026,
            numero: Some(numero),
            estado: Estado::Emitido,
            pendiente: totales.total,
            totales,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    fn momento(segundo: u32) -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339(&format!("2026-10-20T10:00:{segundo:02}+02:00")).unwrap()
    }

    /// Los tres ejemplos del documento técnico de la AEAT (apartado 6): primer alta, segundo alta
    /// y anulación, con las huellas que el documento dice que deben salir.
    #[test]
    fn huellas_de_los_ejemplos_oficiales_de_la_aeat() {
        let momento = |s: &str| DateTime::parse_from_rfc3339(s).unwrap();
        let fecha = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let alta = |num: &str, anterior: &str, hora: &str| {
            let mut r = RegistroFacturacion {
                id: 0,
                documento_id: 0,
                tipo: TipoRegistro::Alta,
                nif_emisor: "89890001K".into(),
                num_serie: num.into(),
                fecha_expedicion: fecha,
                tipo_factura: Some(TipoFactura::F1),
                cuota_total: dec!(12.35),
                importe_total: dec!(123.45),
                huella_anterior: anterior.into(),
                huella: String::new(),
                fecha_hora: momento(hora),
            };
            r.huella = huella(&r);
            r
        };
        let primero = alta("12345678/G33", "", "2024-01-01T19:20:30+01:00");
        assert_eq!(primero.huella, "3C464DAF61ACB827C65FDA19F352A4E3BDC2C640E9E9FC4CC058073F38F12F60");
        let segundo = alta("12345679/G34", &primero.huella, "2024-01-01T19:20:35+01:00");
        assert_eq!(segundo.huella, "F7B94CFD8924EDFF273501B01EE5153E4CE8F259766F88CF6ACB8935802A2B97");
        let mut anulacion = RegistroFacturacion {
            tipo: TipoRegistro::Anulacion,
            tipo_factura: None,
            huella_anterior: segundo.huella.clone(),
            fecha_hora: momento("2024-01-01T19:20:40+01:00"),
            ..segundo
        };
        anulacion.huella = huella(&anulacion);
        assert_eq!(anulacion.huella, "177547C0D57AC74748561D054A9CEC14B4C4EA23D1BEFD6F2E69E3A388F90C68");
    }

    #[test]
    fn huella_del_primer_registro_y_encadenado() {
        let r1 = registro(&factura(1, 1, ""), Contexto::default(), "12345671F", None, momento(0));
        assert_eq!(
            cadena_alta(&r1),
            "IDEmisorFactura=12345671F&NumSerieFactura=2600001&FechaExpedicionFactura=20-10-2026&TipoFactura=F1\
             &CuotaTotal=21.00&ImporteTotal=121.00&Huella=&FechaHoraHusoGenRegistro=2026-10-20T10:00:00+02:00"
        );
        assert_eq!(r1.huella.len(), 64);
        assert_eq!(r1.huella, r1.huella.to_uppercase());
        let r2 = registro(&factura(2, 2, ""), Contexto::default(), "12345671F", Some(&r1), momento(1));
        assert_eq!(r2.huella_anterior, r1.huella);
        assert_ne!(r2.huella, r1.huella);
        assert!(verificar(&[r1.clone(), r2.clone()]).is_empty());
    }

    #[test]
    fn un_registro_repetido_se_encadena_al_ultimo_y_conserva_la_clave() {
        let r1 = registro(&factura(1, 1, ""), Contexto::default(), "12345671F", None, momento(0));
        let r2 = registro(&factura(2, 2, ""), Contexto::default(), "12345671F", Some(&r1), momento(1));
        let repetido = registro_repetido(&r1, Some(&r2), momento(9));
        assert_eq!((repetido.documento_id, repetido.num_serie.as_str(), repetido.tipo), (r1.documento_id, "2600001", TipoRegistro::Alta));
        assert_eq!(repetido.huella_anterior, r2.huella);
        assert_ne!(repetido.huella, r1.huella);
        assert_eq!(repetido.huella, huella(&repetido));
        let mut con_id = [r1, r2, repetido];
        for (i, r) in con_id.iter_mut().enumerate() {
            r.id = i as i64 + 1;
        }
        assert!(verificar(&con_id).is_empty(), "la cadena sigue íntegra");
    }

    #[test]
    fn detecta_alteraciones_en_la_cadena() {
        let r1 = registro(&factura(1, 1, ""), Contexto::default(), "12345671F", None, momento(0));
        let mut r2 = registro(&factura(2, 2, ""), Contexto::default(), "12345671F", Some(&r1), momento(1));
        r2.id = 2;
        r2.importe_total = dec!(1);
        assert_eq!(verificar(&[r1, r2]), [2]);
    }

    #[test]
    fn anulacion_y_tipos() {
        let mut f = factura(1, 1, "B");
        f.estado = Estado::Anulado;
        let r = registro(&f, Contexto::default(), "12345671F", None, momento(0));
        assert_eq!(r.tipo, TipoRegistro::Anulacion);
        assert_eq!(r.tipo_factura, None);
        assert!(cadena_anulacion(&r).starts_with("IDEmisorFacturaAnulada=12345671F&NumSerieFacturaAnulada=B/2600001"));

        let mut tique = factura(2, 1, "");
        tique.datos.tipo = TipoDocumento::Tique;
        let rectifica = |original| Contexto { rectificada: Some(original), de_tiques: false };
        assert_eq!(tipo_factura(&tique, Contexto::default()), TipoFactura::F2);
        assert_eq!(tipo_factura(&factura(3, 1, "R"), rectifica(&tique)), TipoFactura::R5);
        assert_eq!(tipo_factura(&factura(3, 1, "R"), rectifica(&factura(1, 1, ""))), TipoFactura::R1);
        assert_eq!(tipo_factura(&factura(4, 2, ""), Contexto { rectificada: None, de_tiques: true }), TipoFactura::F3);
    }

    #[test]
    fn url_del_qr_codificada() {
        let r = registro(&factura(1, 7, "B"), Contexto::default(), "12345671F", None, momento(0));
        assert_eq!(
            url_qr(&r, true),
            "https://www2.agenciatributaria.gob.es/wlpl/TIKE-CONT/ValidarQR?nif=12345671F&numserie=B%2F2600007&fecha=20-10-2026&importe=121.00"
        );
        assert!(url_qr(&r, false).starts_with("https://prewww2.aeat.es/"));
    }

    #[test]
    fn el_filtro_de_registros_busca_en_serie_importe_fechas_y_estado() {
        use crate::envio_aeat::EstadoRegistroAeat as E;
        let r = RegistroFacturacion {
            id: 1,
            documento_id: 1,
            tipo: TipoRegistro::Alta,
            nif_emisor: "12345671F".into(),
            num_serie: "A-2026/17".into(),
            fecha_expedicion: NaiveDate::from_ymd_opt(2026, 5, 3).unwrap(),
            tipo_factura: Some(TipoFactura::F1),
            cuota_total: dec!(21.00),
            importe_total: dec!(121.00),
            huella_anterior: String::new(),
            huella: String::new(),
            fecha_hora: DateTime::parse_from_rfc3339("2026-05-03T12:00:00+02:00").unwrap(),
        };
        let con = |f: FiltroRegistros| f.coincide(&r, None);
        assert!(con(FiltroRegistros::default()));
        assert!(con(FiltroRegistros { texto: Some("a-2026".into()), ..Default::default() }), "sin distinguir mayúsculas");
        assert!(con(FiltroRegistros { texto: Some("121,00".into()), ..Default::default() }), "importe con coma");
        assert!(!con(FiltroRegistros { texto: Some("999".into()), ..Default::default() }));
        assert!(con(FiltroRegistros { texto: Some("   ".into()), ..Default::default() }), "texto vacío = sin filtro");
        assert!(!con(FiltroRegistros { desde: NaiveDate::from_ymd_opt(2026, 6, 1), ..Default::default() }));
        assert!(con(FiltroRegistros { hasta: NaiveDate::from_ymd_opt(2026, 5, 3), ..Default::default() }));
        let estado = |e, s| FiltroRegistros { estado: Some(e), ..Default::default() }.coincide(&r, s);
        assert!(estado(EstadoAeatFiltro::Pendiente, None) && !estado(EstadoAeatFiltro::Aceptado, None));
        assert!(estado(EstadoAeatFiltro::Rechazado, Some(E::Incorrecto)));
        assert!(estado(EstadoAeatFiltro::ConErrores, Some(E::AceptadoConErrores)));
        assert_eq!(FiltroRegistros { limite: Some(0), ..Default::default() }.limite_efectivo(), 1);
        assert_eq!(FiltroRegistros { limite: Some(99999), ..Default::default() }.limite_efectivo(), MAXIMO_REGISTROS_POR_PAGINA);
    }
}
