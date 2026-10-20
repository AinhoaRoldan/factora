//! Importes en letra (castellano), como se escriben en los recibos: «ciento veintiún euros con
//! cincuenta céntimos».
//!
//! FactuCont permite además catalán, euskera y gallego; Factora de momento solo castellano.

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use crate::dinero::redondear;

const UNIDADES: [&str; 30] = [
    "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece",
    "catorce", "quince", "dieciséis", "diecisiete", "dieciocho", "diecinueve", "veinte", "veintiuno", "veintidós",
    "veintitrés", "veinticuatro", "veinticinco", "veintiséis", "veintisiete", "veintiocho", "veintinueve",
];
const DECENAS: [&str; 10] = ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];
const CENTENAS: [&str; 10] = [
    "", "ciento", "doscientos", "trescientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos", "ochocientos",
    "novecientos",
];

/// Número de 1 a 999. Con `apocope`, «uno» final pasa a «un» (delante de un sustantivo).
fn menor_que_mil(n: u64, apocope: bool) -> String {
    debug_assert!((1..1000).contains(&n));
    let (c, resto) = (n / 100, n % 100);
    let mut partes = Vec::new();
    if c > 0 {
        partes.push(if n == 100 { "cien".to_string() } else { CENTENAS[c as usize].to_string() });
    }
    if resto > 0 {
        let texto = if resto < 30 {
            UNIDADES[resto as usize].to_string()
        } else if resto % 10 == 0 {
            DECENAS[(resto / 10) as usize].to_string()
        } else {
            format!("{} y {}", DECENAS[(resto / 10) as usize], UNIDADES[(resto % 10) as usize])
        };
        partes.push(texto);
    }
    let texto = partes.join(" ");
    if apocope {
        if let Some(raiz) = texto.strip_suffix("veintiuno") {
            return format!("{raiz}veintiún");
        }
        if let Some(raiz) = texto.strip_suffix("uno") {
            return format!("{raiz}un");
        }
    }
    texto
}

/// Número entero en letra (hasta 999.999.999.999).
pub fn numero(n: u64, apocope: bool) -> String {
    if n == 0 {
        return UNIDADES[0].into();
    }
    let (millones, miles, resto) = (n / 1_000_000, (n / 1000) % 1000, n % 1000);
    let mut partes = Vec::new();
    match millones {
        0 => {}
        1 => partes.push("un millón".to_string()),
        m => partes.push(format!("{} millones", numero(m, true))),
    }
    match miles {
        0 => {}
        1 => partes.push("mil".to_string()),
        k => partes.push(format!("{} mil", menor_que_mil(k, true))),
    }
    if resto > 0 {
        partes.push(menor_que_mil(resto, apocope));
    }
    partes.join(" ")
}

/// Importe en euros en letra, redondeado a céntimos. Los millones exactos llevan «de euros».
pub fn importe(valor: Decimal) -> String {
    let valor = redondear(valor);
    let signo = if valor.is_sign_negative() && !valor.is_zero() { "menos " } else { "" };
    let valor = valor.abs();
    let euros = valor.trunc().to_u64().unwrap_or_default();
    let centimos = ((valor - valor.trunc()) * Decimal::ONE_HUNDRED).to_u64().unwrap_or_default();
    let unidad = match euros {
        1 => "euro",
        e if e >= 1_000_000 && e % 1_000_000 == 0 => "de euros",
        _ => "euros",
    };
    let mut texto = format!("{signo}{} {unidad}", numero(euros, true));
    if centimos > 0 {
        let unidad = if centimos == 1 { "céntimo" } else { "céntimos" };
        texto = format!("{texto} con {} {unidad}", numero(centimos, true));
    }
    texto
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    #[test]
    fn numeros() {
        let casos = [
            (0, "cero"),
            (16, "dieciséis"),
            (21, "veintiuno"),
            (30, "treinta"),
            (45, "cuarenta y cinco"),
            (100, "cien"),
            (101, "ciento uno"),
            (999, "novecientos noventa y nueve"),
            (1000, "mil"),
            (1001, "mil uno"),
            (21_000, "veintiún mil"),
            (100_000, "cien mil"),
            (101_000, "ciento un mil"),
            (1_000_000, "un millón"),
            (2_500_000, "dos millones quinientos mil"),
            (21_000_021, "veintiún millones veintiuno"),
        ];
        for (n, texto) in casos {
            assert_eq!(numero(n, false), texto, "{n}");
        }
    }

    #[test]
    fn importes() {
        assert_eq!(importe(dec!(1)), "un euro");
        assert_eq!(importe(dec!(121.50)), "ciento veintiún euros con cincuenta céntimos");
        assert_eq!(importe(dec!(40.33)), "cuarenta euros con treinta y tres céntimos");
        assert_eq!(importe(dec!(0.01)), "cero euros con un céntimo");
        assert_eq!(importe(dec!(1000000)), "un millón de euros");
        assert_eq!(importe(dec!(1234.565)), "mil doscientos treinta y cuatro euros con cincuenta y siete céntimos");
        assert_eq!(importe(dec!(-3)), "menos tres euros");
    }
}
