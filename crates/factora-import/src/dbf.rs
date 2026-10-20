//! Lector (y escritor, para pruebas y muestras) de ficheros dBase III/IV como los de FactuCont.
//!
//! Formato: cabecera de 32 bytes (versión, nº de registros, longitud de cabecera y de registro),
//! descriptores de campo de 32 bytes terminados en `0x0D` y registros de longitud fija cuyo primer
//! byte es `' '` o `'*'` (borrado lógico). El texto está en Windows-1252.
//! Se ignoran los índices (`.mdx`): el importador recorre los registros en orden físico.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use chrono::NaiveDate;
use rust_decimal::Decimal;

/// Error de formato de un fichero DBF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorDbf(pub String);

impl fmt::Display for ErrorDbf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ErrorDbf {}

/// Descriptor de un campo: nombre, tipo (`C` texto, `N`/`F` número, `D` fecha, `L` lógico),
/// longitud y decimales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Campo {
    pub nombre: String,
    pub tipo: char,
    pub longitud: u8,
    pub decimales: u8,
}

impl Campo {
    pub fn c(nombre: &str, longitud: u8) -> Self {
        Self { nombre: nombre.into(), tipo: 'C', longitud, decimales: 0 }
    }
    pub fn n(nombre: &str, longitud: u8, decimales: u8) -> Self {
        Self { nombre: nombre.into(), tipo: 'N', longitud, decimales }
    }
    pub fn f(nombre: &str, longitud: u8, decimales: u8) -> Self {
        Self { nombre: nombre.into(), tipo: 'F', longitud, decimales }
    }
    pub fn d(nombre: &str) -> Self {
        Self { nombre: nombre.into(), tipo: 'D', longitud: 8, decimales: 0 }
    }
    pub fn l(nombre: &str) -> Self {
        Self { nombre: nombre.into(), tipo: 'L', longitud: 1, decimales: 0 }
    }
}

/// Tabla leída: campos y registros (incluidos los borrados, marcados).
#[derive(Debug, Clone, Default)]
pub struct Tabla {
    pub campos: Vec<Campo>,
    indice: HashMap<String, usize>,
    registros: Vec<(bool, Vec<String>)>,
}

impl Tabla {
    /// Tabla en memoria (pruebas): cada registro es (borrado, valores en el orden de `campos`).
    pub fn nueva(campos: Vec<Campo>, registros: Vec<(bool, Vec<String>)>) -> Self {
        let indice = campos.iter().enumerate().map(|(i, c)| (c.nombre.to_uppercase(), i)).collect();
        Self { campos, indice, registros }
    }

    /// Interpreta el contenido de un fichero `.dbf`.
    pub fn leer(bytes: &[u8]) -> Result<Self, ErrorDbf> {
        if bytes.len() < 32 {
            return Err(ErrorDbf("el fichero es demasiado corto para ser un DBF".into()));
        }
        let numero = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        let cabecera = usize::from(u16::from_le_bytes([bytes[8], bytes[9]]));
        let longitud = usize::from(u16::from_le_bytes([bytes[10], bytes[11]]));
        if cabecera < 33 || cabecera > bytes.len() || longitud == 0 {
            return Err(ErrorDbf("cabecera DBF no válida".into()));
        }
        let mut campos = Vec::new();
        let mut desplazamiento = 32;
        while desplazamiento + 32 <= cabecera && bytes[desplazamiento] != 0x0D {
            let d = &bytes[desplazamiento..desplazamiento + 32];
            let fin = d[..11].iter().position(|&b| b == 0).unwrap_or(11);
            campos.push(Campo {
                nombre: decodificar(&d[..fin]).trim().to_uppercase(),
                tipo: char::from(d[11]).to_ascii_uppercase(),
                longitud: d[16],
                decimales: d[17],
            });
            desplazamiento += 32;
        }
        let suma: usize = 1 + campos.iter().map(|c| usize::from(c.longitud)).sum::<usize>();
        if suma > longitud {
            return Err(ErrorDbf(format!("los campos ocupan {suma} bytes y el registro {longitud}")));
        }
        let mut registros = Vec::with_capacity(numero);
        for n in 0..numero {
            let inicio = cabecera + n * longitud;
            let Some(registro) = bytes.get(inicio..inicio + longitud) else { break };
            if registro[0] == 0x1A {
                break;
            }
            let mut pos = 1;
            let valores = campos
                .iter()
                .map(|c| {
                    let fin = pos + usize::from(c.longitud);
                    let v = decodificar(&registro[pos..fin]);
                    pos = fin;
                    v
                })
                .collect();
            registros.push((registro[0] == b'*', valores));
        }
        Ok(Self::nueva(campos, registros))
    }

    /// Contenido de un fichero `.dbf` (dBase III, sin memos) con estos campos y registros.
    pub fn escribir(&self) -> Vec<u8> {
        let longitud: usize = 1 + self.campos.iter().map(|c| usize::from(c.longitud)).sum::<usize>();
        let cabecera = 32 + 32 * self.campos.len() + 1;
        let mut b = vec![0u8; 32];
        b[0] = 0x03;
        b[1..4].copy_from_slice(&[126, 10, 20]);
        b[4..8].copy_from_slice(&u32::try_from(self.registros.len()).unwrap_or(u32::MAX).to_le_bytes());
        b[8..10].copy_from_slice(&u16::try_from(cabecera).unwrap_or(u16::MAX).to_le_bytes());
        b[10..12].copy_from_slice(&u16::try_from(longitud).unwrap_or(u16::MAX).to_le_bytes());
        for c in &self.campos {
            let mut d = [0u8; 32];
            let nombre = codificar(&c.nombre);
            d[..nombre.len().min(10)].copy_from_slice(&nombre[..nombre.len().min(10)]);
            d[11] = c.tipo as u8;
            d[16] = c.longitud;
            d[17] = c.decimales;
            b.extend_from_slice(&d);
        }
        b.push(0x0D);
        for (borrado, valores) in &self.registros {
            b.push(if *borrado { b'*' } else { b' ' });
            for (c, v) in self.campos.iter().zip(valores.iter().map(String::as_str).chain(std::iter::repeat(""))) {
                b.extend(ajustar(c, v));
            }
        }
        b.push(0x1A);
        b
    }

    pub fn tiene(&self, campo: &str) -> bool {
        self.indice.contains_key(&campo.to_uppercase())
    }

    pub fn len(&self) -> usize {
        self.registros.len()
    }

    pub fn is_empty(&self) -> bool {
        self.registros.is_empty()
    }

    pub fn borrados(&self) -> usize {
        self.registros.iter().filter(|(b, _)| *b).count()
    }

    /// Registros vigentes (sin los de borrado lógico).
    pub fn filas(&self) -> impl Iterator<Item = Fila<'_>> {
        self.registros.iter().filter(|(b, _)| !b).map(|(_, valores)| Fila { tabla: self, valores })
    }
}

/// Registro de una tabla con acceso por nombre de campo. Un campo que no existe se lee vacío.
#[derive(Clone, Copy)]
pub struct Fila<'a> {
    tabla: &'a Tabla,
    valores: &'a [String],
}

impl Fila<'_> {
    /// Valor tal cual (con los espacios de relleno).
    pub fn crudo(&self, campo: &str) -> &str {
        self.tabla.indice.get(&campo.to_uppercase()).and_then(|&i| self.valores.get(i)).map_or("", String::as_str)
    }

    pub fn texto(&self, campo: &str) -> String {
        self.crudo(campo).trim().to_string()
    }

    /// Número; vacío o ilegible (desbordamiento `***`) = `None`.
    pub fn numero(&self, campo: &str) -> Option<Decimal> {
        let t = self.crudo(campo).trim();
        if t.is_empty() {
            return None;
        }
        Decimal::from_str(t).ok().or_else(|| Decimal::from_scientific(t).ok())
    }

    /// Número con vacío = 0.
    pub fn decimal(&self, campo: &str) -> Decimal {
        self.numero(campo).unwrap_or_default()
    }

    pub fn fecha(&self, campo: &str) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(self.crudo(campo).trim(), "%Y%m%d").ok()
    }

    pub fn logico(&self, campo: &str) -> bool {
        matches!(self.crudo(campo).trim(), "T" | "t" | "Y" | "y" | "S" | "s")
    }
}

/// Rellena o recorta un valor a la longitud del campo (números a la derecha).
fn ajustar(campo: &Campo, valor: &str) -> Vec<u8> {
    let ancho = usize::from(campo.longitud);
    let mut b = codificar(valor);
    b.truncate(ancho);
    let relleno = vec![b' '; ancho - b.len()];
    if matches!(campo.tipo, 'N' | 'F') { [relleno, b].concat() } else { [b, relleno].concat() }
}

/// Caracteres de Windows-1252 en 0x80..=0x9F (el resto coincide con Latin-1).
const CP1252_80: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž', '\u{8F}', '\u{90}', '‘', '’',
    '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}', 'ž', 'Ÿ',
];

/// Texto Windows-1252 → UTF-8.
pub fn decodificar(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9F => CP1252_80[usize::from(b - 0x80)],
            _ => char::from(b),
        })
        .collect()
}

/// UTF-8 → Windows-1252 (lo que no se puede representar pasa a `?`).
pub fn codificar(texto: &str) -> Vec<u8> {
    texto
        .chars()
        .map(|c| match u32::from(c) {
            n @ (0..=0x7F | 0xA0..=0xFF) => n as u8,
            _ => CP1252_80.iter().position(|&x| x == c).map_or(b'?', |i| 0x80 + i as u8),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    fn tabla() -> Tabla {
        Tabla::nueva(
            vec![Campo::c("NUMERO", 10), Campo::n("BASE1", 14, 2), Campo::f("PRECIO", 12, 5), Campo::d("FECHA"), Campo::l("EXENTO")],
            vec![
                (false, vec!["B  2600001".into(), "27.26".into(), "0.005".into(), "20261020".into(), "T".into()]),
                (true, vec!["   2600008".into(), "134.20".into(), "".into(), "".into(), "F".into()]),
                (false, vec!["   2600002".into(), "".into(), "*****".into(), "".into(), "".into()]),
            ],
        )
    }

    #[test]
    fn escribe_y_lee_el_mismo_contenido() {
        let bytes = tabla().escribir();
        assert_eq!(bytes[0], 0x03);
        let leida = Tabla::leer(&bytes).unwrap();
        assert_eq!(leida.campos, tabla().campos);
        assert_eq!((leida.len(), leida.borrados()), (3, 1));
        let filas: Vec<_> = leida.filas().collect();
        assert_eq!(filas.len(), 2, "los registros con '*' no se devuelven");
        assert_eq!(filas[0].crudo("numero"), "B  2600001");
        assert_eq!(filas[0].decimal("BASE1"), dec!(27.26));
        assert_eq!(filas[0].numero("PRECIO"), Some(dec!(0.005)));
        assert_eq!(filas[0].fecha("FECHA"), NaiveDate::from_ymd_opt(2026, 10, 20));
        assert!(filas[0].logico("EXENTO"));
        assert_eq!(filas[1].numero("BASE1"), None);
        assert_eq!(filas[1].numero("PRECIO"), None, "desbordamiento dBase");
        assert_eq!(filas[1].fecha("FECHA"), None);
        assert!(!filas[1].logico("EXENTO"));
        assert_eq!(filas[1].texto("NO_EXISTE"), "");
    }

    #[test]
    fn numeros_alineados_a_la_derecha_y_textos_a_la_izquierda() {
        let t = Tabla::nueva(vec![Campo::c("A", 4), Campo::n("B", 6, 2)], vec![(false, vec!["xy".into(), "1.5".into()])]);
        let bytes = t.escribir();
        let cabecera = 32 + 64 + 1;
        assert_eq!(&bytes[cabecera..cabecera + 11], b" xy     1.5");
        assert_eq!(*bytes.last().unwrap(), 0x1A);
    }

    #[test]
    fn texto_en_windows_1252() {
        let original = "Peña € «Ñandú» – Línea";
        assert_eq!(decodificar(&codificar(original)), original);
        assert_eq!(codificar("€ñ"), [0x80, 0xF1]);
        assert_eq!(codificar("日"), b"?");
        let t = Tabla::nueva(vec![Campo::c("NOMBRE", 20)], vec![(false, vec!["Ferretería Núñez".into()])]);
        let leida = Tabla::leer(&t.escribir()).unwrap();
        assert_eq!(leida.filas().next().unwrap().texto("NOMBRE"), "Ferretería Núñez");
    }

    #[test]
    fn rechaza_ficheros_que_no_son_dbf() {
        assert!(Tabla::leer(b"hola").is_err());
        let mut bytes = tabla().escribir();
        bytes[10] = 2;
        bytes[11] = 0;
        assert!(Tabla::leer(&bytes).unwrap_err().0.contains("ocupan"));
    }

    #[test]
    fn se_detiene_en_el_fin_de_fichero_o_en_registros_truncados() {
        let mut bytes = tabla().escribir();
        bytes.truncate(bytes.len() - 20);
        assert_eq!(Tabla::leer(&bytes).unwrap().len(), 2);
    }
}
