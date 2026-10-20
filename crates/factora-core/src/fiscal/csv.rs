//! Ficheros CSV para hojas de cálculo en español: separador `;`, coma decimal, fechas
//! DD/MM/AAAA y marca BOM para que Excel reconozca el UTF-8.

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::dinero::redondear;

pub const BOM: char = '\u{feff}';

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Csv {
    pub cabecera: Vec<String>,
    pub filas: Vec<Vec<String>>,
}

impl Csv {
    pub fn new<S: Into<String>>(cabecera: impl IntoIterator<Item = S>) -> Self {
        Self { cabecera: cabecera.into_iter().map(Into::into).collect(), filas: Vec::new() }
    }

    pub fn fila(&mut self, campos: Vec<String>) {
        self.filas.push(campos);
    }

    /// Texto del fichero, con BOM y fin de línea CRLF.
    pub fn a_texto(&self) -> String {
        let mut texto = String::from(BOM);
        for fila in std::iter::once(&self.cabecera).chain(&self.filas) {
            texto.push_str(&fila.iter().map(|c| campo(c)).collect::<Vec<_>>().join(";"));
            texto.push_str("\r\n");
        }
        texto
    }
}

fn campo(texto: &str) -> String {
    if texto.contains([';', '"', '\n', '\r']) { format!("\"{}\"", texto.replace('"', "\"\"")) } else { texto.to_string() }
}

/// Importe con coma decimal y dos decimales: 1234.5 → "1234,50".
pub fn importe(d: Decimal) -> String {
    redondear(d).to_string().replace('.', ",")
}

/// Porcentaje sin ceros sobrantes: 21.00 → "21", 5.20 → "5,2".
pub fn porcentaje(d: Decimal) -> String {
    d.normalize().to_string().replace('.', ",")
}

pub fn fecha(f: NaiveDate) -> String {
    f.format("%d/%m/%Y").to_string()
}

pub fn fecha_opcional(f: Option<NaiveDate>) -> String {
    f.map(fecha).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn formato_espanol_y_comillas() {
        let mut csv = Csv::new(["Nombre", "Importe"]);
        csv.fila(vec!["Pérez; S.L.".into(), importe(dec!(1234.50))]);
        csv.fila(vec!["Dice \"hola\"".into(), importe(dec!(-3.10))]);
        assert_eq!(csv.a_texto(), "\u{feff}Nombre;Importe\r\n\"Pérez; S.L.\";1234,50\r\n\"Dice \"\"hola\"\"\";-3,10\r\n");
        assert_eq!((importe(dec!(0)), porcentaje(dec!(5.20)), porcentaje(dec!(21.00))), ("0,00".into(), "5,2".into(), "21".into()));
        assert_eq!(fecha(NaiveDate::from_ymd_opt(2026, 3, 5).unwrap()), "05/03/2026");
    }
}
