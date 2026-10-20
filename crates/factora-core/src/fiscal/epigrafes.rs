//! Clasificación fiscal de los epígrafes de gasto.
//!
//! FactuCont decide a qué modelo van las retenciones de un gasto buscando palabras en el **nombre**
//! del epígrafe (nómina/sueldo/salario → trabajo; alquiler/arrendamiento → arrendamientos, también
//! en catalán, gallego y euskera). Factora hace lo mismo detrás del trait [`ClasificadorEpigrafes`],
//! de modo que un atributo explícito por epígrafe podrá sustituirlo sin tocar los modelos.

use serde::{Deserialize, Serialize};

/// Naturaleza fiscal de un epígrafe de gasto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum ClaseEpigrafe {
    /// Sueldos y salarios: sus retenciones van al 111/190 como rendimientos del trabajo (clave A).
    Trabajo,
    /// Seguridad Social a cargo de la empresa: no va al 347 ni lleva retención.
    SeguridadSocial,
    /// Alquileres de inmuebles: sus retenciones van al 115/180.
    Arrendamiento,
    /// Cualquier otro gasto: si lleva retención, rendimientos de actividades económicas en el 111/190.
    Otro,
}

pub trait ClasificadorEpigrafes: Send + Sync {
    fn clase(&self, nombre_epigrafe: &str) -> ClaseEpigrafe;
}

/// Clasificación por palabras del nombre, como FactuCont.
#[derive(Debug, Clone, Copy, Default)]
pub struct ClasificadorPorNombre;

const TRABAJO: &[&str] = &["nómina", "nomina", "nòmina", "sueldo", "salario", "salari", "soldo", "soldata", "lansari"];
const ARRENDAMIENTO: &[&str] = &["alquiler", "arrendamiento", "lloguer", "arrendament", "aluguer", "arrendamento", "alokairu", "errentamendu"];
const SEGURIDAD_SOCIAL: &[&str] = &["seguridad social", "seguretat social", "seguridade social", "gizarte segurantza"];

impl ClasificadorEpigrafes for ClasificadorPorNombre {
    fn clase(&self, nombre: &str) -> ClaseEpigrafe {
        let nombre = nombre.to_lowercase();
        let contiene = |palabras: &[&str]| palabras.iter().any(|p| nombre.contains(p));
        // Prioridad: arrendamiento, Seguridad Social y trabajo («Salarios y Seguridad Social» no es nómina).
        if contiene(ARRENDAMIENTO) {
            ClaseEpigrafe::Arrendamiento
        } else if contiene(SEGURIDAD_SOCIAL) {
            ClaseEpigrafe::SeguridadSocial
        } else if contiene(TRABAJO) {
            ClaseEpigrafe::Trabajo
        } else {
            ClaseEpigrafe::Otro
        }
    }
}

/// Clase del epígrafe en la posición `epigrafe` de la lista de la empresa (sin epígrafe: otro).
pub fn clase_de(clasificador: &dyn ClasificadorEpigrafes, epigrafes: &[String], epigrafe: Option<usize>) -> ClaseEpigrafe {
    epigrafe.and_then(|i| epigrafes.get(i)).map_or(ClaseEpigrafe::Otro, |nombre| clasificador.clase(nombre))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::empresa::EPIGRAFES_POR_DEFECTO;

    #[test]
    fn epigrafes_por_defecto() {
        let c = ClasificadorPorNombre;
        let clases: Vec<_> = EPIGRAFES_POR_DEFECTO.iter().map(|e| c.clase(e)).collect();
        assert_eq!(clases[0], ClaseEpigrafe::Otro);
        assert_eq!(clases[1], ClaseEpigrafe::Trabajo);
        assert_eq!(clases[2], ClaseEpigrafe::SeguridadSocial);
        assert_eq!(clases[4], ClaseEpigrafe::Arrendamiento);
        assert_eq!(clases[8], ClaseEpigrafe::Otro, "servicios profesionales");
    }

    #[test]
    fn palabras_y_lenguas_cooficiales() {
        let c = ClasificadorPorNombre;
        assert_eq!(c.clase("Nóminas del personal"), ClaseEpigrafe::Trabajo);
        assert_eq!(c.clase("Lloguer del local"), ClaseEpigrafe::Arrendamiento);
        assert_eq!(c.clase("Arrendamentos"), ClaseEpigrafe::Arrendamiento);
        assert_eq!(c.clase("Seguretat Social"), ClaseEpigrafe::SeguridadSocial);
        let epigrafes = vec!["Compras".to_string(), "Alquileres".to_string()];
        assert_eq!(clase_de(&c, &epigrafes, Some(1)), ClaseEpigrafe::Arrendamiento);
        assert_eq!(clase_de(&c, &epigrafes, Some(7)), ClaseEpigrafe::Otro);
        assert_eq!(clase_de(&c, &epigrafes, None), ClaseEpigrafe::Otro);
    }
}
