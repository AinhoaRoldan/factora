//! Datos públicos de un certificado X.509.

use chrono::{DateTime, NaiveDate};
use factora_core::certificado::{DatosCertificado, nif_de_atributo};
use sha2::{Digest, Sha256};
use x509_parser::prelude::*;

const NOMBRE_COMUN: &str = "2.5.4.3";
const NUMERO_SERIE: &str = "2.5.4.5";
const ORGANIZACION: &str = "2.5.4.10";
const ID_ORGANIZACION: &str = "2.5.4.97";

pub fn datos(der: &[u8]) -> Result<DatosCertificado, String> {
    let (_, x) = X509Certificate::from_der(der).map_err(|e| format!("certificado X.509 no válido: {e}"))?;
    let atributo = |nombre: &X509Name, oid: &str| {
        nombre
            .iter_attributes()
            .find(|a| a.attr_type().to_id_string() == oid)
            .and_then(|a| a.as_str().ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let sujeto = x.subject();
    let titular = atributo(sujeto, NOMBRE_COMUN).or_else(|| atributo(sujeto, ORGANIZACION)).unwrap_or_else(|| sujeto.to_string());
    let emisor = atributo(x.issuer(), NOMBRE_COMUN).or_else(|| atributo(x.issuer(), ORGANIZACION)).unwrap_or_else(|| x.issuer().to_string());
    let fecha = |t: ASN1Time| -> Result<NaiveDate, String> {
        DateTime::from_timestamp(t.timestamp(), 0).map(|d| d.date_naive()).ok_or_else(|| "fecha del certificado fuera de rango".to_string())
    };
    let autenticacion_cliente = match x.extended_key_usage() {
        Ok(Some(uso)) => uso.value.client_auth || uso.value.any,
        Ok(None) => true,
        Err(_) => false,
    };
    Ok(DatosCertificado {
        huella: Sha256::digest(der).iter().map(|b| format!("{b:02x}")).collect(),
        nif_titular: atributo(sujeto, NUMERO_SERIE).and_then(|s| nif_de_atributo(&s)),
        entidad: atributo(sujeto, ORGANIZACION),
        nif_entidad: atributo(sujeto, ID_ORGANIZACION).and_then(|s| nif_de_atributo(&s)),
        titular,
        emisor,
        numero_serie: x.raw_serial().iter().map(|b| format!("{b:02X}")).collect(),
        valido_desde: fecha(x.validity().not_before)?,
        valido_hasta: fecha(x.validity().not_after)?,
        autenticacion_cliente,
    })
}

/// `emisor` ha emitido `certificado` (por nombre; no se comprueba la firma).
pub fn emitido_por(emisor: &[u8], certificado: &[u8]) -> bool {
    let (Ok((_, e)), Ok((_, c))) = (X509Certificate::from_der(emisor), X509Certificate::from_der(certificado)) else {
        return false;
    };
    e.subject() == c.issuer()
}
