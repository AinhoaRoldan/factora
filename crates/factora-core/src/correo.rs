//! Correo electrónico: configuración de envío, mensajes y plantillas de texto por tipo de documento
//! (la «correspondencia entre formatos» de FactuCont).

use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

use crate::documento::TipoDocumento;
use crate::validacion::{ErroresValidacion, Validador, recortar};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum ModoEnvio {
    /// Envío real por SMTP.
    Smtp,
    /// Guarda cada mensaje como fichero .eml en una carpeta (pruebas o envío manual).
    #[default]
    Carpeta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Seguridad {
    /// STARTTLS (habitual en el puerto 587).
    #[default]
    StartTls,
    /// TLS implícito (puerto 465).
    Tls,
    /// Sin cifrado (solo servidores locales).
    Ninguna,
}

/// Configuración de envío de la empresa.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ConfiguracionCorreo {
    pub modo: ModoEnvio,
    pub servidor: String,
    pub puerto: u16,
    pub seguridad: Seguridad,
    pub usuario: String,
    pub contrasena: String,
    pub remitente_nombre: String,
    pub remitente_email: String,
    /// Carpeta de salida en modo `carpeta`.
    pub carpeta: String,
    /// Texto que se añade al final de cada mensaje.
    pub firma: String,
}

impl ConfiguracionCorreo {
    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        recortar(&mut [&mut self.servidor, &mut self.usuario, &mut self.remitente_nombre, &mut self.remitente_email, &mut self.carpeta]);
        let mut v = Validador::default();
        v.exigir(es_email(&self.remitente_email), "remitente_email", "no parece una dirección de correo");
        match self.modo {
            ModoEnvio::Smtp => {
                v.obligatorio(&self.servidor, "servidor");
                v.exigir(self.puerto != 0, "puerto", "indica el puerto del servidor");
            }
            ModoEnvio::Carpeta => v.obligatorio(&self.carpeta, "carpeta"),
        }
        v.resultado(self)
    }
}

pub fn es_email(texto: &str) -> bool {
    let texto = texto.trim();
    let Some((usuario, dominio)) = texto.split_once('@') else { return false };
    !usuario.is_empty() && dominio.contains('.') && !dominio.starts_with('.') && !dominio.ends_with('.') && !texto.contains(char::is_whitespace)
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoMensaje {
    #[default]
    Pendiente,
    Enviado,
    /// El último intento falló; se puede reintentar.
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Adjunto {
    pub nombre: String,
    pub tipo_mime: String,
    #[serde(skip)]
    pub contenido: Vec<u8>,
    /// Tamaño en bytes (el contenido no se serializa).
    pub tamano: usize,
}

/// Datos editables de un mensaje.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosMensaje {
    pub para: Vec<String>,
    pub cc: Vec<String>,
    pub asunto: String,
    pub cuerpo: String,
}

impl DatosMensaje {
    /// ¿Contiene `texto` (sin distinguir mayúsculas) algún destinatario (para o copia) o el asunto?
    /// Un texto vacío lo cumple todo. La base de datos replica esta definición en SQL.
    pub fn coincide(&self, texto: &str) -> bool {
        let t = texto.trim().to_lowercase();
        t.is_empty()
            || self.asunto.to_lowercase().contains(&t)
            || self.para.iter().chain(&self.cc).any(|d| d.to_lowercase().contains(&t))
    }

    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        for lista in [&mut self.para, &mut self.cc] {
            *lista = lista.iter().map(|d| d.trim().to_string()).filter(|d| !d.is_empty()).collect();
        }
        self.asunto = self.asunto.trim().to_string();
        let mut v = Validador::default();
        v.exigir(!self.para.is_empty(), "para", "indica al menos un destinatario");
        v.exigir(self.para.iter().chain(&self.cc).all(|d| es_email(d)), "para", "hay direcciones de correo no válidas");
        v.obligatorio(&self.asunto, "asunto");
        v.resultado(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Mensaje {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosMensaje,
    pub adjuntos: Vec<Adjunto>,
    pub estado: EstadoMensaje,
    /// Motivo del último fallo de envío.
    pub error: String,
    pub documento_id: Option<i64>,
    pub creado: DateTime<FixedOffset>,
    pub enviado: Option<DateTime<FixedOffset>>,
}

/// Plantilla de asunto y cuerpo para enviar un tipo de documento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct PlantillaCorreo {
    pub asunto: String,
    pub cuerpo: String,
}

impl PlantillaCorreo {
    /// Plantilla incorporada. Campos: {documento} {numero} {fecha} {total} {cliente} {empresa}.
    pub fn por_defecto(tipo: TipoDocumento) -> Self {
        let documento = match tipo {
            TipoDocumento::Factura => "la factura",
            TipoDocumento::Tique => "la factura simplificada",
            TipoDocumento::Albaran => "el albarán",
            TipoDocumento::Presupuesto => "el presupuesto",
            TipoDocumento::PedidoProveedor => "el pedido",
            TipoDocumento::Gasto => "el documento",
        };
        Self {
            asunto: "{documento} {numero} de {empresa}".into(),
            cuerpo: format!(
                "Estimado/a {{cliente}}:\n\nLe adjuntamos {documento} {{numero}} de fecha {{fecha}} por importe de {{total}}.\n\nUn saludo,\n{{empresa}}"
            ),
        }
    }

    /// Sustituye los campos `{nombre}` por sus valores; los desconocidos se dejan tal cual.
    pub fn rellenar(texto: &str, valores: &[(&str, &str)]) -> String {
        valores.iter().fold(texto.to_string(), |acumulado, (campo, valor)| acumulado.replace(&format!("{{{campo}}}"), valor))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direcciones_de_correo() {
        assert!(es_email("ana@acme.es"));
        assert!(!es_email("ana@acme"));
        assert!(!es_email("ana acme@x.es"));
        assert!(!es_email("@acme.es"));
    }

    #[test]
    fn configuracion_segun_modo() {
        let base = ConfiguracionCorreo { remitente_email: "facturas@acme.es".into(), ..Default::default() };
        let campos = |c: ConfiguracionCorreo| c.validar().err().map(|e| e.0.into_iter().map(|e| e.campo).collect::<Vec<_>>()).unwrap_or_default();
        assert_eq!(campos(base.clone()), ["carpeta"]);
        assert_eq!(campos(ConfiguracionCorreo { modo: ModoEnvio::Smtp, ..base.clone() }), ["servidor", "puerto"]);
        assert!(ConfiguracionCorreo { carpeta: "/tmp/salida".into(), ..base }.validar().is_ok());
    }

    #[test]
    fn mensaje_valido() {
        let m = DatosMensaje { para: vec![" ana@acme.es ".into(), "".into()], asunto: " Factura ".into(), ..Default::default() };
        let m = m.validar().unwrap();
        assert_eq!((m.para, m.asunto.as_str()), (vec!["ana@acme.es".to_string()], "Factura"));
        assert!(DatosMensaje { para: vec!["mal".into()], asunto: "x".into(), ..Default::default() }.validar().is_err());
    }

    #[test]
    fn rellena_la_plantilla() {
        let p = PlantillaCorreo::por_defecto(TipoDocumento::Factura);
        let valores = [("documento", "Factura"), ("numero", "2600001"), ("empresa", "ACME"), ("cliente", "Ana"), ("fecha", "20/10/2026"), ("total", "121,00 €")];
        assert_eq!(PlantillaCorreo::rellenar(&p.asunto, &valores), "Factura 2600001 de ACME");
        assert!(PlantillaCorreo::rellenar(&p.cuerpo, &valores).contains("la factura 2600001 de fecha 20/10/2026 por importe de 121,00 €"));
        assert_eq!(PlantillaCorreo::rellenar("{otro}", &valores), "{otro}");
    }
}
