//! Retenciones practicadas por la empresa en sus gastos: modelos 111 y 115 (trimestrales) y
//! sus resúmenes anuales 190 y 180.
//!
//! Reglas:
//! - Computan los gastos del periodo con retención distinta de cero, sean o no deducibles.
//! - El epígrafe decide el modelo (ver [`super::epigrafes`]): alquileres → 115/180; nóminas →
//!   111/190 como rendimientos del trabajo (clave A); el resto → 111/190 como actividades
//!   económicas (clave G, profesionales). Seguridad Social no lleva retención.
//! - Importe de las percepciones = base imponible del gasto (base sujeta a retención).
//! - Perceptores = NIF distintos (o nombres si el gasto no tiene NIF).

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::epigrafes::{ClaseEpigrafe, ClasificadorEpigrafes, clase_de};
use super::periodo::PeriodoFiscal;
use super::registro::Apunte;

/// Tipo de renta sobre la que se retiene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Renta {
    Trabajo,
    ActividadesEconomicas,
    Arrendamiento,
}

impl Renta {
    pub fn de(clase: ClaseEpigrafe) -> Self {
        match clase {
            ClaseEpigrafe::Trabajo => Self::Trabajo,
            ClaseEpigrafe::Arrendamiento => Self::Arrendamiento,
            ClaseEpigrafe::SeguridadSocial | ClaseEpigrafe::Otro => Self::ActividadesEconomicas,
        }
    }

    /// Clave de percepción del 190 (A: trabajo; G: actividades profesionales); vacía en el 180.
    pub fn clave(self) -> &'static str {
        match self {
            Self::Trabajo => "A",
            Self::ActividadesEconomicas => "G",
            Self::Arrendamiento => "",
        }
    }
}

/// Nº de perceptores, importe de las percepciones y retenciones de un tipo de renta.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct BloqueRetenciones {
    pub perceptores: usize,
    pub base: Decimal,
    pub retenciones: Decimal,
}

/// Retenciones de un perceptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Perceptor {
    pub nif: String,
    pub nombre: String,
    /// Código postal del último gasto (provincia del perceptor en el 180/190).
    #[serde(default)]
    pub codigo_postal: String,
    pub renta: Renta,
    /// Último % de retención aplicado (el 180 pide el último; el 190 elige la subclave con él).
    #[serde(default)]
    pub tipo_retencion: Decimal,
    /// Clave de percepción (190).
    pub clave: String,
    pub documentos: usize,
    pub base: Decimal,
    pub retenciones: Decimal,
}

/// Gastos con retención y su tipo de renta.
fn con_retencion<'a>(
    recibidas: &'a [Apunte],
    epigrafes: &'a [String],
    clasificador: &'a dyn ClasificadorEpigrafes,
) -> impl Iterator<Item = (&'a Apunte, Renta)> + 'a {
    recibidas
        .iter()
        .filter(|a| !a.retencion.is_zero())
        .map(move |a| (a, Renta::de(clase_de(clasificador, epigrafes, a.epigrafe))))
}

/// Retenciones agrupadas por perceptor y tipo de renta, ordenadas por renta y NIF.
pub fn perceptores(recibidas: &[Apunte], epigrafes: &[String], clasificador: &dyn ClasificadorEpigrafes) -> Vec<Perceptor> {
    let mut mapa: BTreeMap<(Renta, String), Perceptor> = BTreeMap::new();
    for (a, renta) in con_retencion(recibidas, epigrafes, clasificador) {
        let clave = if a.nif.is_empty() { a.tercero.to_uppercase() } else { a.nif.clone() };
        let p = mapa.entry((renta, clave)).or_insert_with(|| Perceptor {
            nif: a.nif.clone(),
            nombre: a.tercero.clone(),
            codigo_postal: String::new(),
            renta,
            tipo_retencion: Decimal::ZERO,
            clave: renta.clave().into(),
            documentos: 0,
            base: Decimal::ZERO,
            retenciones: Decimal::ZERO,
        });
        if !a.codigo_postal.trim().is_empty() {
            p.codigo_postal = a.codigo_postal.trim().to_string();
        }
        p.tipo_retencion = a.tipo_retencion;
        p.documentos += 1;
        p.base += a.base_imponible;
        p.retenciones += a.retencion;
    }
    mapa.into_values().collect()
}

fn bloque<'a>(perceptores: impl Iterator<Item = &'a Perceptor>) -> BloqueRetenciones {
    perceptores.fold(BloqueRetenciones::default(), |mut b, p| {
        b.perceptores += 1;
        b.base += p.base;
        b.retenciones += p.retenciones;
        b
    })
}

/// Modelo 111: retenciones del trabajo y de actividades económicas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Modelo111 {
    pub periodo: PeriodoFiscal,
    /// Rendimientos del trabajo (dinerarios).
    pub trabajo: BloqueRetenciones,
    /// Rendimientos de actividades económicas (dinerarios).
    pub actividades: BloqueRetenciones,
    pub total_retenciones: Decimal,
    pub a_ingresar: Decimal,
    pub perceptores: Vec<Perceptor>,
}

impl Modelo111 {
    pub fn new(periodo: PeriodoFiscal, recibidas: &[Apunte], epigrafes: &[String], clasificador: &dyn ClasificadorEpigrafes) -> Self {
        let perceptores: Vec<_> =
            perceptores(recibidas, epigrafes, clasificador).into_iter().filter(|p| p.renta != Renta::Arrendamiento).collect();
        let trabajo = bloque(perceptores.iter().filter(|p| p.renta == Renta::Trabajo));
        let actividades = bloque(perceptores.iter().filter(|p| p.renta == Renta::ActividadesEconomicas));
        let total_retenciones = trabajo.retenciones + actividades.retenciones;
        Self { periodo, trabajo, actividades, total_retenciones, a_ingresar: total_retenciones, perceptores }
    }
}

/// Modelo 115: retenciones de arrendamientos de inmuebles urbanos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Modelo115 {
    pub periodo: PeriodoFiscal,
    pub arrendamientos: BloqueRetenciones,
    pub a_ingresar: Decimal,
    pub perceptores: Vec<Perceptor>,
}

impl Modelo115 {
    pub fn new(periodo: PeriodoFiscal, recibidas: &[Apunte], epigrafes: &[String], clasificador: &dyn ClasificadorEpigrafes) -> Self {
        let perceptores: Vec<_> =
            perceptores(recibidas, epigrafes, clasificador).into_iter().filter(|p| p.renta == Renta::Arrendamiento).collect();
        let arrendamientos = bloque(perceptores.iter());
        Self { periodo, a_ingresar: arrendamientos.retenciones, arrendamientos, perceptores }
    }
}

/// Resumen anual de retenciones: 190 (de los 111) o 180 (de los 115).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenAnualRetenciones {
    pub ejercicio: i32,
    /// "180" o "190".
    pub modelo: String,
    pub perceptores: Vec<Perceptor>,
    pub total_perceptores: usize,
    pub total_base: Decimal,
    pub total_retenciones: Decimal,
    /// Retenciones de cada trimestre (deben cuadrar con los 111/115 presentados).
    pub trimestres: Vec<Decimal>,
}

impl ResumenAnualRetenciones {
    /// `recibidas_por_trimestre`: apuntes de cada uno de los cuatro trimestres.
    pub fn new(
        ejercicio: i32,
        arrendamientos: bool,
        recibidas_por_trimestre: &[Vec<Apunte>; 4],
        epigrafes: &[String],
        clasificador: &dyn ClasificadorEpigrafes,
    ) -> Self {
        let incluido = |p: &Perceptor| (p.renta == Renta::Arrendamiento) == arrendamientos;
        let todas: Vec<Apunte> = recibidas_por_trimestre.iter().flatten().cloned().collect();
        let perceptores: Vec<_> = perceptores(&todas, epigrafes, clasificador).into_iter().filter(incluido).collect();
        let trimestres = recibidas_por_trimestre
            .iter()
            .map(|t| perceptores_retenciones(t, epigrafes, clasificador, &incluido))
            .collect();
        Self {
            ejercicio,
            modelo: if arrendamientos { "180" } else { "190" }.into(),
            total_perceptores: perceptores.len(),
            total_base: perceptores.iter().map(|p| p.base).sum(),
            total_retenciones: perceptores.iter().map(|p| p.retenciones).sum(),
            perceptores,
            trimestres,
        }
    }
}

fn perceptores_retenciones(
    apuntes: &[Apunte],
    epigrafes: &[String],
    clasificador: &dyn ClasificadorEpigrafes,
    incluido: &dyn Fn(&Perceptor) -> bool,
) -> Decimal {
    perceptores(apuntes, epigrafes, clasificador).iter().filter(|p| incluido(p)).map(|p| p.retenciones).sum()
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::Condiciones;
    use crate::documento::TipoDocumento;
    use crate::empresa::EPIGRAFES_POR_DEFECTO;
    use crate::fiscal::epigrafes::ClasificadorPorNombre;
    use crate::fiscal::periodo::Periodo;
    use crate::fiscal::registro::apuntes;
    use crate::fiscal::registro::pruebas::*;

    fn epigrafes() -> Vec<String> {
        EPIGRAFES_POR_DEFECTO.iter().map(ToString::to_string).collect()
    }

    fn gasto(id: i64, nif: &str, epigrafe: usize, precio: i64, retencion: i64) -> crate::documento::Documento {
        let mut d = doc(id, TipoDocumento::Gasto, fecha(2, 1), nif, &[(precio, 21)], Condiciones { retencion: Decimal::from(retencion), ..Default::default() });
        d.datos.epigrafe = Some(epigrafe);
        d
    }

    fn recibidas() -> Vec<Apunte> {
        apuntes(&[
            gasto(1, "11111111H", 4, 1000, 19),  // alquiler
            gasto(2, "11111111H", 4, 1000, 19),  // alquiler, mismo arrendador
            gasto(3, "22222222J", 8, 500, 15),   // profesional
            gasto(4, "33333333P", 8, 300, 7),    // otro profesional
            gasto(5, "44444444A", 1, 2000, 10),  // nómina
            gasto(6, "55555555K", 0, 400, 0),    // sin retención
        ])
    }

    #[test]
    fn modelo_111_separa_trabajo_y_actividades() {
        let m = Modelo111::new(PeriodoFiscal::new(2026, Periodo::T1), &recibidas(), &epigrafes(), &ClasificadorPorNombre);
        assert_eq!(m.trabajo, BloqueRetenciones { perceptores: 1, base: dec!(2000.00), retenciones: dec!(200.00) });
        assert_eq!(m.actividades, BloqueRetenciones { perceptores: 2, base: dec!(800.00), retenciones: dec!(96.00) });
        assert_eq!(m.a_ingresar, dec!(296.00));
    }

    #[test]
    fn modelo_115_solo_alquileres() {
        let m = Modelo115::new(PeriodoFiscal::new(2026, Periodo::T1), &recibidas(), &epigrafes(), &ClasificadorPorNombre);
        assert_eq!(m.arrendamientos, BloqueRetenciones { perceptores: 1, base: dec!(2000.00), retenciones: dec!(380.00) });
        assert_eq!(m.perceptores[0].documentos, 2);
    }

    #[test]
    fn resumenes_anuales_180_y_190() {
        let trimestres = [recibidas(), vec![], apuntes(&[gasto(7, "22222222J", 8, 100, 15)]), vec![]];
        let r190 = ResumenAnualRetenciones::new(2026, false, &trimestres, &epigrafes(), &ClasificadorPorNombre);
        assert_eq!(r190.modelo, "190");
        assert_eq!(r190.total_perceptores, 3);
        assert_eq!((r190.total_base, r190.total_retenciones), (dec!(2900.00), dec!(311.00)));
        assert_eq!(r190.trimestres, [dec!(296.00), dec!(0), dec!(15.00), dec!(0)]);
        let claves: Vec<_> = r190.perceptores.iter().map(|p| (p.nif.as_str(), p.clave.as_str())).collect();
        assert_eq!(claves, [("44444444A", "A"), ("22222222J", "G"), ("33333333P", "G")]);
        let r180 = ResumenAnualRetenciones::new(2026, true, &trimestres, &epigrafes(), &ClasificadorPorNombre);
        assert_eq!((r180.total_perceptores, r180.total_retenciones), (1, dec!(380.00)));
    }
}
