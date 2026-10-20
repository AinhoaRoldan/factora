//! Importes monetarios y porcentajes.
//!
//! Todo el cálculo se hace con [`Decimal`] (nunca `f64`): FactuCont redondea 29,985 a 29,99,
//! cosa que en coma flotante binaria daría 29,98.

use rust_decimal::{Decimal, RoundingStrategy};

/// Decimales de un importe en euros.
pub const DECIMALES_IMPORTE: u32 = 2;

/// Redondea un importe a céntimos, con los medios alejándose de cero (0,005 → 0,01).
/// El resultado siempre tiene dos decimales (121 → 121,00) para mostrarlo y guardarlo igual.
pub fn redondear(importe: Decimal) -> Decimal {
    let mut redondeado = importe.round_dp_with_strategy(DECIMALES_IMPORTE, RoundingStrategy::MidpointAwayFromZero);
    redondeado.rescale(DECIMALES_IMPORTE);
    redondeado
}

/// Aplica un porcentaje sobre un importe sin redondear: `importe × pct / 100`.
pub fn porcentaje(importe: Decimal, pct: Decimal) -> Decimal {
    importe * pct / Decimal::ONE_HUNDRED
}

/// Importe tras aplicar un descuento porcentual, sin redondear: `importe × (1 − pct / 100)`.
pub fn con_descuento(importe: Decimal, pct: Decimal) -> Decimal {
    importe - porcentaje(importe, pct)
}

/// Formato español con separador de miles y coma decimal: 1234.5 → "1.234,50".
/// Respeta los decimales del valor (los importes redondeados llevan siempre dos).
pub fn formato_es(valor: Decimal) -> String {
    let texto = valor.abs().to_string();
    let (entera, decimal) = texto.split_once('.').unwrap_or((&texto, ""));
    let mut miles = String::with_capacity(entera.len() + entera.len() / 3);
    for (i, c) in entera.chars().enumerate() {
        if i > 0 && (entera.len() - i) % 3 == 0 {
            miles.push('.');
        }
        miles.push(c);
    }
    let signo = if valor.is_sign_negative() && !valor.is_zero() { "-" } else { "" };
    if decimal.is_empty() { format!("{signo}{miles}") } else { format!("{signo}{miles},{decimal}") }
}

/// Importe en euros con formato español: "1.234,50 €".
pub fn euros(valor: Decimal) -> String {
    format!("{} €", formato_es(redondear(valor)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn redondea_medios_hacia_arriba() {
        assert_eq!(redondear(dec!(0.005)), dec!(0.01));
        assert_eq!(redondear(dec!(29.985)), dec!(29.99));
        assert_eq!(redondear(dec!(0.0049)), dec!(0.00));
    }

    #[test]
    fn siempre_dos_decimales() {
        assert_eq!(redondear(dec!(-121)).to_string(), "-121.00");
        assert_eq!(redondear(dec!(4.5)).to_string(), "4.50");
    }

    #[test]
    fn redondea_negativos_alejandose_de_cero() {
        assert_eq!(redondear(dec!(-0.005)), dec!(-0.01));
    }

    #[test]
    fn formato_espanol() {
        assert_eq!(formato_es(dec!(1234.5)), "1.234,5");
        assert_eq!(euros(dec!(1234.5)), "1.234,50 €");
        assert_eq!(euros(dec!(-121)), "-121,00 €");
        assert_eq!(formato_es(dec!(1000000)), "1.000.000");
        assert_eq!(formato_es(dec!(0.155)), "0,155");
        assert_eq!(euros(dec!(0)), "0,00 €");
    }

    #[test]
    fn descuento_porcentual() {
        assert_eq!(con_descuento(dec!(30.999), dec!(7.5)), dec!(28.674075));
    }
}
