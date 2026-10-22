//! Cliente HTTPS del servicio web de la AEAT. Solo transporta: construye la conexión con el
//! certificado de cliente de la identidad y devuelve el cuerpo de la respuesta. Qué se envía, a
//! qué entorno y cuándo lo decide `factora-app` (ver `ServicioEnvioAeat`).

use std::time::Duration;

use factora_app::{ClienteAeat, Identidad};
use ureq::tls::{Certificate, ClientCert, PrivateKey, RootCerts, TlsConfig};
use zeroize::Zeroizing;

/// Direcciones a las que este cliente acepta enviar: solo los servidores de la AEAT. Una
/// protección más contra un destino equivocado (el certificado no debe ir a cualquier sitio).
const SERVIDORES_PERMITIDOS: &[&str] = &["prewww1.aeat.es", "prewww10.aeat.es", "www1.agenciatributaria.gob.es", "www10.agenciatributaria.gob.es"];

/// Tiempo máximo de todo el envío (la AEAT puede tardar con 1.000 registros).
const TIEMPO_MAXIMO: Duration = Duration::from_secs(120);

pub struct ClienteHttpsAeat {
    /// Direcciones permitidas además de las de la AEAT (pruebas con un servidor local).
    extra: Vec<String>,
}

impl ClienteHttpsAeat {
    pub fn new() -> Self {
        Self { extra: Vec::new() }
    }

    /// Permite además un servidor (`host:puerto`), para pruebas con un servidor simulado en local.
    pub fn con_servidor_de_pruebas(mut self, servidor: impl Into<String>) -> Self {
        self.extra.push(servidor.into());
        self
    }

    fn permitido(&self, url: &str) -> bool {
        let Some(resto) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else { return false };
        let servidor = resto.split('/').next().unwrap_or_default();
        let host = servidor.split(':').next().unwrap_or_default();
        let es_aeat = url.starts_with("https://") && SERVIDORES_PERMITIDOS.contains(&host);
        es_aeat || self.extra.iter().any(|e| e == servidor)
    }
}

/// Clave PKCS#8 en formato PEM (ureq no admite el DER suelto en su interfaz pública).
fn pem_pkcs8(der: &[u8]) -> String {
    const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut base64 = String::with_capacity(der.len() * 4 / 3 + 4);
    for trozo in der.chunks(3) {
        let n = trozo.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            base64.push(if i <= trozo.len() { char::from(LETRAS[(n >> (18 - 6 * i) & 63) as usize]) } else { '=' });
        }
    }
    let lineas: Vec<&str> = base64.as_bytes().chunks(64).map(|l| std::str::from_utf8(l).unwrap_or_default()).collect();
    format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", lineas.join("\n"))
}

impl Default for ClienteHttpsAeat {
    fn default() -> Self {
        Self::new()
    }
}

impl ClienteAeat for ClienteHttpsAeat {
    fn enviar(&self, url: &str, sobre: &str, identidad: &Identidad) -> Result<String, String> {
        if !self.permitido(url) {
            return Err(format!("destino no permitido: {url}"));
        }
        let cadena: Vec<Certificate<'static>> = identidad.cadena.iter().map(|der| Certificate::from_der(der).to_owned()).collect();
        let pem = Zeroizing::new(pem_pkcs8(&identidad.clave_privada));
        let clave = PrivateKey::from_pem(pem.as_bytes()).map_err(|e| format!("clave privada no válida: {e}"))?;
        let tls = TlsConfig::builder().client_cert(Some(ClientCert::new_with_certs(&cadena, clave))).root_certs(RootCerts::WebPki).build();
        let agente = ureq::Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(TIEMPO_MAXIMO))
            // Un 500 con SOAPFault es una respuesta válida: hay que leer su cuerpo.
            .http_status_as_error(false)
            .build()
            .new_agent();
        let mut respuesta = agente
            .post(url)
            .header("Content-Type", "text/xml; charset=UTF-8")
            .header("SOAPAction", "")
            .send(sobre.as_bytes())
            .map_err(|e| e.to_string())?;
        respuesta.body_mut().read_to_string().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pem_de_la_clave() {
        assert_eq!(pem_pkcs8(b"Man"), "-----BEGIN PRIVATE KEY-----\nTWFu\n-----END PRIVATE KEY-----\n");
        assert_eq!(pem_pkcs8(b"Ma"), "-----BEGIN PRIVATE KEY-----\nTWE=\n-----END PRIVATE KEY-----\n");
        assert_eq!(pem_pkcs8(b"M"), "-----BEGIN PRIVATE KEY-----\nTQ==\n-----END PRIVATE KEY-----\n");
        assert_eq!(pem_pkcs8(&[0xff; 100]).lines().nth(1).unwrap().len(), 64);
    }

    #[test]
    fn solo_acepta_los_servidores_de_la_aeat() {
        let c = ClienteHttpsAeat::new();
        for bueno in [
            "https://prewww1.aeat.es/wlpl/TIKE-CONT/ws/SistemaFacturacion/VerifactuSOAP",
            "https://prewww10.aeat.es/x",
            "https://www1.agenciatributaria.gob.es/wlpl/TIKE-CONT/ws/SistemaFacturacion/VerifactuSOAP",
        ] {
            assert!(c.permitido(bueno), "{bueno}");
        }
        for malo in [
            "http://prewww1.aeat.es/x",
            "https://prewww1.aeat.es.evil.com/x",
            "https://evil.com/prewww1.aeat.es",
            "https://localhost:8443/x",
            "ftp://prewww1.aeat.es/x",
            "prewww1.aeat.es",
        ] {
            assert!(!c.permitido(malo), "{malo}");
        }
        let local = ClienteHttpsAeat::new().con_servidor_de_pruebas("127.0.0.1:9999");
        assert!(local.permitido("http://127.0.0.1:9999/envio") && !local.permitido("http://127.0.0.1:9998/envio"));
    }
}
