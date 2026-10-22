//! Copias de seguridad programadas de todas las empresas: cuándo toca hacerlas y cuáles se
//! podan. Reglas puras; hacerlas y borrar las antiguas es cosa de la capa de aplicación.
//!
//! Nunca se poda una copia hecha a mano ni la de archivar un ejercicio: solo las marcadas como
//! programadas, y cada empresa conserva sus `conservar` más recientes.

use std::collections::BTreeMap;

use chrono::{Duration, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};

use crate::validacion::{ErroresValidacion, Validador};

/// Cada cuánto se hace la copia automática.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum FrecuenciaCopia {
    /// Una vez cada día natural.
    #[default]
    Diaria,
    /// Una vez cada siete días.
    Semanal,
}

/// Ajuste global (no es de una empresa) de las copias automáticas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct AjustesCopias {
    pub activadas: bool,
    pub frecuencia: FrecuenciaCopia,
    /// No se hace antes de esta hora del día (0 a 23), para no copiar en plena jornada.
    pub hora: u32,
    /// Copias programadas que se conservan de cada empresa (las más recientes).
    pub conservar: u32,
    /// Última vez que se hicieron (lo anota el programa).
    pub ultima: Option<NaiveDateTime>,
    /// Empresas copiadas bien y con error en la última vez.
    pub ultima_correctas: u32,
    pub ultima_fallidas: u32,
}

impl Default for AjustesCopias {
    fn default() -> Self {
        Self {
            activadas: false,
            frecuencia: FrecuenciaCopia::Diaria,
            hora: 0,
            conservar: 7,
            ultima: None,
            ultima_correctas: 0,
            ultima_fallidas: 0,
        }
    }
}

/// Máximo de copias programadas que se pueden conservar por empresa.
pub const MAXIMO_CONSERVAR: u32 = 365;

impl AjustesCopias {
    pub fn validar(self) -> Result<Self, ErroresValidacion> {
        let mut v = Validador::default();
        v.exigir(self.hora <= 23, "hora", "debe estar entre 0 y 23");
        v.exigir((1..=MAXIMO_CONSERVAR).contains(&self.conservar), "conservar", "debe estar entre 1 y 365");
        v.resultado(self)
    }

    /// ¿Toca hacer la copia programada ahora? Sí si está activada, ya es la hora y ha pasado el
    /// periodo desde la última (o no se ha hecho nunca).
    pub fn toca(&self, ahora: NaiveDateTime) -> bool {
        if !self.activadas || ahora.hour() < self.hora {
            return false;
        }
        match self.ultima {
            None => true,
            Some(ultima) => {
                let dias = match self.frecuencia {
                    FrecuenciaCopia::Diaria => 1,
                    FrecuenciaCopia::Semanal => 7,
                };
                ahora.date() - ultima.date() >= Duration::days(dias)
            }
        }
    }
}

/// Lo que se sabe de una copia para decidir si se poda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopiaPodable {
    pub ruta: String,
    pub empresa: String,
    pub creada: NaiveDateTime,
    pub programada: bool,
}

/// Rutas de las copias programadas que sobran: de cada empresa se conservan las `conservar` más
/// recientes y se devuelven las demás. Las que no son programadas no se tocan nunca.
pub fn a_podar(copias: &[CopiaPodable], conservar: u32) -> Vec<String> {
    let mut por_empresa: BTreeMap<&str, Vec<&CopiaPodable>> = BTreeMap::new();
    for c in copias.iter().filter(|c| c.programada) {
        por_empresa.entry(c.empresa.as_str()).or_default().push(c);
    }
    let mut sobran = Vec::new();
    for (_, mut copias) in por_empresa {
        // A igual hora, la de nombre más largo es posterior (`…-2.factora` tras `….factora`).
        copias.sort_by(|a, b| b.creada.cmp(&a.creada).then_with(|| (b.ruta.len(), &b.ruta).cmp(&(a.ruta.len(), &a.ruta))));
        sobran.extend(copias.into_iter().skip(conservar as usize).map(|c| c.ruta.clone()));
    }
    sobran
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn momento(dia: u32, hora: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 10, dia).unwrap().and_hms_opt(hora, 0, 0).unwrap()
    }

    fn activadas(frecuencia: FrecuenciaCopia, ultima: Option<NaiveDateTime>) -> AjustesCopias {
        AjustesCopias { activadas: true, frecuencia, ultima, ..Default::default() }
    }

    #[test]
    fn no_toca_si_esta_desactivada_ni_antes_de_la_hora() {
        assert!(!AjustesCopias::default().toca(momento(20, 12)));
        let tarde = AjustesCopias { hora: 14, ..activadas(FrecuenciaCopia::Diaria, None) };
        assert!(!tarde.toca(momento(20, 13)));
        assert!(tarde.toca(momento(20, 14)));
    }

    #[test]
    fn la_diaria_toca_una_vez_por_dia_natural() {
        let a = activadas(FrecuenciaCopia::Diaria, Some(momento(20, 23)));
        assert!(!a.toca(momento(20, 23)), "mismo día");
        assert!(a.toca(momento(21, 0)), "día siguiente, aunque pasen pocas horas");
    }

    #[test]
    fn la_semanal_espera_siete_dias() {
        let a = activadas(FrecuenciaCopia::Semanal, Some(momento(10, 9)));
        assert!(!a.toca(momento(16, 23)));
        assert!(a.toca(momento(17, 0)));
    }

    #[test]
    fn valida_hora_y_cuantas_conservar() {
        assert!(AjustesCopias::default().validar().is_ok());
        assert!(AjustesCopias { hora: 24, ..Default::default() }.validar().is_err());
        assert!(AjustesCopias { conservar: 0, ..Default::default() }.validar().is_err());
        assert!(AjustesCopias { conservar: 366, ..Default::default() }.validar().is_err());
    }

    fn copia(ruta: &str, empresa: &str, dia: u32, programada: bool) -> CopiaPodable {
        CopiaPodable { ruta: ruta.into(), empresa: empresa.into(), creada: momento(dia, 3), programada }
    }

    #[test]
    fn poda_solo_las_programadas_antiguas_de_cada_empresa() {
        let copias = [
            copia("a1", "00001", 1, true),
            copia("a2", "00001", 2, true),
            copia("a3", "00001", 3, true),
            copia("a-manual", "00001", 1, false),
            copia("b1", "00002", 1, true),
            copia("b2", "00002", 2, true),
        ];
        assert_eq!(a_podar(&copias, 2), ["a1"]);
        assert_eq!(a_podar(&copias, 1), ["a2", "a1", "b1"]);
        assert!(a_podar(&copias, 7).is_empty());
    }
}
