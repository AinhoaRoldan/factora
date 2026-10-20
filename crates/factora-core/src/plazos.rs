//! Formas de pago y generación de plazos de cobro.
//!
//! FactuCont interpreta "30 días" como un mes natural (20/10 → 20/11) y cuenta desde la fecha
//! del documento; Factora hace lo mismo con [`Vencimiento::Meses`] y permite además días exactos.
//! **Diferencia intencionada**: FactuCont reparte el céntimo sobrante en un plazo intermedio
//! (40,33 / 40,34 / 40,33); Factora lo asigna siempre al último (40,33 / 40,33 / 40,34).

use chrono::{Days, Months, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::dinero::redondear;

/// Momento de un vencimiento, contado desde la fecha del documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "unidad", content = "cantidad", rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Vencimiento {
    /// Días exactos.
    Dias(u32),
    /// Meses naturales; si el día no existe se usa el último del mes (31/01 + 1 → 28/02).
    Meses(u32),
}

impl Vencimiento {
    pub fn desde(self, fecha: NaiveDate) -> NaiveDate {
        match self {
            Self::Dias(n) => fecha + Days::new(u64::from(n)),
            Self::Meses(n) => fecha + Months::new(n),
        }
    }
}

/// Forma de pago: nombre visible y vencimientos de sus plazos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FormaPago {
    pub nombre: String,
    pub vencimientos: Vec<Vencimiento>,
}

impl FormaPago {
    pub fn contado() -> Self {
        Self { nombre: "Contado".into(), vencimientos: vec![Vencimiento::Dias(0)] }
    }

    /// Plazos a meses naturales, p. ej. `a_meses("30/60/90 días", &[1, 2, 3])`.
    pub fn a_meses(nombre: &str, meses: &[u32]) -> Self {
        Self { nombre: nombre.into(), vencimientos: meses.iter().copied().map(Vencimiento::Meses).collect() }
    }
}

/// Un plazo de cobro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Plazo {
    pub numero: u32,
    pub vencimiento: NaiveDate,
    pub importe: Decimal,
    pub pagado: bool,
}

/// Reparte `pendiente` en los plazos de la forma de pago, contando desde `fecha`.
/// Todos los plazos llevan el mismo importe redondeado salvo el último, que absorbe la diferencia.
/// Sin vencimientos se genera un único plazo a la fecha del documento.
pub fn generar(pendiente: Decimal, fecha: NaiveDate, forma: &FormaPago) -> Vec<Plazo> {
    let vencimientos = if forma.vencimientos.is_empty() {
        &[Vencimiento::Dias(0)][..]
    } else {
        &forma.vencimientos[..]
    };
    let n = Decimal::from(vencimientos.len());
    let cuota = redondear(pendiente / n);
    let ultimo = vencimientos.len() - 1;

    vencimientos
        .iter()
        .enumerate()
        .map(|(i, vencimiento)| Plazo {
            numero: u32::try_from(i + 1).expect("número de plazos razonable"),
            vencimiento: vencimiento.desde(fecha),
            importe: if i == ultimo { pendiente - cuota * Decimal::from(ultimo) } else { cuota },
            pagado: false,
        })
        .collect()
}

/// Recalcula los plazos conservando los pagados y repartiendo el resto en una tabla nueva.
/// La numeración continúa tras el último plazo pagado (FactuCont la reinicia y repite números).
pub fn recalcular(total: Decimal, fecha: NaiveDate, forma: &FormaPago, actuales: &[Plazo]) -> Vec<Plazo> {
    let pagados: Vec<Plazo> = actuales.iter().filter(|p| p.pagado).cloned().collect();
    let cobrado: Decimal = pagados.iter().map(|p| p.importe).sum();
    let pendiente = total - cobrado;
    let siguiente = u32::try_from(pagados.len()).expect("número de plazos razonable");

    let nuevos = if pendiente.is_zero() {
        Vec::new()
    } else {
        generar(pendiente, fecha, forma)
            .into_iter()
            .map(|p| Plazo { numero: p.numero + siguiente, ..p })
            .collect()
    };
    pagados.into_iter().chain(nuevos).collect()
}

/// Importe pendiente de cobro.
pub fn pendiente(plazos: &[Plazo]) -> Decimal {
    plazos.iter().filter(|p| !p.pagado).map(|p| p.importe).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn fecha(d: u32, m: u32, a: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    fn treinta_sesenta_noventa() -> FormaPago {
        FormaPago::a_meses("30/60/90 días", &[1, 2, 3])
    }

    #[test]
    fn reparte_con_el_sobrante_en_el_ultimo_plazo() {
        // Factura 2600007 de la demo: 121,00 € a 30/60/90 desde el 20/10/2026.
        let plazos = generar(dec!(121.00), fecha(20, 10, 2026), &treinta_sesenta_noventa());
        let importes: Vec<_> = plazos.iter().map(|p| p.importe).collect();
        let vencimientos: Vec<_> = plazos.iter().map(|p| p.vencimiento).collect();
        assert_eq!(importes, vec![dec!(40.33), dec!(40.33), dec!(40.34)]);
        assert_eq!(vencimientos, vec![fecha(20, 11, 2026), fecha(20, 12, 2026), fecha(20, 1, 2027)]);
    }

    #[test]
    fn meses_naturales_ajustan_al_fin_de_mes() {
        let plazos = generar(dec!(10), fecha(31, 1, 2027), &FormaPago::a_meses("30 días", &[1]));
        assert_eq!(plazos[0].vencimiento, fecha(28, 2, 2027));
    }

    #[test]
    fn contado_vence_en_la_fecha_del_documento() {
        let plazos = generar(dec!(121), fecha(20, 10, 2026), &FormaPago::contado());
        assert_eq!(plazos.len(), 1);
        assert_eq!(plazos[0].vencimiento, fecha(20, 10, 2026));
        assert_eq!(plazos[0].importe, dec!(121));
    }

    #[test]
    fn recalcular_conserva_pagados_y_continua_la_numeracion() {
        let mut plazos = generar(dec!(121.00), fecha(20, 10, 2026), &treinta_sesenta_noventa());
        plazos[0].pagado = true;
        let nuevos = recalcular(dec!(121.00), fecha(20, 10, 2026), &treinta_sesenta_noventa(), &plazos);
        let resumen: Vec<_> = nuevos.iter().map(|p| (p.numero, p.importe, p.pagado)).collect();
        assert_eq!(
            resumen,
            vec![
                (1, dec!(40.33), true),
                (2, dec!(26.89), false),
                (3, dec!(26.89), false),
                (4, dec!(26.89), false),
            ]
        );
        assert_eq!(pendiente(&nuevos), dec!(80.67));
    }

    #[test]
    fn recalcular_totalmente_pagado_no_genera_plazos() {
        let mut plazos = generar(dec!(50), fecha(1, 1, 2027), &FormaPago::contado());
        plazos[0].pagado = true;
        let nuevos = recalcular(dec!(50), fecha(1, 1, 2027), &FormaPago::contado(), &plazos);
        assert_eq!(nuevos.len(), 1);
        assert_eq!(pendiente(&nuevos), dec!(0));
    }
}
