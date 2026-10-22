//! Envío de registros a la AEAT: entornos, respuesta del servicio web y estado de cada registro.
//! Puro: no hay red ni certificados aquí (los pone el adaptador del envío).

use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

use crate::verifactu_xml::IdFactura;

/// Segundos de espera entre envíos mientras la AEAT no diga otra cosa (Orden HAC/1177/2024, art. 16).
pub const ESPERA_INICIAL: u32 = 60;

/// A qué servidor de la AEAT se envía. **Producción registra las facturas de verdad**: por eso el
/// valor por omisión es [`EntornoAeat::Pruebas`] y ninguna pantalla ofrece todavía el cambio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EntornoAeat {
    /// Preproducción de la AEAT: sin efectos fiscales (pero exige un certificado real y vigente).
    #[default]
    Pruebas,
    Produccion,
}

impl EntornoAeat {
    /// Dirección del servicio VERI*FACTU (WSDL oficial). Con certificado personal o de
    /// representante; los sellos electrónicos usan `www10` / `prewww10`.
    pub fn url(self) -> &'static str {
        match self {
            Self::Pruebas => "https://prewww1.aeat.es/wlpl/TIKE-CONT/ws/SistemaFacturacion/VerifactuSOAP",
            Self::Produccion => "https://www1.agenciatributaria.gob.es/wlpl/TIKE-CONT/ws/SistemaFacturacion/VerifactuSOAP",
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Pruebas => "pruebas",
            Self::Produccion => "producción",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoEnvio {
    Correcto,
    ParcialmenteCorrecto,
    Incorrecto,
}

/// Qué dice la AEAT de un registro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoRegistroAeat {
    Correcto,
    AceptadoConErrores,
    Incorrecto,
}

impl EstadoRegistroAeat {
    /// La AEAT tiene el registro (aunque con errores): no hay que volver a enviarlo.
    pub fn aceptado(self) -> bool {
        self != Self::Incorrecto
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RespuestaLinea {
    pub id: IdFactura,
    /// `Alta` o `Anulacion`.
    pub operacion: String,
    pub estado: EstadoRegistroAeat,
    pub codigo_error: Option<u32>,
    pub descripcion_error: Option<String>,
    /// La AEAT ya tenía ese registro.
    pub duplicado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RespuestaEnvio {
    /// Código seguro de verificación del envío (solo si no hay rechazo de cabecera).
    pub csv: Option<String>,
    /// Segundos que hay que esperar antes del siguiente envío.
    pub tiempo_espera: u32,
    pub estado: EstadoEnvio,
    pub lineas: Vec<RespuestaLinea>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErrorRespuesta {
    /// La AEAT rechaza todo el envío (errores de formato o de cabecera), con un `SOAPFault`.
    #[error("la AEAT rechaza el envío: {mensaje}")]
    Rechazo { codigo: Option<u32>, mensaje: String },
    #[error("respuesta de la AEAT no válida: {0}")]
    Formato(String),
}

fn hijo<'a, 'b>(nodo: roxmltree::Node<'a, 'b>, nombre: &str) -> Option<roxmltree::Node<'a, 'b>> {
    nodo.children().find(|n| n.is_element() && n.tag_name().name() == nombre)
}

fn texto(nodo: roxmltree::Node<'_, '_>, nombre: &str) -> Option<String> {
    hijo(nodo, nombre).and_then(|n| n.text()).map(|t| t.trim().to_string())
}

/// Interpreta la respuesta SOAP del servicio de remisión.
pub fn interpretar_respuesta(xml: &str) -> Result<RespuestaEnvio, ErrorRespuesta> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| ErrorRespuesta::Formato(e.to_string()))?;
    if let Some(fallo) = doc.descendants().find(|n| n.is_element() && n.tag_name().name() == "Fault") {
        let mensaje = texto(fallo, "faultstring").unwrap_or_else(|| "sin descripción".into());
        // «Codigo[4104].El NIF del titular…»
        let codigo = mensaje
            .strip_prefix("Codigo[")
            .and_then(|r| r.split_once(']'))
            .and_then(|(c, _)| c.parse().ok());
        return Err(ErrorRespuesta::Rechazo { codigo, mensaje: mensaje.split_whitespace().collect::<Vec<_>>().join(" ") });
    }
    let raiz = doc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "RespuestaRegFactuSistemaFacturacion")
        .ok_or_else(|| ErrorRespuesta::Formato("no es una respuesta de remisión".into()))?;
    let estado = match texto(raiz, "EstadoEnvio").as_deref() {
        Some("Correcto") => EstadoEnvio::Correcto,
        Some("ParcialmenteCorrecto") => EstadoEnvio::ParcialmenteCorrecto,
        Some("Incorrecto") => EstadoEnvio::Incorrecto,
        otro => return Err(ErrorRespuesta::Formato(format!("estado de envío desconocido: {otro:?}"))),
    };
    let tiempo_espera = texto(raiz, "TiempoEsperaEnvio")
        .and_then(|t| t.parse().ok())
        .ok_or_else(|| ErrorRespuesta::Formato("falta el tiempo de espera entre envíos".into()))?;
    let mut lineas = Vec::new();
    for l in raiz.children().filter(|n| n.is_element() && n.tag_name().name() == "RespuestaLinea") {
        let id = hijo(l, "IDFactura").ok_or_else(|| ErrorRespuesta::Formato("línea sin IDFactura".into()))?;
        let fecha = texto(id, "FechaExpedicionFactura").unwrap_or_default();
        let id = IdFactura {
            nif: texto(id, "IDEmisorFactura").unwrap_or_default(),
            num_serie: texto(id, "NumSerieFactura").unwrap_or_default(),
            fecha: chrono::NaiveDate::parse_from_str(&fecha, "%d-%m-%Y").map_err(|_| ErrorRespuesta::Formato(format!("fecha no válida: {fecha}")))?,
        };
        let operacion = hijo(l, "Operacion").and_then(|o| texto(o, "TipoOperacion")).unwrap_or_default();
        let estado = match texto(l, "EstadoRegistro").as_deref() {
            Some("Correcto") => EstadoRegistroAeat::Correcto,
            Some("AceptadoConErrores") => EstadoRegistroAeat::AceptadoConErrores,
            Some("Incorrecto") => EstadoRegistroAeat::Incorrecto,
            otro => return Err(ErrorRespuesta::Formato(format!("estado de registro desconocido: {otro:?}"))),
        };
        lineas.push(RespuestaLinea {
            id,
            operacion,
            estado,
            codigo_error: texto(l, "CodigoErrorRegistro").and_then(|c| c.parse().ok()),
            descripcion_error: texto(l, "DescripcionErrorRegistro").filter(|d| !d.is_empty()),
            duplicado: hijo(l, "RegistroDuplicado").is_some(),
        });
    }
    Ok(RespuestaEnvio { csv: texto(raiz, "CSV").filter(|c| !c.is_empty()), tiempo_espera, estado, lineas })
}

/// Máximo de segundos entre reintentos tras un fallo: la Orden pide reintentar al menos cada hora.
pub const ESPERA_MAXIMA_REINTENTO: u32 = 3600;

/// Segundos que se espera para reintentar tras `fallos` envíos fallidos seguidos: 1, 2, 4… minutos
/// hasta una hora (así no se martillea a la AEAT cuando algo no va y se reintenta, como mínimo,
/// cada hora). Sin fallos, no hay espera propia.
pub fn espera_tras_fallos(fallos: u32) -> u32 {
    if fallos == 0 {
        return 0;
    }
    ESPERA_INICIAL.saturating_mul(1u32 << (fallos - 1).min(10)).min(ESPERA_MAXIMA_REINTENTO)
}

/// Qué hacer ahora con el envío automático.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum DecisionEnvio {
    /// El envío automático está apagado.
    Desactivado,
    /// No hay nada pendiente.
    AlDia,
    /// Hay registros pendientes y no se puede enviar solo (sin certificado, contraseña…).
    Bloqueado { motivo: String },
    /// Hay que esperar `segundos` (el tiempo que pide la AEAT o el de reintento tras un fallo).
    Esperar { segundos: u32 },
    Enviar,
}

/// Datos para decidir.
pub struct EntradaDecision<'a> {
    pub activado: bool,
    /// Registros pendientes con datos para enviar.
    pub pendientes: usize,
    /// Por qué no se puede usar el certificado, si no se puede.
    pub bloqueo: Option<String>,
    pub ultimo: Option<&'a EnvioAeat>,
    /// Envíos seguidos que han fallado (conexión o rechazo completo), contando desde el último.
    pub fallos_seguidos: u32,
    pub ahora: DateTime<FixedOffset>,
}

/// Envíos fallidos seguidos, del más reciente hacia atrás (la lista viene con el último primero).
pub fn fallos_seguidos(envios: &[EnvioAeat]) -> u32 {
    envios.iter().take_while(|e| e.error.is_some()).count() as u32
}

/// Decide si toca enviar (control de flujo del art. 16.2 de la Orden: esperar el tiempo que pide la
/// AEAT, salvo que ya haya 1.000 registros acumulados; y reintentos con espera creciente).
pub fn decidir(e: &EntradaDecision<'_>) -> DecisionEnvio {
    if !e.activado {
        return DecisionEnvio::Desactivado;
    }
    if e.pendientes == 0 {
        return DecisionEnvio::AlDia;
    }
    if let Some(motivo) = &e.bloqueo {
        return DecisionEnvio::Bloqueado { motivo: motivo.clone() };
    }
    let flujo = if e.pendientes >= crate::verifactu_xml::MAXIMO_REGISTROS_POR_ENVIO { 0 } else { segundos_de_espera(e.ultimo, e.ahora) };
    let reintento = match (e.fallos_seguidos, e.ultimo) {
        (0, _) | (_, None) => 0,
        (n, Some(u)) => {
            let pasados = (e.ahora - u.fecha_hora).num_seconds().max(0);
            u32::try_from((i64::from(espera_tras_fallos(n)) - pasados).max(0)).unwrap_or(0)
        }
    };
    match flujo.max(reintento) {
        0 => DecisionEnvio::Enviar,
        segundos => DecisionEnvio::Esperar { segundos },
    }
}

/// Segundos entre revisiones de una empresa que no está al día en el envío en segundo plano de
/// todas las empresas (apagado o bloqueado): no hace falta mirarla a menudo.
pub const REVISION_EMPRESA_INACTIVA: u32 = 300;
/// Segundos entre revisiones de una empresa al día (por si se ha emitido algo nuevo).
pub const REVISION_EMPRESA_AL_DIA: u32 = 60;

/// Cuándo volver a mirar una empresa que no está abierta, según lo que se decidió con ella. Así el
/// envío en segundo plano de cientos de empresas no abre todas las bases en cada vuelta: solo toca
/// las que tienen algo que hacer (esperar a la AEAT, reintentar) y vigila al ralentí el resto.
pub fn segundos_hasta_revisar(decision: &DecisionEnvio) -> u32 {
    match decision {
        DecisionEnvio::Enviar => 0,
        DecisionEnvio::Esperar { segundos } => (*segundos).max(1),
        DecisionEnvio::AlDia => REVISION_EMPRESA_AL_DIA,
        DecisionEnvio::Desactivado | DecisionEnvio::Bloqueado { .. } => REVISION_EMPRESA_INACTIVA,
    }
}

/// Un envío hecho a la AEAT (de uno o varios registros).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EnvioAeat {
    pub id: i64,
    pub entorno: EntornoAeat,
    pub fecha_hora: DateTime<FixedOffset>,
    pub registros: u32,
    /// `None` si no llegó respuesta (fallo de conexión).
    pub estado: Option<EstadoEnvio>,
    pub csv: Option<String>,
    /// Segundos de espera que pidió la AEAT para el siguiente envío.
    pub tiempo_espera: u32,
    /// Rechazo completo (SOAPFault) o fallo de conexión.
    pub error: Option<String>,
}

/// Estado de un envío para filtrar «Envíos hechos».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoEnvioFiltro {
    Correcto,
    Parcial,
    Rechazado,
    /// No llegó respuesta (fallo de conexión).
    SinRespuesta,
}

impl EstadoEnvioFiltro {
    pub fn coincide(self, estado: Option<EstadoEnvio>) -> bool {
        matches!(
            (self, estado),
            (Self::Correcto, Some(EstadoEnvio::Correcto))
                | (Self::Parcial, Some(EstadoEnvio::ParcialmenteCorrecto))
                | (Self::Rechazado, Some(EstadoEnvio::Incorrecto))
                | (Self::SinRespuesta, None)
        )
    }
}

/// Filtro y página de «Envíos hechos» (los más recientes primero).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FiltroEnvios {
    #[serde(default)]
    pub entorno: EntornoAeat,
    #[serde(default)]
    pub estado: Option<EstadoEnvioFiltro>,
    /// Máximo de envíos devueltos (por omisión 50; tope 500).
    #[serde(default)]
    pub limite: Option<usize>,
    #[serde(default)]
    pub desplazamiento: usize,
}

impl FiltroEnvios {
    pub fn limite_efectivo(&self) -> usize {
        self.limite.unwrap_or(50).clamp(1, 500)
    }
}

/// Una página de envíos y cuántos cumplen el filtro en total.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct PaginaEnvios {
    pub total: usize,
    pub envios: Vec<EnvioAeat>,
}

/// Lo último que se sabe de un registro en un entorno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SituacionRegistro {
    pub registro_id: i64,
    pub entorno: EntornoAeat,
    pub envio_id: i64,
    pub estado: EstadoRegistroAeat,
    pub codigo_error: Option<u32>,
    pub descripcion_error: Option<String>,
}

/// Cuántos segundos faltan para poder enviar de nuevo (0 = ya se puede).
pub fn segundos_de_espera(ultimo: Option<&EnvioAeat>, ahora: DateTime<FixedOffset>) -> u32 {
    let Some(e) = ultimo else { return 0 };
    let pasados = (ahora - e.fecha_hora).num_seconds().max(0);
    u32::try_from((i64::from(e.tiempo_espera) - pasados).max(0)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuando_volver_a_revisar_una_empresa() {
        assert_eq!(segundos_hasta_revisar(&DecisionEnvio::Enviar), 0);
        assert_eq!(segundos_hasta_revisar(&DecisionEnvio::Esperar { segundos: 90 }), 90);
        assert_eq!(segundos_hasta_revisar(&DecisionEnvio::Esperar { segundos: 0 }), 1);
        assert_eq!(segundos_hasta_revisar(&DecisionEnvio::AlDia), REVISION_EMPRESA_AL_DIA);
        assert_eq!(segundos_hasta_revisar(&DecisionEnvio::Desactivado), REVISION_EMPRESA_INACTIVA);
        assert_eq!(segundos_hasta_revisar(&DecisionEnvio::Bloqueado { motivo: "x".into() }), REVISION_EMPRESA_INACTIVA);
    }

    const NS: &str = "https://www2.agenciatributaria.gob.es/static_files/common/internet/dep/aplicaciones/es/aeat/tike/cont/ws";

    fn respuesta(cuerpo: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><env:Envelope xmlns:env="http://schemas.xmlsoap.org/soap/envelope/"><env:Body>
            <tikR:RespuestaRegFactuSistemaFacturacion xmlns:tikR="{NS}/RespuestaSuministro.xsd" xmlns:tik="{NS}/SuministroInformacion.xsd">{cuerpo}</tikR:RespuestaRegFactuSistemaFacturacion>
            </env:Body></env:Envelope>"#
        )
    }

    fn linea(num: &str, estado: &str, extra: &str) -> String {
        format!(
            "<tikR:RespuestaLinea><tikR:IDFactura><tik:IDEmisorFactura>12345671F</tik:IDEmisorFactura><tik:NumSerieFactura>{num}</tik:NumSerieFactura><tik:FechaExpedicionFactura>20-10-2026</tik:FechaExpedicionFactura></tikR:IDFactura><tikR:Operacion><tik:TipoOperacion>Alta</tik:TipoOperacion></tikR:Operacion><tikR:EstadoRegistro>{estado}</tikR:EstadoRegistro>{extra}</tikR:RespuestaLinea>"
        )
    }

    #[test]
    fn respuesta_correcta_y_parcial() {
        let cuerpo = format!(
            "<tikR:CSV>ABCD1234</tikR:CSV><tikR:TiempoEsperaEnvio>60</tikR:TiempoEsperaEnvio><tikR:EstadoEnvio>ParcialmenteCorrecto</tikR:EstadoEnvio>{}{}{}",
            linea("1", "Correcto", ""),
            linea("2", "AceptadoConErrores", "<tikR:CodigoErrorRegistro>1100</tikR:CodigoErrorRegistro><tikR:DescripcionErrorRegistro>Valor de campo no válido</tikR:DescripcionErrorRegistro>"),
            linea("3", "Incorrecto", "<tikR:CodigoErrorRegistro>3000</tikR:CodigoErrorRegistro><tikR:DescripcionErrorRegistro>Registro duplicado</tikR:DescripcionErrorRegistro><tikR:RegistroDuplicado><tikR:EstadoRegistroDuplicado>Correcto</tikR:EstadoRegistroDuplicado></tikR:RegistroDuplicado>")
        );
        let r = interpretar_respuesta(&respuesta(&cuerpo)).unwrap();
        assert_eq!((r.csv.as_deref(), r.tiempo_espera, r.estado), (Some("ABCD1234"), 60, EstadoEnvio::ParcialmenteCorrecto));
        assert_eq!(r.lineas.len(), 3);
        assert_eq!(r.lineas[0].estado, EstadoRegistroAeat::Correcto);
        assert_eq!(r.lineas[0].id.num_serie, "1");
        assert_eq!((r.lineas[1].codigo_error, r.lineas[1].descripcion_error.as_deref()), (Some(1100), Some("Valor de campo no válido")));
        assert!(r.lineas[1].estado.aceptado() && !r.lineas[2].estado.aceptado() && r.lineas[2].duplicado);
        assert_eq!(r.lineas[0].operacion, "Alta");
    }

    #[test]
    fn rechazo_completo_y_respuestas_raras() {
        let fallo = r#"<env:Envelope xmlns:env="http://schemas.xmlsoap.org/soap/envelope/"><env:Body><env:Fault><faultcode>env:Client</faultcode>
            <faultstring>Codigo[4104].El NIF del titular en la cabecera no está identificado.
               NIF:111. NOMBRE_RAZON:xxx</faultstring></env:Fault></env:Body></env:Envelope>"#;
        assert_eq!(
            interpretar_respuesta(fallo),
            Err(ErrorRespuesta::Rechazo { codigo: Some(4104), mensaje: "Codigo[4104].El NIF del titular en la cabecera no está identificado. NIF:111. NOMBRE_RAZON:xxx".into() })
        );
        assert!(matches!(interpretar_respuesta("<html>Error</html>"), Err(ErrorRespuesta::Formato(_))));
        assert!(matches!(interpretar_respuesta("no es xml"), Err(ErrorRespuesta::Formato(_))));
        let sin_espera = respuesta("<tikR:EstadoEnvio>Correcto</tikR:EstadoEnvio>");
        assert!(matches!(interpretar_respuesta(&sin_espera), Err(ErrorRespuesta::Formato(_))));
    }

    #[test]
    fn entornos_y_espera() {
        assert_eq!(EntornoAeat::default(), EntornoAeat::Pruebas);
        assert!(EntornoAeat::Pruebas.url().starts_with("https://prewww1.aeat.es/"));
        assert!(EntornoAeat::Produccion.url().starts_with("https://www1.agenciatributaria.gob.es/"));
        let hora = |s: &str| DateTime::parse_from_rfc3339(s).unwrap();
        let envio = EnvioAeat {
            id: 1,
            entorno: EntornoAeat::Pruebas,
            fecha_hora: hora("2026-10-22T12:00:00+02:00"),
            registros: 1,
            estado: Some(EstadoEnvio::Correcto),
            csv: None,
            tiempo_espera: 60,
            error: None,
        };
        assert_eq!(segundos_de_espera(None, hora("2026-10-22T12:00:00+02:00")), 0);
        assert_eq!(segundos_de_espera(Some(&envio), hora("2026-10-22T12:00:20+02:00")), 40);
        assert_eq!(segundos_de_espera(Some(&envio), hora("2026-10-22T12:01:00+02:00")), 0);
        assert_eq!(segundos_de_espera(Some(&envio), hora("2026-10-22T11:59:00+02:00")), 60);
    }

    /// Las respuestas de prueba validan contra el esquema de la AEAT (necesita `xmllint`).
    #[test]
    #[ignore = "necesita xmllint (libxml2)"]
    fn las_respuestas_de_prueba_validan_contra_el_esquema() {
        let cuerpo = format!(
            "<tikR:CSV>ABCD1234</tikR:CSV><tikR:Cabecera><tik:ObligadoEmision><tik:NombreRazon>X</tik:NombreRazon><tik:NIF>12345671F</tik:NIF></tik:ObligadoEmision></tikR:Cabecera><tikR:TiempoEsperaEnvio>60</tikR:TiempoEsperaEnvio><tikR:EstadoEnvio>ParcialmenteCorrecto</tikR:EstadoEnvio>{}{}",
            linea("1", "Correcto", ""),
            linea("2", "Incorrecto", "<tikR:CodigoErrorRegistro>3000</tikR:CodigoErrorRegistro><tikR:DescripcionErrorRegistro>Duplicado</tikR:DescripcionErrorRegistro>")
        );
        let xml = respuesta(&cuerpo);
        let sin_sobre = xml.split("<env:Body>").nth(1).unwrap().split("</env:Body>").next().unwrap().trim().to_string();
        crate::pruebas_xsd::validar_aeat("RespuestaSuministro.xsd", &sin_sobre);
        assert!(interpretar_respuesta(&xml).is_ok());
    }

    fn envio_en(hora: &str, error: Option<&str>) -> EnvioAeat {
        EnvioAeat {
            id: 1,
            entorno: EntornoAeat::Pruebas,
            fecha_hora: DateTime::parse_from_rfc3339(hora).unwrap(),
            registros: 1,
            estado: error.is_none().then_some(EstadoEnvio::Correcto),
            csv: None,
            tiempo_espera: 60,
            error: error.map(String::from),
        }
    }

    fn decision(activado: bool, pendientes: usize, bloqueo: Option<&str>, ultimo: Option<&EnvioAeat>, fallos: u32, ahora: &str) -> DecisionEnvio {
        decidir(&EntradaDecision {
            activado,
            pendientes,
            bloqueo: bloqueo.map(String::from),
            ultimo,
            fallos_seguidos: fallos,
            ahora: DateTime::parse_from_rfc3339(ahora).unwrap(),
        })
    }

    #[test]
    fn la_espera_de_reintento_crece_hasta_una_hora() {
        let esperas: Vec<u32> = (0..9).map(espera_tras_fallos).collect();
        assert_eq!(esperas, [0, 60, 120, 240, 480, 960, 1920, 3600, 3600]);
        assert_eq!(espera_tras_fallos(u32::MAX), 3600);
        let envios = [envio_en("2026-10-22T12:02:00+02:00", Some("x")), envio_en("2026-10-22T12:01:00+02:00", Some("y")), envio_en("2026-10-22T12:00:00+02:00", None)];
        assert_eq!(fallos_seguidos(&envios), 2);
        assert_eq!(fallos_seguidos(&envios[2..]), 0);
        assert_eq!(fallos_seguidos(&[]), 0);
    }

    #[test]
    fn decide_cuando_enviar() {
        let u = envio_en("2026-10-22T12:00:00+02:00", None);
        // Apagado, al día y bloqueado tienen prioridad sobre la espera.
        assert_eq!(decision(false, 5, None, None, 0, "2026-10-22T12:00:00+02:00"), DecisionEnvio::Desactivado);
        assert_eq!(decision(true, 0, None, None, 0, "2026-10-22T12:00:00+02:00"), DecisionEnvio::AlDia);
        assert_eq!(decision(true, 5, Some("sin contraseña"), None, 0, "2026-10-22T12:00:00+02:00"), DecisionEnvio::Bloqueado { motivo: "sin contraseña".into() });
        // El primer envío sale enseguida; después hay que esperar lo que pidió la AEAT.
        assert_eq!(decision(true, 1, None, None, 0, "2026-10-22T12:00:00+02:00"), DecisionEnvio::Enviar);
        assert_eq!(decision(true, 1, None, Some(&u), 0, "2026-10-22T12:00:20+02:00"), DecisionEnvio::Esperar { segundos: 40 });
        assert_eq!(decision(true, 1, None, Some(&u), 0, "2026-10-22T12:01:00+02:00"), DecisionEnvio::Enviar);
        // Con 1.000 registros acumulados no se espera.
        assert_eq!(decision(true, 1000, None, Some(&u), 0, "2026-10-22T12:00:05+02:00"), DecisionEnvio::Enviar);
        assert_eq!(decision(true, 999, None, Some(&u), 0, "2026-10-22T12:00:05+02:00"), DecisionEnvio::Esperar { segundos: 55 });
    }

    #[test]
    fn tras_un_fallo_se_reintenta_con_espera_creciente_aunque_haya_muchos_pendientes() {
        let fallo = envio_en("2026-10-22T12:00:00+02:00", Some("sin red"));
        // Primer fallo: 60 s; tercer fallo seguido: 240 s.
        assert_eq!(decision(true, 3, None, Some(&fallo), 1, "2026-10-22T12:00:30+02:00"), DecisionEnvio::Esperar { segundos: 30 });
        assert_eq!(decision(true, 3, None, Some(&fallo), 3, "2026-10-22T12:01:00+02:00"), DecisionEnvio::Esperar { segundos: 180 });
        assert_eq!(decision(true, 3, None, Some(&fallo), 3, "2026-10-22T12:04:00+02:00"), DecisionEnvio::Enviar);
        // El tope de 1.000 no salta la espera de reintento.
        assert_eq!(decision(true, 1000, None, Some(&fallo), 2, "2026-10-22T12:00:10+02:00"), DecisionEnvio::Esperar { segundos: 110 });
        // Nunca se espera más de una hora: reintento como mínimo cada hora.
        assert_eq!(decision(true, 3, None, Some(&fallo), 20, "2026-10-22T13:00:00+02:00"), DecisionEnvio::Enviar);
    }
}
