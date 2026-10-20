//! Adaptador de correo: implementa [`EnviadorCorreo`] con lettre (SMTP con rustls, o ficheros
//! .eml en una carpeta para pruebas y envío manual).

use factora_app::EnviadorCorreo;
use factora_core::correo::{ConfiguracionCorreo, Mensaje, ModoEnvio, Seguridad};
use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{FileTransport, SmtpTransport, Transport};

#[derive(Debug, Clone, Copy, Default)]
pub struct EnviadorLettre;

impl EnviadorCorreo for EnviadorLettre {
    fn enviar(&self, configuracion: &ConfiguracionCorreo, mensaje: &Mensaje) -> Result<(), String> {
        let correo = construir(configuracion, mensaje)?;
        match configuracion.modo {
            ModoEnvio::Carpeta => {
                std::fs::create_dir_all(&configuracion.carpeta).map_err(|e| e.to_string())?;
                FileTransport::new(&configuracion.carpeta).send(&correo).map(|_| ()).map_err(|e| e.to_string())
            }
            ModoEnvio::Smtp => smtp(configuracion)?.send(&correo).map(|_| ()).map_err(|e| e.to_string()),
        }
    }
}

fn buzon(nombre: &str, direccion: &str) -> Result<Mailbox, String> {
    let direccion = direccion.parse().map_err(|e| format!("dirección «{direccion}» no válida: {e}"))?;
    Ok(Mailbox::new((!nombre.is_empty()).then(|| nombre.to_string()), direccion))
}

/// Mensaje MIME: texto y, si los hay, adjuntos.
pub fn construir(configuracion: &ConfiguracionCorreo, mensaje: &Mensaje) -> Result<lettre::Message, String> {
    let mut constructor = lettre::Message::builder()
        .from(buzon(&configuracion.remitente_nombre, &configuracion.remitente_email)?)
        .subject(&mensaje.datos.asunto);
    for para in &mensaje.datos.para {
        constructor = constructor.to(buzon("", para)?);
    }
    for cc in &mensaje.datos.cc {
        constructor = constructor.cc(buzon("", cc)?);
    }
    let mut cuerpo = MultiPart::mixed().singlepart(SinglePart::plain(mensaje.datos.cuerpo.clone()));
    for adjunto in &mensaje.adjuntos {
        let tipo = ContentType::parse(&adjunto.tipo_mime).map_err(|e| e.to_string())?;
        cuerpo = cuerpo.singlepart(Attachment::new(adjunto.nombre.clone()).body(adjunto.contenido.clone(), tipo));
    }
    constructor.multipart(cuerpo).map_err(|e| e.to_string())
}

fn smtp(c: &ConfiguracionCorreo) -> Result<SmtpTransport, String> {
    let constructor = match c.seguridad {
        Seguridad::Tls => SmtpTransport::relay(&c.servidor).map_err(|e| e.to_string())?,
        Seguridad::StartTls => SmtpTransport::starttls_relay(&c.servidor).map_err(|e| e.to_string())?,
        Seguridad::Ninguna => SmtpTransport::builder_dangerous(&c.servidor),
    };
    let constructor = constructor.port(c.puerto);
    let constructor = if c.usuario.is_empty() {
        constructor
    } else {
        constructor.credentials(Credentials::new(c.usuario.clone(), c.contrasena.clone()))
    };
    Ok(constructor.build())
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use factora_core::correo::{Adjunto, DatosMensaje, EstadoMensaje};

    use super::*;

    fn mensaje() -> Mensaje {
        Mensaje {
            id: 1,
            datos: DatosMensaje { para: vec!["ana@cliente.es".into()], cc: vec![], asunto: "Factura 2600001".into(), cuerpo: "Le adjuntamos la factura.".into() },
            adjuntos: vec![Adjunto { nombre: "Factura 2600001.pdf".into(), tipo_mime: "application/pdf".into(), contenido: b"%PDF-1.7".to_vec(), tamano: 8 }],
            estado: EstadoMensaje::Pendiente,
            error: String::new(),
            documento_id: None,
            creado: DateTime::parse_from_rfc3339("2026-10-20T12:00:00+01:00").unwrap(),
            enviado: None,
        }
    }

    #[test]
    fn guarda_el_eml_en_la_carpeta() {
        let carpeta = tempfile::tempdir().unwrap();
        let configuracion = ConfiguracionCorreo {
            modo: ModoEnvio::Carpeta,
            carpeta: carpeta.path().display().to_string(),
            remitente_nombre: "ACME".into(),
            remitente_email: "facturas@acme.es".into(),
            ..Default::default()
        };
        EnviadorLettre.enviar(&configuracion, &mensaje()).unwrap();
        let eml = std::fs::read_dir(carpeta.path()).unwrap().next().unwrap().unwrap().path();
        let texto = std::fs::read_to_string(eml).unwrap();
        assert!(texto.contains("From: ACME <facturas@acme.es>"));
        assert!(texto.contains("To: ana@cliente.es"));
        assert!(texto.contains("Subject: Factura 2600001"));
        assert!(texto.contains("filename=\"Factura 2600001.pdf\""));
    }

    #[test]
    fn direcciones_no_validas() {
        let configuracion = ConfiguracionCorreo { remitente_email: "mal".into(), ..Default::default() };
        assert!(construir(&configuracion, &mensaje()).unwrap_err().contains("no válida"));
    }
}
