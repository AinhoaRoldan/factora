//! Periodos de liquidación: trimestres naturales y año completo.

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Periodo {
    #[serde(rename = "1T")]
    T1,
    #[serde(rename = "2T")]
    T2,
    #[serde(rename = "3T")]
    T3,
    #[serde(rename = "4T")]
    T4,
    /// Ejercicio completo (resúmenes anuales, libros del año).
    #[serde(rename = "0A")]
    Anual,
}

impl Periodo {
    pub const TRIMESTRES: [Self; 4] = [Self::T1, Self::T2, Self::T3, Self::T4];

    /// Código del periodo tal como se usa en los modelos ("1T"…"4T", "0A").
    pub fn codigo(self) -> &'static str {
        match self {
            Self::T1 => "1T",
            Self::T2 => "2T",
            Self::T3 => "3T",
            Self::T4 => "4T",
            Self::Anual => "0A",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        [Self::T1, Self::T2, Self::T3, Self::T4, Self::Anual].into_iter().find(|p| p.codigo().eq_ignore_ascii_case(codigo))
    }

    /// Meses (1..=12) que abarca.
    fn meses(self) -> (u32, u32) {
        match self {
            Self::T1 => (1, 3),
            Self::T2 => (4, 6),
            Self::T3 => (7, 9),
            Self::T4 => (10, 12),
            Self::Anual => (1, 12),
        }
    }

    /// Trimestre que contiene la fecha.
    pub fn trimestre_de(fecha: NaiveDate) -> Self {
        Self::TRIMESTRES[(fecha.month0() / 3) as usize]
    }

    /// Posición del trimestre (0..=3); el anual no tiene.
    pub fn indice(self) -> Option<usize> {
        Self::TRIMESTRES.iter().position(|t| *t == self)
    }
}

/// Un periodo de un ejercicio concreto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct PeriodoFiscal {
    pub ejercicio: i32,
    pub periodo: Periodo,
}

impl PeriodoFiscal {
    pub fn new(ejercicio: i32, periodo: Periodo) -> Self {
        Self { ejercicio, periodo }
    }

    pub fn anual(ejercicio: i32) -> Self {
        Self::new(ejercicio, Periodo::Anual)
    }

    pub fn desde(&self) -> NaiveDate {
        NaiveDate::from_ymd_opt(self.ejercicio, self.periodo.meses().0, 1).expect("fecha válida")
    }

    pub fn hasta(&self) -> NaiveDate {
        let (_, ultimo) = self.periodo.meses();
        let siguiente = if ultimo == 12 {
            NaiveDate::from_ymd_opt(self.ejercicio + 1, 1, 1)
        } else {
            NaiveDate::from_ymd_opt(self.ejercicio, ultimo + 1, 1)
        };
        siguiente.and_then(|f| f.pred_opt()).expect("fecha válida")
    }

    /// 1 de enero del ejercicio (inicio de los cálculos acumulados del modelo 130).
    pub fn inicio_ejercicio(&self) -> NaiveDate {
        NaiveDate::from_ymd_opt(self.ejercicio, 1, 1).expect("fecha válida")
    }

    pub fn contiene(&self, fecha: NaiveDate) -> bool {
        (self.desde()..=self.hasta()).contains(&fecha)
    }

    /// Trimestres del mismo ejercicio anteriores a este (vacío en 1T y en el anual).
    pub fn trimestres_anteriores(&self) -> Vec<Self> {
        let n = self.periodo.indice().unwrap_or(0);
        Periodo::TRIMESTRES[..n].iter().map(|t| Self::new(self.ejercicio, *t)).collect()
    }

    /// Periodo trimestral inmediatamente anterior (el 4T del año anterior para un 1T).
    pub fn trimestre_anterior(&self) -> Option<Self> {
        match self.periodo.indice()? {
            0 => Some(Self::new(self.ejercicio - 1, Periodo::T4)),
            n => Some(Self::new(self.ejercicio, Periodo::TRIMESTRES[n - 1])),
        }
    }

    /// Último periodo del ejercicio (el único en que se puede pedir la devolución del IVA).
    pub fn es_ultimo(&self) -> bool {
        matches!(self.periodo, Periodo::T4 | Periodo::Anual)
    }

    /// "2026 · 1T", "2026 · año".
    pub fn nombre(&self) -> String {
        match self.periodo {
            Periodo::Anual => format!("{} · año", self.ejercicio),
            p => format!("{} · {}", self.ejercicio, p.codigo()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(a: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    #[test]
    fn limites_de_los_trimestres_y_del_anio() {
        let t1 = PeriodoFiscal::new(2024, Periodo::T1);
        assert_eq!((t1.desde(), t1.hasta()), (f(2024, 1, 1), f(2024, 3, 31)));
        let t4 = PeriodoFiscal::new(2026, Periodo::T4);
        assert_eq!((t4.desde(), t4.hasta()), (f(2026, 10, 1), f(2026, 12, 31)));
        let anio = PeriodoFiscal::anual(2026);
        assert_eq!((anio.desde(), anio.hasta()), (f(2026, 1, 1), f(2026, 12, 31)));
        assert!(t1.contiene(f(2024, 2, 29)) && !t1.contiene(f(2024, 4, 1)));
    }

    #[test]
    fn trimestre_de_una_fecha_y_anteriores() {
        assert_eq!(Periodo::trimestre_de(f(2026, 6, 30)), Periodo::T2);
        assert_eq!(Periodo::trimestre_de(f(2026, 7, 1)), Periodo::T3);
        let t3 = PeriodoFiscal::new(2026, Periodo::T3);
        assert_eq!(t3.trimestres_anteriores().iter().map(|p| p.periodo).collect::<Vec<_>>(), [Periodo::T1, Periodo::T2]);
        assert!(PeriodoFiscal::anual(2026).trimestres_anteriores().is_empty());
        assert_eq!(PeriodoFiscal::new(2026, Periodo::T1).trimestre_anterior(), Some(PeriodoFiscal::new(2025, Periodo::T4)));
        assert_eq!(t3.trimestre_anterior(), Some(PeriodoFiscal::new(2026, Periodo::T2)));
        assert_eq!(PeriodoFiscal::anual(2026).trimestre_anterior(), None);
    }

    #[test]
    fn codigos_y_json() {
        assert_eq!(Periodo::desde_codigo("3t"), Some(Periodo::T3));
        assert_eq!(serde_json::to_string(&Periodo::Anual).unwrap(), "\"0A\"");
        let p: PeriodoFiscal = serde_json::from_str(r#"{"ejercicio": 2026, "periodo": "2T"}"#).unwrap();
        assert_eq!(p.nombre(), "2026 · 2T");
    }
}
