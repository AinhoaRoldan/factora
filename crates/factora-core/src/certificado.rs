//! Certificados electrónicos: datos públicos de un certificado y reglas sobre su vigencia y su
//! titular. La lectura de los ficheros y la custodia de las contraseñas son de los adaptadores.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::nif;

/// Días de antelación con los que se avisa de que un certificado va a caducar.
pub const DIAS_AVISO_CADUCIDAD: i64 = 30;

/// Datos públicos de un certificado (no incluye la clave privada).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosCertificado {
    /// SHA-256 del certificado en DER, en hexadecimal: identifica el certificado en el almacén.
    pub huella: String,
    /// Nombre común (CN) del sujeto.
    pub titular: String,
    /// NIF de la persona física (atributo `serialNumber`, p. ej. «IDCES-12345671F»).
    pub nif_titular: Option<String>,
    /// Entidad representada (atributo `O`), en certificados de representante.
    pub entidad: Option<String>,
    /// NIF de la entidad (atributo `organizationIdentifier`, p. ej. «VATES-B12345678»).
    pub nif_entidad: Option<String>,
    /// Nombre común (o, si no tiene, organización) del emisor.
    pub emisor: String,
    pub numero_serie: String,
    pub valido_desde: NaiveDate,
    pub valido_hasta: NaiveDate,
    /// Admite autenticación de cliente TLS (necesaria para los servicios web de la AEAT).
    pub autenticacion_cliente: bool,
}

/// Situación de un certificado en una fecha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoCertificado {
    /// Todavía no es válido.
    Futuro,
    Vigente,
    /// Vigente, pero caduca dentro de [`DIAS_AVISO_CADUCIDAD`] días o menos.
    CaducaPronto { dias: i64 },
    Caducado,
}

impl DatosCertificado {
    pub fn estado(&self, hoy: NaiveDate) -> EstadoCertificado {
        if hoy < self.valido_desde {
            return EstadoCertificado::Futuro;
        }
        if hoy > self.valido_hasta {
            return EstadoCertificado::Caducado;
        }
        let dias = (self.valido_hasta - hoy).num_days();
        if dias <= DIAS_AVISO_CADUCIDAD { EstadoCertificado::CaducaPronto { dias } } else { EstadoCertificado::Vigente }
    }

    pub fn es_valido(&self, hoy: NaiveDate) -> bool {
        matches!(self.estado(hoy), EstadoCertificado::Vigente | EstadoCertificado::CaducaPronto { .. })
    }

    /// El certificado es del titular con ese NIF, como persona o como entidad representada.
    pub fn sirve_para(&self, nif_empresa: &str) -> bool {
        let Some(buscado) = normalizar_nif(nif_empresa) else { return false };
        [&self.nif_titular, &self.nif_entidad].into_iter().flatten().any(|n| normalizar_nif(n).as_deref() == Some(&buscado))
    }
}

/// NIF de un atributo del certificado: quita los prefijos de ETSI EN 319 412-1 («IDCES-»,
/// «VATES-») y, si es válido, lo deja normalizado.
pub fn nif_de_atributo(valor: &str) -> Option<String> {
    let valor = valor.trim();
    let sin_prefijo = ["IDCES-", "VATES-", "PASES-", "IDCES", "VATES", "ES"]
        .iter()
        .find_map(|p| valor.strip_prefix(p))
        .unwrap_or(valor);
    normalizar_nif(sin_prefijo)
}

fn normalizar_nif(valor: &str) -> Option<String> {
    nif::validar(valor).ok().map(|(n, _)| n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn certificado() -> DatosCertificado {
        DatosCertificado {
            huella: "ab".into(),
            titular: "PÉREZ LÓPEZ ANA - 12345671F".into(),
            nif_titular: Some("12345671F".into()),
            entidad: Some("TALLERES EJEMPLO SL".into()),
            nif_entidad: Some("B12345674".into()),
            emisor: "AC FNMT Usuarios".into(),
            numero_serie: "01".into(),
            valido_desde: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            valido_hasta: NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
            autenticacion_cliente: true,
        }
    }

    fn dia(a: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    #[test]
    fn estado_segun_la_fecha() {
        let c = certificado();
        assert_eq!(c.estado(dia(2025, 12, 31)), EstadoCertificado::Futuro);
        assert_eq!(c.estado(dia(2026, 1, 1)), EstadoCertificado::Vigente);
        assert_eq!(c.estado(dia(2027, 12, 1)), EstadoCertificado::CaducaPronto { dias: 30 });
        assert_eq!(c.estado(dia(2027, 12, 31)), EstadoCertificado::CaducaPronto { dias: 0 });
        assert_eq!(c.estado(dia(2028, 1, 1)), EstadoCertificado::Caducado);
        assert!(c.es_valido(dia(2027, 12, 31)));
        assert!(!c.es_valido(dia(2028, 1, 1)));
    }

    #[test]
    fn sirve_a_la_persona_y_a_la_entidad_representada() {
        let c = certificado();
        assert!(c.sirve_para("12345671f"));
        assert!(c.sirve_para("B-12345674"));
        assert!(!c.sirve_para("12345678Z"));
        assert!(!c.sirve_para("no es un nif"));
    }

    #[test]
    fn nif_de_los_atributos_del_certificado() {
        assert_eq!(nif_de_atributo("IDCES-12345671F").as_deref(), Some("12345671F"));
        assert_eq!(nif_de_atributo("VATES-B12345674").as_deref(), Some("B12345674"));
        assert_eq!(nif_de_atributo("12345671F").as_deref(), Some("12345671F"));
        assert_eq!(nif_de_atributo("IDCES-XXX"), None);
    }
}
