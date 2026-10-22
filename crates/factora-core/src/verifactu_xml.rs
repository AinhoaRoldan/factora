//! Mensaje de remisión de registros de facturación a la AEAT (servicio web VERI*FACTU, esquema
//! `SuministroLR` 1.0 de «Sistemas Informáticos de Facturación», documento técnico v1.0.3).
//!
//! Este módulo solo construye el XML (puro, sin red ni certificados). Los datos del registro que
//! no entran en la huella (desglose de IVA, destinatarios, descripción…) se guardan en
//! [`DatosEnvio`] al emitir la factura: lo que se remite es lo que se registró entonces, aunque
//! después cambie el cliente o la empresa. Las pruebas validan el resultado contra los esquemas
//! oficiales (`esquemas/aeat`).

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::documento::Documento;
use crate::verifactu::{RegistroFacturacion, TipoFactura, TipoRegistro, importe};

pub const NS_LR: &str =
    "https://www2.agenciatributaria.gob.es/static_files/common/internet/dep/aplicaciones/es/aeat/tike/cont/ws/SuministroLR.xsd";
pub const NS_SF: &str = "https://www2.agenciatributaria.gob.es/static_files/common/internet/dep/aplicaciones/es/aeat/tike/cont/ws/SuministroInformacion.xsd";

/// Máximo de registros por envío (documento técnico, apartado 2.2).
pub const MAXIMO_REGISTROS_POR_ENVIO: usize = 1000;

/// Identificación de una factura: emisor, número con serie y fecha de expedición.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct IdFactura {
    pub nif: String,
    pub num_serie: String,
    pub fecha: NaiveDate,
}

impl IdFactura {
    /// Factura a la que se refiere un registro (en las anulaciones, la anulada).
    pub fn de_registro(r: &RegistroFacturacion) -> Self {
        Self { nif: r.nif_emisor.clone(), num_serie: r.num_serie.clone(), fecha: r.fecha_expedicion }
    }

    pub fn de_documento(doc: &Documento, nif_emisor: &str) -> Self {
        Self { nif: nif_emisor.to_string(), num_serie: doc.numero_visible(), fecha: doc.datos.fecha }
    }
}

/// Cómo se identifica a una persona (destinatario).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum IdPersona {
    /// NIF español.
    Nif(String),
    /// Identificador extranjero: país (ISO 3166-1 alfa-2), tipo (`02` NIF-IVA, `03` pasaporte,
    /// `04` documento oficial del país de residencia…) y número.
    Otro { pais: String, tipo: String, id: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Persona {
    pub nombre: String,
    pub id: IdPersona,
}

/// Calificación fiscal de una línea del desglose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Calificacion {
    /// Sujeta y no exenta, sin inversión del sujeto pasivo (`S1`).
    Sujeta,
    /// Exenta, con su causa (`E1`…`E8`).
    Exenta(String),
    /// No sujeta, con su causa (`N1`, `N2`).
    NoSujeta(String),
}

/// Una línea del desglose por tipo impositivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LineaDesglose {
    pub calificacion: Calificacion,
    pub tipo: Option<Decimal>,
    pub base: Decimal,
    pub cuota: Option<Decimal>,
    pub tipo_recargo: Option<Decimal>,
    pub cuota_recargo: Option<Decimal>,
}

/// Rectificación: por diferencias (`I`, las rectificativas de Factora son importes en negativo)
/// o por sustitución (`S`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Rectificativa {
    pub por_sustitucion: bool,
    pub rectificadas: Vec<IdFactura>,
}

/// Alta que corrige otra ya enviada (`Subsanacion = S`): mismos datos de la factura, con la
/// corrección que haga falta, y la misma clave de registro (apartado 9.1 del documento técnico).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum SubsanacionAlta {
    /// El registro ya está en la AEAT (aceptado, aunque con errores): se sustituyen sus datos.
    Existente,
    /// El alta inicial fue rechazada y no existe en la AEAT (`RechazoPrevio = X`).
    PorRechazo,
}

/// Cómo se presenta un registro de anulación respecto a lo que la AEAT tiene (apartado 9.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct MarcasAnulacion {
    /// La factura que se anula no está registrada en la AEAT (su alta se rechazó o nunca se envió).
    pub sin_registro_previo: bool,
    /// Se repite una anulación que la AEAT rechazó (la factura sí está registrada).
    pub rechazo_previo: bool,
}

/// Lo que lleva un registro de alta además de lo que ya tiene [`RegistroFacturacion`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosAlta {
    pub nombre_emisor: String,
    pub descripcion: String,
    pub fecha_operacion: Option<NaiveDate>,
    pub rectificativa: Option<Rectificativa>,
    /// Facturas simplificadas (tiques) que sustituye una factura F3.
    pub sustituidas: Vec<IdFactura>,
    pub destinatarios: Vec<Persona>,
    pub desglose: Vec<LineaDesglose>,
    /// Es un alta de subsanación (los registros anteriores a esto no lo tienen).
    #[serde(default)]
    pub subsanacion: Option<SubsanacionAlta>,
}

/// Datos de un registro para su envío, guardados junto al registro cuando se genera.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosEnvio {
    /// Factura del registro anterior de la cadena (`None` en el primero).
    pub anterior: Option<IdFactura>,
    /// Solo en los registros de alta.
    pub alta: Option<DatosAlta>,
    /// Solo en los registros de anulación: cómo se presenta respecto a lo que tiene la AEAT.
    #[serde(default)]
    pub anulacion: MarcasAnulacion,
}

/// Facturas relacionadas con la que se registra (rectificada, sustituidas).
#[derive(Debug, Clone, Copy, Default)]
pub struct Relacionadas<'a> {
    pub rectificada: Option<&'a Documento>,
    pub sustituidas: &'a [Documento],
}

impl DatosEnvio {
    /// Datos de envío de un registro nuevo, a partir del documento y del registro anterior.
    pub fn de_documento(
        doc: &Documento,
        r: &RegistroFacturacion,
        anterior: Option<&RegistroFacturacion>,
        nombre_emisor: &str,
        relacionadas: Relacionadas<'_>,
    ) -> Self {
        let anterior = anterior.map(IdFactura::de_registro);
        if r.tipo == TipoRegistro::Anulacion {
            return Self { anterior, alta: None, anulacion: MarcasAnulacion::default() };
        }
        let nif = &r.nif_emisor;
        let tipo = r.tipo_factura;
        let simplificada = matches!(tipo, Some(TipoFactura::F2 | TipoFactura::R5));
        let t = &doc.datos.tercero;
        let destinatarios = if simplificada || t.nif.trim().is_empty() {
            Vec::new()
        } else {
            vec![Persona { nombre: t.nombre.clone(), id: id_persona(&t.nif, &t.pais) }]
        };
        Self {
            anterior,
            alta: Some(DatosAlta {
                nombre_emisor: nombre_emisor.to_string(),
                descripcion: descripcion(doc),
                fecha_operacion: doc.datos.fecha_operacion.filter(|f| *f != doc.datos.fecha),
                rectificativa: relacionadas.rectificada.map(|original| Rectificativa {
                    por_sustitucion: false,
                    rectificadas: vec![IdFactura::de_documento(original, nif)],
                }),
                sustituidas: relacionadas.sustituidas.iter().map(|d| IdFactura::de_documento(d, nif)).collect(),
                destinatarios,
                desglose: desglose(doc),
                subsanacion: None,
            }),
            anulacion: MarcasAnulacion::default(),
        }
    }
}

/// Descripción de la operación: los textos de las líneas (máx. 500 caracteres).
fn descripcion(doc: &Documento) -> String {
    let textos: Vec<&str> =
        doc.datos.lineas.iter().filter(|l| !l.comentario).map(|l| l.descripcion.trim()).filter(|t| !t.is_empty()).collect();
    let texto = if textos.is_empty() { "Operación".to_string() } else { textos.join("; ") };
    recortar(&texto, 500)
}

/// Desglose por tipo de IVA (hasta 12 líneas, como el esquema).
pub fn desglose(doc: &Documento) -> Vec<LineaDesglose> {
    let exento = doc.datos.condiciones.exento;
    doc.totales
        .grupos
        .iter()
        .take(12)
        .map(|g| {
            if exento {
                LineaDesglose { calificacion: Calificacion::Exenta("E1".into()), tipo: None, base: g.base, cuota: None, tipo_recargo: None, cuota_recargo: None }
            } else {
                let recargo = g.recargo > Decimal::ZERO || g.cuota_recargo != Decimal::ZERO;
                LineaDesglose {
                    calificacion: Calificacion::Sujeta,
                    tipo: Some(g.iva),
                    base: g.base,
                    cuota: Some(g.cuota_iva),
                    tipo_recargo: recargo.then_some(g.recargo),
                    cuota_recargo: recargo.then_some(g.cuota_recargo),
                }
            }
        })
        .collect()
}

const UE: &[&str] = &[
    "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "EL", "GR", "FI", "FR", "HR", "HU", "IE", "IT", "LT", "LU", "LV", "MT", "NL", "PL",
    "PT", "RO", "SE", "SI", "SK",
];

/// Identificación del destinatario según su país: NIF español, NIF-IVA de la UE u otro documento.
pub fn id_persona(nif: &str, pais: &str) -> IdPersona {
    let pais = pais.trim().to_uppercase();
    if pais.is_empty() || pais == "ES" || pais == "ESPAÑA" || pais == "ESPANA" {
        return IdPersona::Nif(nif.trim().to_uppercase());
    }
    let codigo: String = pais.chars().take(2).collect();
    let tipo = if UE.contains(&codigo.as_str()) { "02" } else { "04" };
    IdPersona::Otro { pais: codigo, tipo: tipo.into(), id: nif.trim().to_uppercase() }
}

/// Sistema informático que genera los registros (apartado `SistemaInformatico` del esquema).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SistemaInformatico {
    /// Fabricante del programa.
    pub fabricante_nombre: String,
    pub fabricante_nif: String,
    pub nombre: String,
    /// Código de dos caracteres que el fabricante asigna a su programa.
    pub id: String,
    pub version: String,
    /// Identifica esta instalación (una por empresa).
    pub numero_instalacion: String,
    /// El programa solo puede funcionar en modo VERI*FACTU.
    pub solo_verifactu: bool,
    /// El programa admite varios obligados tributarios.
    pub multi_ot: bool,
    /// Esta instalación tiene varios obligados tributarios.
    pub multiples_ot: bool,
}

/// Cabecera de un envío: el obligado a expedir las facturas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Cabecera {
    pub nombre: String,
    pub nif: String,
    /// Una incidencia técnica ha impedido o retrasado la remisión de estos registros (art. 16.4 de
    /// la Orden): se marca en el mensaje con `RemisionVoluntaria/Incidencia = S`.
    pub incidencia: bool,
    /// Quien presenta los registros en nombre del obligado (gestoría o asesor), si no es él mismo.
    /// Va en `Cabecera/Representante`.
    pub representante: Option<Persona>,
}

/// Recorta a `max` caracteres (el esquema limita la longitud en caracteres).
fn recortar(texto: &str, max: usize) -> String {
    texto.trim().chars().take(max).collect()
}

fn escapar(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    for c in texto.chars() {
        match c {
            '&' => salida.push_str("&amp;"),
            '<' => salida.push_str("&lt;"),
            '>' => salida.push_str("&gt;"),
            '"' => salida.push_str("&quot;"),
            '\'' => salida.push_str("&apos;"),
            // Los caracteres de control no son válidos en XML 1.0.
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => salida.push(c),
        }
    }
    salida
}

/// Escritor de elementos del espacio `sum1` (SuministroInformacion).
#[derive(Default)]
struct Xml(String);

impl Xml {
    fn abrir(&mut self, nombre: &str) {
        self.0.push_str(&format!("<sum1:{nombre}>"));
    }
    fn cerrar(&mut self, nombre: &str) {
        self.0.push_str(&format!("</sum1:{nombre}>"));
    }
    fn texto(&mut self, nombre: &str, valor: &str) {
        self.0.push_str(&format!("<sum1:{nombre}>{}</sum1:{nombre}>", escapar(valor)));
    }
    fn opcional(&mut self, nombre: &str, valor: Option<String>) {
        if let Some(v) = valor {
            self.texto(nombre, &v);
        }
    }
    fn persona(&mut self, nombre: &str, p: &Persona) {
        self.abrir(nombre);
        self.texto("NombreRazon", &recortar(&p.nombre, 120));
        match &p.id {
            IdPersona::Nif(nif) => self.texto("NIF", nif),
            IdPersona::Otro { pais, tipo, id } => {
                self.abrir("IDOtro");
                self.texto("CodigoPais", pais);
                self.texto("IDType", tipo);
                self.texto("ID", &recortar(id, 20));
                self.cerrar("IDOtro");
            }
        }
        self.cerrar(nombre);
    }
    fn id_factura_ar(&mut self, nombre: &str, f: &IdFactura) {
        self.abrir(nombre);
        self.texto("IDEmisorFactura", &f.nif);
        self.texto("NumSerieFactura", &recortar(&f.num_serie, 60));
        self.texto("FechaExpedicionFactura", &fecha(f.fecha));
        self.cerrar(nombre);
    }
}

fn fecha(f: NaiveDate) -> String {
    f.format("%d-%m-%Y").to_string()
}

/// Tipo impositivo o de recargo: hasta dos decimales y sin ceros sobrantes (`21`, `10.5`).
fn tipo(valor: Decimal) -> String {
    valor.round_dp(2).normalize().to_string()
}

fn si_no(valor: bool) -> &'static str {
    if valor { "S" } else { "N" }
}

fn sistema(x: &mut Xml, s: &SistemaInformatico) {
    x.abrir("SistemaInformatico");
    x.texto("NombreRazon", &recortar(&s.fabricante_nombre, 120));
    x.texto("NIF", &s.fabricante_nif);
    x.texto("NombreSistemaInformatico", &recortar(&s.nombre, 30));
    x.texto("IdSistemaInformatico", &recortar(&s.id, 2));
    x.texto("Version", &recortar(&s.version, 50));
    x.texto("NumeroInstalacion", &recortar(&s.numero_instalacion, 100));
    x.texto("TipoUsoPosibleSoloVerifactu", si_no(s.solo_verifactu));
    x.texto("TipoUsoPosibleMultiOT", si_no(s.multi_ot));
    x.texto("IndicadorMultiplesOT", si_no(s.multiples_ot));
    x.cerrar("SistemaInformatico");
}

fn encadenamiento(x: &mut Xml, r: &RegistroFacturacion, d: &DatosEnvio) {
    x.abrir("Encadenamiento");
    match &d.anterior {
        None => x.texto("PrimerRegistro", "S"),
        Some(a) => {
            x.abrir("RegistroAnterior");
            x.texto("IDEmisorFactura", &a.nif);
            x.texto("NumSerieFactura", &recortar(&a.num_serie, 60));
            x.texto("FechaExpedicionFactura", &fecha(a.fecha));
            x.texto("Huella", &r.huella_anterior);
            x.cerrar("RegistroAnterior");
        }
    }
    x.cerrar("Encadenamiento");
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErrorXml {
    #[error("el registro de alta de {0} no tiene los datos de envío")]
    SinDatos(String),
    #[error("un envío admite entre 1 y {MAXIMO_REGISTROS_POR_ENVIO} registros")]
    NumeroDeRegistros,
}

/// Elemento `RegistroAlta` o `RegistroAnulacion` (con el prefijo `sum1`).
pub fn registro_xml(r: &RegistroFacturacion, d: &DatosEnvio, s: &SistemaInformatico) -> Result<String, ErrorXml> {
    let mut x = Xml::default();
    let momento = r.fecha_hora.format("%Y-%m-%dT%H:%M:%S%:z").to_string();
    match r.tipo {
        TipoRegistro::Alta => {
            let a = d.alta.as_ref().ok_or_else(|| ErrorXml::SinDatos(r.num_serie.clone()))?;
            let tipo_factura = r.tipo_factura.ok_or_else(|| ErrorXml::SinDatos(r.num_serie.clone()))?;
            x.abrir("RegistroAlta");
            x.texto("IDVersion", "1.0");
            x.abrir("IDFactura");
            x.texto("IDEmisorFactura", &r.nif_emisor);
            x.texto("NumSerieFactura", &recortar(&r.num_serie, 60));
            x.texto("FechaExpedicionFactura", &fecha(r.fecha_expedicion));
            x.cerrar("IDFactura");
            x.texto("NombreRazonEmisor", &recortar(&a.nombre_emisor, 120));
            if let Some(sub) = a.subsanacion {
                x.texto("Subsanacion", "S");
                if sub == SubsanacionAlta::PorRechazo {
                    x.texto("RechazoPrevio", "X");
                }
            }
            x.texto("TipoFactura", &format!("{tipo_factura:?}"));
            if let Some(rect) = &a.rectificativa {
                x.texto("TipoRectificativa", if rect.por_sustitucion { "S" } else { "I" });
                x.abrir("FacturasRectificadas");
                for f in &rect.rectificadas {
                    x.id_factura_ar("IDFacturaRectificada", f);
                }
                x.cerrar("FacturasRectificadas");
            }
            if !a.sustituidas.is_empty() {
                x.abrir("FacturasSustituidas");
                for f in &a.sustituidas {
                    x.id_factura_ar("IDFacturaSustituida", f);
                }
                x.cerrar("FacturasSustituidas");
            }
            x.opcional("FechaOperacion", a.fecha_operacion.map(fecha));
            x.texto("DescripcionOperacion", &recortar(&a.descripcion, 500));
            // Factura completa sin identificar al destinatario (art. 6.1.d del Reglamento).
            if a.destinatarios.is_empty() && matches!(tipo_factura, TipoFactura::F1 | TipoFactura::F3 | TipoFactura::R1 | TipoFactura::R4) {
                x.texto("FacturaSinIdentifDestinatarioArt61d", "S");
            }
            if !a.destinatarios.is_empty() {
                x.abrir("Destinatarios");
                for p in a.destinatarios.iter().take(1000) {
                    x.persona("IDDestinatario", p);
                }
                x.cerrar("Destinatarios");
            }
            x.abrir("Desglose");
            for l in &a.desglose {
                x.abrir("DetalleDesglose");
                match &l.calificacion {
                    Calificacion::Sujeta => {
                        x.texto("ClaveRegimen", "01");
                        x.texto("CalificacionOperacion", "S1");
                    }
                    Calificacion::Exenta(causa) => {
                        x.texto("ClaveRegimen", "01");
                        x.texto("OperacionExenta", causa);
                    }
                    Calificacion::NoSujeta(causa) => {
                        x.texto("ClaveRegimen", "01");
                        x.texto("CalificacionOperacion", causa);
                    }
                }
                x.opcional("TipoImpositivo", l.tipo.map(tipo));
                x.texto("BaseImponibleOimporteNoSujeto", &importe(l.base));
                x.opcional("CuotaRepercutida", l.cuota.map(importe));
                x.opcional("TipoRecargoEquivalencia", l.tipo_recargo.map(tipo));
                x.opcional("CuotaRecargoEquivalencia", l.cuota_recargo.map(importe));
                x.cerrar("DetalleDesglose");
            }
            x.cerrar("Desglose");
            x.texto("CuotaTotal", &importe(r.cuota_total));
            x.texto("ImporteTotal", &importe(r.importe_total));
        }
        TipoRegistro::Anulacion => {
            x.abrir("RegistroAnulacion");
            x.texto("IDVersion", "1.0");
            x.abrir("IDFactura");
            x.texto("IDEmisorFacturaAnulada", &r.nif_emisor);
            x.texto("NumSerieFacturaAnulada", &recortar(&r.num_serie, 60));
            x.texto("FechaExpedicionFacturaAnulada", &fecha(r.fecha_expedicion));
            x.cerrar("IDFactura");
            if d.anulacion.sin_registro_previo {
                x.texto("SinRegistroPrevio", "S");
            } else if d.anulacion.rechazo_previo {
                x.texto("RechazoPrevio", "S");
            }
        }
    }
    encadenamiento(&mut x, r, d);
    sistema(&mut x, s);
    x.texto("FechaHoraHusoGenRegistro", &momento);
    x.texto("TipoHuella", "01");
    x.texto("Huella", &r.huella);
    x.cerrar(if r.tipo == TipoRegistro::Alta { "RegistroAlta" } else { "RegistroAnulacion" });
    Ok(x.0)
}

/// Elemento raíz `RegFactuSistemaFacturacion` con la cabecera y los registros (de 1 a 1.000).
pub fn envio_xml(cabecera: &Cabecera, registros: &[(RegistroFacturacion, DatosEnvio)], s: &SistemaInformatico) -> Result<String, ErrorXml> {
    if registros.is_empty() || registros.len() > MAXIMO_REGISTROS_POR_ENVIO {
        return Err(ErrorXml::NumeroDeRegistros);
    }
    let mut x = Xml::default();
    x.persona("ObligadoEmision", &Persona { nombre: cabecera.nombre.clone(), id: IdPersona::Nif(cabecera.nif.clone()) });
    if let Some(representante) = &cabecera.representante {
        x.persona("Representante", representante);
    }
    if cabecera.incidencia {
        x.abrir("RemisionVoluntaria");
        x.texto("Incidencia", "S");
        x.cerrar("RemisionVoluntaria");
    }
    let mut salida = format!("<sum:RegFactuSistemaFacturacion xmlns:sum=\"{NS_LR}\" xmlns:sum1=\"{NS_SF}\"><sum:Cabecera>{}</sum:Cabecera>", x.0);
    for (r, d) in registros {
        salida.push_str(&format!("<sum:RegistroFactura>{}</sum:RegistroFactura>", registro_xml(r, d, s)?));
    }
    salida.push_str("</sum:RegFactuSistemaFacturacion>");
    Ok(salida)
}

/// Sobre SOAP 1.1 listo para enviar al servicio web.
pub fn sobre_soap(contenido: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><soapenv:Envelope xmlns:soapenv=\"http://schemas.xmlsoap.org/soap/envelope/\"><soapenv:Header/><soapenv:Body>{contenido}</soapenv:Body></soapenv:Envelope>"
    )
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::{Condiciones, RecargoVigente, calcular};
    use crate::documento::{DatosDocumento, Estado, Linea, Tercero, TipoDocumento};
    use crate::verifactu::{Contexto, registro};

    fn sistema_prueba() -> SistemaInformatico {
        SistemaInformatico {
            fabricante_nombre: "FABRICANTE DE PRUEBAS SL".into(),
            fabricante_nif: "B12345674".into(),
            nombre: "Factora".into(),
            id: "FA".into(),
            version: "0.1.0".into(),
            numero_instalacion: "00001".into(),
            solo_verifactu: true,
            multi_ot: false,
            multiples_ot: false,
        }
    }

    fn factura(id: i64, numero: u32, lineas: Vec<Linea>, condiciones: Condiciones, tercero: Tercero) -> Documento {
        let mut datos = DatosDocumento::nuevo(TipoDocumento::Factura, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        datos.tercero = tercero;
        datos.condiciones = condiciones;
        datos.lineas = lineas;
        let totales = calcular(&datos.lineas_calculo(), &datos.condiciones, &RecargoVigente);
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

    fn linea(descripcion: &str, cantidad: Decimal, precio: Decimal, iva: Decimal) -> Linea {
        Linea { descripcion: descripcion.into(), cantidad, precio, iva, ..Default::default() }
    }

    fn cliente() -> Tercero {
        Tercero { id: Some(1), nombre: "Cliente & Hijos <SL>".into(), nif: "75546719e".into(), pais: "ES".into(), ..Default::default() }
    }

    fn momento() -> DateTime<chrono::FixedOffset> {
        DateTime::parse_from_rfc3339("2026-10-20T10:00:00+02:00").unwrap()
    }

    fn registrar(doc: &Documento, anterior: Option<&RegistroFacturacion>) -> (RegistroFacturacion, DatosEnvio) {
        let r = registro(doc, Contexto::default(), "12345671F", anterior, momento());
        let d = DatosEnvio::de_documento(doc, &r, anterior, "EMPRESA DE PRUEBAS", Relacionadas::default());
        (r, d)
    }

    #[test]
    fn alta_con_dos_tipos_de_iva_y_encadenamiento() {
        let f1 = factura(1, 1, vec![linea("Mesa", dec!(1), dec!(100), dec!(21))], Condiciones::default(), cliente());
        let (r1, d1) = registrar(&f1, None);
        let f2 = factura(
            2,
            2,
            vec![linea("Libro", dec!(1), dec!(10), dec!(4)), linea("Silla", dec!(1), dec!(100), dec!(21))],
            Condiciones::default(),
            cliente(),
        );
        let (r2, d2) = registrar(&f2, Some(&r1));
        let xml1 = registro_xml(&r1, &d1, &sistema_prueba()).unwrap();
        assert!(xml1.contains("<sum1:PrimerRegistro>S</sum1:PrimerRegistro>"));
        let xml = registro_xml(&r2, &d2, &sistema_prueba()).unwrap();
        for esperado in [
            "<sum1:IDEmisorFactura>12345671F</sum1:IDEmisorFactura><sum1:NumSerieFactura>2600002</sum1:NumSerieFactura><sum1:FechaExpedicionFactura>20-10-2026</sum1:FechaExpedicionFactura>",
            "<sum1:TipoFactura>F1</sum1:TipoFactura>",
            "<sum1:DescripcionOperacion>Libro; Silla</sum1:DescripcionOperacion>",
            "<sum1:NombreRazon>Cliente &amp; Hijos &lt;SL&gt;</sum1:NombreRazon><sum1:NIF>75546719E</sum1:NIF>",
            "<sum1:TipoImpositivo>4</sum1:TipoImpositivo><sum1:BaseImponibleOimporteNoSujeto>10.00</sum1:BaseImponibleOimporteNoSujeto><sum1:CuotaRepercutida>0.40</sum1:CuotaRepercutida>",
            "<sum1:TipoImpositivo>21</sum1:TipoImpositivo><sum1:BaseImponibleOimporteNoSujeto>100.00</sum1:BaseImponibleOimporteNoSujeto><sum1:CuotaRepercutida>21.00</sum1:CuotaRepercutida>",
            "<sum1:CuotaTotal>21.40</sum1:CuotaTotal><sum1:ImporteTotal>131.40</sum1:ImporteTotal>",
            "<sum1:RegistroAnterior><sum1:IDEmisorFactura>12345671F</sum1:IDEmisorFactura><sum1:NumSerieFactura>2600001</sum1:NumSerieFactura>",
            "<sum1:FechaHoraHusoGenRegistro>2026-10-20T10:00:00+02:00</sum1:FechaHoraHusoGenRegistro><sum1:TipoHuella>01</sum1:TipoHuella>",
        ] {
            assert!(xml.contains(esperado), "falta {esperado}\nen {xml}");
        }
        assert!(xml.contains(&format!("<sum1:Huella>{}</sum1:Huella></sum1:RegistroAlta>", r2.huella)));
        assert!(xml.contains(&format!("<sum1:Huella>{}</sum1:Huella></sum1:RegistroAnterior>", r1.huella)));
    }

    #[test]
    fn exenta_con_recargo_y_tique() {
        let exenta = factura(1, 1, vec![linea("Exportación", dec!(1), dec!(50), dec!(21))], Condiciones { exento: true, ..Default::default() }, cliente());
        let (r, d) = registrar(&exenta, None);
        let xml = registro_xml(&r, &d, &sistema_prueba()).unwrap();
        assert!(xml.contains("<sum1:OperacionExenta>E1</sum1:OperacionExenta><sum1:BaseImponibleOimporteNoSujeto>50.00</sum1:BaseImponibleOimporteNoSujeto></sum1:DetalleDesglose>"), "{xml}");
        assert!(xml.contains("<sum1:CuotaTotal>0.00</sum1:CuotaTotal>"));

        let recargo = factura(
            2,
            2,
            vec![linea("Género", dec!(1), dec!(100), dec!(21))],
            Condiciones { recargo_equivalencia: true, ..Default::default() },
            cliente(),
        );
        let (r, d) = registrar(&recargo, None);
        let xml = registro_xml(&r, &d, &sistema_prueba()).unwrap();
        assert!(xml.contains("<sum1:TipoRecargoEquivalencia>5.2</sum1:TipoRecargoEquivalencia><sum1:CuotaRecargoEquivalencia>5.20</sum1:CuotaRecargoEquivalencia>"), "{xml}");
        assert!(xml.contains("<sum1:CuotaTotal>26.20</sum1:CuotaTotal><sum1:ImporteTotal>126.20</sum1:ImporteTotal>"));

        let mut tique = factura(3, 3, vec![linea("Café", dec!(2), dec!(1.5), dec!(10))], Condiciones::default(), Tercero::default());
        tique.datos.tipo = TipoDocumento::Tique;
        let (r, d) = registrar(&tique, None);
        let xml = registro_xml(&r, &d, &sistema_prueba()).unwrap();
        assert!(xml.contains("<sum1:TipoFactura>F2</sum1:TipoFactura>") && !xml.contains("Destinatarios"), "{xml}");
        assert!(!xml.contains("FacturaSinIdentifDestinatarioArt61d"));
    }

    #[test]
    fn factura_completa_sin_destinatario_rectificativa_y_extranjero() {
        let sin = factura(1, 1, vec![linea("Servicio", dec!(1), dec!(10), dec!(21))], Condiciones::default(), Tercero::default());
        let (r, d) = registrar(&sin, None);
        let xml = registro_xml(&r, &d, &sistema_prueba()).unwrap();
        assert!(xml.contains("<sum1:FacturaSinIdentifDestinatarioArt61d>S</sum1:FacturaSinIdentifDestinatarioArt61d>"));

        let original = factura(1, 1, vec![linea("Servicio", dec!(1), dec!(10), dec!(21))], Condiciones::default(), cliente());
        let rectificativa = factura(2, 1, vec![linea("Servicio", dec!(-1), dec!(10), dec!(21))], Condiciones::default(), cliente());
        let contexto = Contexto { rectificada: Some(&original), de_tiques: false };
        let r = registro(&rectificativa, contexto, "12345671F", None, momento());
        let d = DatosEnvio::de_documento(&rectificativa, &r, None, "EMPRESA", Relacionadas { rectificada: Some(&original), sustituidas: &[] });
        let xml = registro_xml(&r, &d, &sistema_prueba()).unwrap();
        assert!(xml.contains("<sum1:TipoFactura>R1</sum1:TipoFactura><sum1:TipoRectificativa>I</sum1:TipoRectificativa><sum1:FacturasRectificadas><sum1:IDFacturaRectificada><sum1:IDEmisorFactura>12345671F"), "{xml}");
        assert!(xml.contains("<sum1:BaseImponibleOimporteNoSujeto>-10.00</sum1:BaseImponibleOimporteNoSujeto>"));

        assert_eq!(id_persona("fr12345678901", "FR"), IdPersona::Otro { pais: "FR".into(), tipo: "02".into(), id: "FR12345678901".into() });
        assert_eq!(id_persona("X1", "US"), IdPersona::Otro { pais: "US".into(), tipo: "04".into(), id: "X1".into() });
        assert_eq!(id_persona("b12345674", ""), IdPersona::Nif("B12345674".into()));
    }

    #[test]
    fn anulacion_envio_y_limites() {
        let f = factura(1, 1, vec![linea("Servicio", dec!(1), dec!(10), dec!(21))], Condiciones::default(), cliente());
        let (r1, d1) = registrar(&f, None);
        let mut anulada = f.clone();
        anulada.estado = Estado::Anulado;
        let r2 = registro(&anulada, Contexto::default(), "12345671F", Some(&r1), momento());
        let d2 = DatosEnvio::de_documento(&anulada, &r2, Some(&r1), "EMPRESA", Relacionadas::default());
        let xml = registro_xml(&r2, &d2, &sistema_prueba()).unwrap();
        assert!(xml.starts_with("<sum1:RegistroAnulacion><sum1:IDVersion>1.0</sum1:IDVersion><sum1:IDFactura><sum1:IDEmisorFacturaAnulada>12345671F"), "{xml}");
        assert!(!xml.contains("Desglose"));

        let cabecera = Cabecera { nombre: "EMPRESA".into(), nif: "12345671F".into(), incidencia: false, representante: None };
        let envio = envio_xml(&cabecera, &[(r1.clone(), d1.clone()), (r2, d2)], &sistema_prueba()).unwrap();
        assert!(envio.starts_with("<sum:RegFactuSistemaFacturacion ") && envio.matches("<sum:RegistroFactura>").count() == 2);
        assert!(sobre_soap(&envio).contains("<soapenv:Body><sum:RegFactuSistemaFacturacion"));
        assert_eq!(envio_xml(&cabecera, &[], &sistema_prueba()), Err(ErrorXml::NumeroDeRegistros));
        let muchos = vec![(r1.clone(), d1.clone()); MAXIMO_REGISTROS_POR_ENVIO + 1];
        assert_eq!(envio_xml(&cabecera, &muchos, &sistema_prueba()), Err(ErrorXml::NumeroDeRegistros));
        let sin_datos = DatosEnvio { anterior: None, alta: None, anulacion: MarcasAnulacion::default() };
        assert!(matches!(registro_xml(&r1, &sin_datos, &sistema_prueba()), Err(ErrorXml::SinDatos(_))));
    }

    /// Los mensajes validan contra los esquemas oficiales (necesita `xmllint`).
    #[test]
    #[ignore = "necesita xmllint (libxml2)"]
    fn los_mensajes_validan_contra_los_esquemas_de_la_aeat() {
        use crate::pruebas_xsd::validar_aeat;
        let cabecera = Cabecera { nombre: "EMPRESA DE PRUEBAS".into(), nif: "12345671F".into(), incidencia: false, representante: None };
        let mut registros: Vec<(RegistroFacturacion, DatosEnvio)> = Vec::new();
        let mut sube = |doc: &Documento, contexto: Contexto<'_>, relacionadas: Relacionadas<'_>| {
            let anterior = registros.last().map(|(r, _)| r.clone());
            let r = registro(doc, contexto, "12345671F", anterior.as_ref(), momento());
            let d = DatosEnvio::de_documento(doc, &r, anterior.as_ref(), "EMPRESA DE PRUEBAS", relacionadas);
            registros.push((r, d));
        };
        let normal = factura(1, 1, vec![linea("Mesa", dec!(1), dec!(100), dec!(21)), linea("Libro", dec!(2), dec!(5), dec!(4))], Condiciones::default(), cliente());
        sube(&normal, Contexto::default(), Relacionadas::default());
        let exenta = factura(2, 2, vec![linea("Exportación", dec!(1), dec!(50), dec!(21))], Condiciones { exento: true, ..Default::default() }, cliente());
        sube(&exenta, Contexto::default(), Relacionadas::default());
        let recargo = factura(3, 3, vec![linea("Género", dec!(1), dec!(100), dec!(21))], Condiciones { recargo_equivalencia: true, ..Default::default() }, cliente());
        sube(&recargo, Contexto::default(), Relacionadas::default());
        let extranjero = Tercero { nombre: "Société SARL".into(), nif: "FR12345678901".into(), pais: "FR".into(), ..Default::default() };
        sube(&factura(4, 4, vec![linea("Servicio", dec!(1), dec!(10), dec!(21))], Condiciones::default(), extranjero), Contexto::default(), Relacionadas::default());
        sube(&factura(5, 5, vec![linea("Servicio", dec!(1), dec!(10), dec!(21))], Condiciones::default(), Tercero::default()), Contexto::default(), Relacionadas::default());
        let mut tique = factura(6, 6, vec![linea("Café", dec!(2), dec!(1.5), dec!(10))], Condiciones::default(), Tercero::default());
        tique.datos.tipo = TipoDocumento::Tique;
        sube(&tique, Contexto::default(), Relacionadas::default());
        let rectificativa = factura(7, 1, vec![linea("Mesa", dec!(-1), dec!(100), dec!(21))], Condiciones::default(), cliente());
        sube(&rectificativa, Contexto { rectificada: Some(&normal), de_tiques: false }, Relacionadas { rectificada: Some(&normal), sustituidas: &[] });
        let sustituta = factura(8, 7, vec![linea("Café", dec!(2), dec!(1.5), dec!(10))], Condiciones::default(), cliente());
        sube(&sustituta, Contexto { rectificada: None, de_tiques: true }, Relacionadas { rectificada: None, sustituidas: std::slice::from_ref(&tique) });
        let mut anulada = normal.clone();
        anulada.estado = Estado::Anulado;
        sube(&anulada, Contexto::default(), Relacionadas::default());

        validar_aeat("SuministroLR.xsd", &envio_xml(&cabecera, &registros, &sistema_prueba()).unwrap());
        // Con la marca de incidencia técnica.
        let con_incidencia = Cabecera { incidencia: true, ..cabecera.clone() };
        let xml = envio_xml(&con_incidencia, &registros[..1], &sistema_prueba()).unwrap();
        assert!(xml.contains("</sum1:ObligadoEmision><sum1:RemisionVoluntaria><sum1:Incidencia>S</sum1:Incidencia></sum1:RemisionVoluntaria></sum:Cabecera>"), "{xml}");
        validar_aeat("SuministroLR.xsd", &xml);
        // Con representante (gestoría), solo y junto a la incidencia técnica.
        let gestoria = Persona { nombre: "GESTORÍA PÉREZ Y ASOCIADOS, S.L.".into(), id: IdPersona::Nif("B12345674".into()) };
        let con_representante = Cabecera { representante: Some(gestoria), ..cabecera.clone() };
        let xml = envio_xml(&con_representante, &registros[..2], &sistema_prueba()).unwrap();
        validar_aeat("SuministroLR.xsd", &xml);
        let ambos = Cabecera { incidencia: true, ..con_representante };
        validar_aeat("SuministroLR.xsd", &envio_xml(&ambos, &registros[..1], &sistema_prueba()).unwrap());
        for (r, d) in &registros {
            validar_aeat("SuministroLR.xsd", &envio_xml(&cabecera, &[(r.clone(), d.clone())], &sistema_prueba()).unwrap());
        }
    }

    #[test]
    fn el_representante_va_en_la_cabecera_justo_despues_del_obligado() {
        let f = factura(1, 1, vec![linea("Servicio", dec!(1), dec!(10), dec!(21))], Condiciones::default(), cliente());
        let (r, d) = registrar(&f, None);
        let gestoria = Persona { nombre: "GESTORÍA & CIA".into(), id: IdPersona::Nif("B12345674".into()) };
        let cabecera = Cabecera { nombre: "EMPRESA".into(), nif: "12345671F".into(), incidencia: true, representante: Some(gestoria) };
        let xml = envio_xml(&cabecera, &[(r.clone(), d.clone())], &sistema_prueba()).unwrap();
        assert!(
            xml.contains("</sum1:ObligadoEmision><sum1:Representante><sum1:NombreRazon>GESTORÍA &amp; CIA</sum1:NombreRazon><sum1:NIF>B12345674</sum1:NIF></sum1:Representante><sum1:RemisionVoluntaria>"),
            "{xml}"
        );
        // Sin representante no hay elemento.
        let solo = Cabecera { representante: None, ..cabecera };
        assert!(!envio_xml(&solo, &[(r, d)], &sistema_prueba()).unwrap().contains("Representante"));
    }

    #[test]
    fn altas_de_subsanacion_y_anulaciones_con_marcas() {
        let f = factura(1, 1, vec![linea("Servicio", dec!(1), dec!(10), dec!(21))], Condiciones::default(), cliente());
        let (r, mut d) = registrar(&f, None);
        let sin_marca = registro_xml(&r, &d, &sistema_prueba()).unwrap();
        assert!(!sin_marca.contains("Subsanacion") && !sin_marca.contains("RechazoPrevio"));

        d.alta.as_mut().unwrap().subsanacion = Some(SubsanacionAlta::Existente);
        let xml = registro_xml(&r, &d, &sistema_prueba()).unwrap();
        assert!(xml.contains("</sum1:NombreRazonEmisor><sum1:Subsanacion>S</sum1:Subsanacion><sum1:TipoFactura>"), "{xml}");
        assert!(!xml.contains("RechazoPrevio"));
        d.alta.as_mut().unwrap().subsanacion = Some(SubsanacionAlta::PorRechazo);
        let xml = registro_xml(&r, &d, &sistema_prueba()).unwrap();
        assert!(xml.contains("<sum1:Subsanacion>S</sum1:Subsanacion><sum1:RechazoPrevio>X</sum1:RechazoPrevio><sum1:TipoFactura>"), "{xml}");

        let mut anulada = f.clone();
        anulada.estado = Estado::Anulado;
        let ra = registro(&anulada, Contexto::default(), "12345671F", Some(&r), momento());
        let mut da = DatosEnvio::de_documento(&anulada, &ra, Some(&r), "EMPRESA", Relacionadas::default());
        let normal = registro_xml(&ra, &da, &sistema_prueba()).unwrap();
        assert!(!normal.contains("SinRegistroPrevio") && !normal.contains("RechazoPrevio"));
        da.anulacion = MarcasAnulacion { sin_registro_previo: true, rechazo_previo: false };
        let xml = registro_xml(&ra, &da, &sistema_prueba()).unwrap();
        assert!(xml.contains("</sum1:IDFactura><sum1:SinRegistroPrevio>S</sum1:SinRegistroPrevio><sum1:Encadenamiento>"), "{xml}");
        da.anulacion = MarcasAnulacion { sin_registro_previo: false, rechazo_previo: true };
        let xml = registro_xml(&ra, &da, &sistema_prueba()).unwrap();
        assert!(xml.contains("</sum1:IDFactura><sum1:RechazoPrevio>S</sum1:RechazoPrevio><sum1:Encadenamiento>"), "{xml}");
    }

    /// Los registros de subsanación validan contra el esquema oficial (necesita `xmllint`).
    #[test]
    #[ignore = "necesita xmllint (libxml2)"]
    fn las_subsanaciones_validan_contra_los_esquemas_de_la_aeat() {
        use crate::pruebas_xsd::validar_aeat;
        let cabecera = Cabecera { nombre: "EMPRESA".into(), nif: "12345671F".into(), incidencia: false, representante: None };
        let f = factura(1, 1, vec![linea("Servicio", dec!(1), dec!(10), dec!(21))], Condiciones::default(), cliente());
        let (r, d) = registrar(&f, None);
        let mut anulada = f.clone();
        anulada.estado = Estado::Anulado;
        let ra = registro(&anulada, Contexto::default(), "12345671F", Some(&r), momento());
        let da = DatosEnvio::de_documento(&anulada, &ra, Some(&r), "EMPRESA", Relacionadas::default());
        for sub in [SubsanacionAlta::Existente, SubsanacionAlta::PorRechazo] {
            let mut d = d.clone();
            d.alta.as_mut().unwrap().subsanacion = Some(sub);
            validar_aeat("SuministroLR.xsd", &envio_xml(&cabecera, &[(r.clone(), d)], &sistema_prueba()).unwrap());
        }
        for marcas in [MarcasAnulacion { sin_registro_previo: true, rechazo_previo: false }, MarcasAnulacion { sin_registro_previo: false, rechazo_previo: true }] {
            let mut da = da.clone();
            da.anulacion = marcas;
            validar_aeat("SuministroLR.xsd", &envio_xml(&cabecera, &[(ra.clone(), da)], &sistema_prueba()).unwrap());
        }
    }
}
