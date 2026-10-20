//! Códigos de barras: EAN-13, EAN-8 y Code39, con su representación en SVG para etiquetas e
//! impresión.
//!
//! Reglas de FactuCont (apéndice B de su ayuda): un código numérico de menos de 12 dígitos se
//! rellena con ceros a la izquierda y se le añade el dígito de control GS1 (`2937` →
//! `0000000029377`). **Diferencia intencionada**: con 13 dígitos FactuCont imprime sin comprobar
//! el control; Factora lo comprueba y rechaza el código si es incorrecto.
//! Code39 usa la relación ancho/estrecho 3:1, de modo que un Code39 de 4 caracteres ocupa lo
//! mismo que un EAN-13 (como indica la ayuda).

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Simbologia {
    Ean13,
    Ean8,
    Code39,
    /// La que ocupe menos entre EAN-13 y Code39 (el «Óptimo» de los formatos de FactuCont).
    Optima,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorCodigoBarras {
    #[error("el código está vacío")]
    Vacio,
    #[error("«{0}» no es numérico: no se puede representar en {1}")]
    NoNumerico(String, &'static str),
    #[error("«{0}» tiene demasiados dígitos para {1}")]
    Largo(String, &'static str),
    #[error("el dígito de control de «{0}» no es correcto (debería ser {1})")]
    Control(String, u8),
    #[error("«{0}» contiene caracteres que Code39 no admite ({1})")]
    CaracterCode39(String, String),
}

/// Dígito de control GS1 (EAN-8, EAN-13, UPC…): desde la derecha los dígitos pesan 3, 1, 3…
/// y el control completa la suma hasta la siguiente decena.
pub fn digito_control(datos: &str) -> u8 {
    let suma: u32 = datos
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 3 } else { 1 })
        .sum();
    ((10 - suma % 10) % 10) as u8
}

/// EAN de `longitud` dígitos (13 u 8) a partir de un código numérico.
fn ean(codigo: &str, longitud: usize, nombre: &'static str) -> Result<String, ErrorCodigoBarras> {
    let codigo = codigo.trim();
    if codigo.is_empty() {
        return Err(ErrorCodigoBarras::Vacio);
    }
    if !codigo.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ErrorCodigoBarras::NoNumerico(codigo.into(), nombre));
    }
    if codigo.len() > longitud {
        return Err(ErrorCodigoBarras::Largo(codigo.into(), nombre));
    }
    if codigo.len() == longitud {
        let control = digito_control(&codigo[..longitud - 1]);
        return if codigo.as_bytes()[longitud - 1] - b'0' == control {
            Ok(codigo.into())
        } else {
            Err(ErrorCodigoBarras::Control(codigo.into(), control))
        };
    }
    let datos = format!("{codigo:0>width$}", width = longitud - 1);
    Ok(format!("{datos}{}", digito_control(&datos)))
}

/// Código EAN-13 completo: rellena con ceros hasta 12 dígitos y añade el control; con 13
/// dígitos comprueba el control.
pub fn ean13(codigo: &str) -> Result<String, ErrorCodigoBarras> {
    ean(codigo, 13, "EAN-13")
}

/// Código EAN-8 completo (7 dígitos de datos + control).
pub fn ean8(codigo: &str) -> Result<String, ErrorCodigoBarras> {
    ean(codigo, 8, "EAN-8")
}

/// Juego de caracteres de Code39 en el orden de sus valores para el control módulo 43.
const CODE39_CARACTERES: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%";

/// Comprueba que el código se puede representar en Code39 (sin pasar a mayúsculas: el lector
/// devolvería otros caracteres).
pub fn code39(codigo: &str) -> Result<String, ErrorCodigoBarras> {
    if codigo.is_empty() {
        return Err(ErrorCodigoBarras::Vacio);
    }
    let mut invalidos: Vec<char> = codigo.chars().filter(|c| !CODE39_CARACTERES.contains(*c)).collect();
    if invalidos.is_empty() {
        return Ok(codigo.into());
    }
    invalidos.dedup();
    Err(ErrorCodigoBarras::CaracterCode39(codigo.into(), invalidos.into_iter().map(|c| format!("«{c}»")).collect::<Vec<_>>().join(" ")))
}

/// Carácter de control módulo 43 de Code39 (opcional en la simbología).
pub fn code39_control(codigo: &str) -> Result<char, ErrorCodigoBarras> {
    let codigo = code39(codigo)?;
    let suma: usize = codigo.chars().filter_map(|c| CODE39_CARACTERES.find(c)).sum();
    Ok(CODE39_CARACTERES.as_bytes()[suma % 43] as char)
}

/// Formas de buscar un artículo a partir de un código leído por el lector: tal cual y, si es un
/// EAN-13 (o un EAN-13 al que el lector quitó el cero inicial), sin ceros a la izquierda ni control.
pub fn claves_busqueda(leido: &str) -> Vec<String> {
    let leido = leido.trim();
    let mut claves = vec![leido.to_string()];
    let completo = match leido.len() {
        12 => format!("0{leido}"),
        _ => leido.to_string(),
    };
    if completo.len() == 13 && ean13(&completo).is_ok() {
        let sin_ceros = completo[..12].trim_start_matches('0');
        if !sin_ceros.is_empty() && !claves.iter().any(|c| c == sin_ceros) {
            claves.push(sin_ceros.to_string());
        }
    }
    claves
}

// --- Patrones de barras -------------------------------------------------------------------------

const EAN_L: [&str; 10] =
    ["0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011", "0110111", "0001011"];
const EAN_G: [&str; 10] =
    ["0100111", "0110011", "0011011", "0100001", "0011101", "0111001", "0000101", "0010001", "0001001", "0010111"];
const EAN_R: [&str; 10] =
    ["1110010", "1100110", "1101100", "1000010", "1011100", "1001110", "1010000", "1000100", "1001000", "1110100"];
/// Paridad (L/G) de los dígitos 2 a 7 según el primer dígito del EAN-13.
const EAN13_PARIDAD: [&str; 10] =
    ["LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG", "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL", "LGGLGL"];

/// Nueve elementos (barra, espacio, barra…) de cada carácter Code39; `1` = ancho.
const CODE39_PATRONES: [&str; 44] = [
    "000110100", "100100001", "001100001", "101100000", "000110001", "100110000", "001110000", "000100101",
    "100100100", "001100100", "100001001", "001001001", "101001000", "000011001", "100011000", "001011000",
    "000001101", "100001100", "001001100", "000011100", "100000011", "001000011", "101000010", "000010011",
    "100010010", "001010010", "000000111", "100000110", "001000110", "000010110", "110000001", "011000001",
    "111000000", "010010001", "110010000", "011010000", "010000101", "110000100", "011000100", "010101000",
    "010100010", "010001010", "000101010", "010010100",
];
const CODE39_ANCHO: usize = 3;

fn bits(patron: &str) -> impl Iterator<Item = bool> + '_ {
    patron.bytes().map(|b| b == b'1')
}

fn digito(b: u8) -> usize {
    usize::from(b - b'0')
}

fn modulos_ean13(codigo: &str) -> Vec<bool> {
    let d = codigo.as_bytes();
    let paridad = EAN13_PARIDAD[digito(d[0])].as_bytes();
    let mut m: Vec<bool> = bits("101").collect();
    for (i, &b) in d[1..7].iter().enumerate() {
        let tabla = if paridad[i] == b'L' { &EAN_L } else { &EAN_G };
        m.extend(bits(tabla[digito(b)]));
    }
    m.extend(bits("01010"));
    for &b in &d[7..] {
        m.extend(bits(EAN_R[digito(b)]));
    }
    m.extend(bits("101"));
    m
}

fn modulos_ean8(codigo: &str) -> Vec<bool> {
    let d = codigo.as_bytes();
    let mut m: Vec<bool> = bits("101").collect();
    d[..4].iter().for_each(|&b| m.extend(bits(EAN_L[digito(b)])));
    m.extend(bits("01010"));
    d[4..].iter().for_each(|&b| m.extend(bits(EAN_R[digito(b)])));
    m.extend(bits("101"));
    m
}

fn modulos_code39(codigo: &str) -> Vec<bool> {
    let mut m = Vec::new();
    let caracteres = std::iter::once('*').chain(codigo.chars()).chain(std::iter::once('*'));
    for (n, c) in caracteres.enumerate() {
        if n > 0 {
            m.push(false); // separación estrecha entre caracteres
        }
        let indice = CODE39_CARACTERES.find(c).unwrap_or(CODE39_PATRONES.len() - 1);
        for (i, ancho) in bits(CODE39_PATRONES[indice]).enumerate() {
            let barra = i % 2 == 0;
            m.extend(std::iter::repeat_n(barra, if ancho { CODE39_ANCHO } else { 1 }));
        }
    }
    m
}

/// Código ya normalizado y sus módulos (`true` = barra), sin zonas de silencio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Barras {
    pub simbologia: Simbologia,
    pub codigo: String,
    pub modulos: Vec<bool>,
}

/// Normaliza el código para la simbología y calcula sus barras. `Optima` elige EAN-13 si el
/// código es numérico y no ocupa más que en Code39.
pub fn barras(simbologia: Simbologia, codigo: &str) -> Result<Barras, ErrorCodigoBarras> {
    let (simbologia, codigo, modulos) = match simbologia {
        Simbologia::Ean13 => {
            let c = ean13(codigo)?;
            (simbologia, c.clone(), modulos_ean13(&c))
        }
        Simbologia::Ean8 => {
            let c = ean8(codigo)?;
            (simbologia, c.clone(), modulos_ean8(&c))
        }
        Simbologia::Code39 => {
            let c = code39(codigo)?;
            (simbologia, c.clone(), modulos_code39(&c))
        }
        Simbologia::Optima => {
            let en_code39 = barras(Simbologia::Code39, codigo);
            return match (barras(Simbologia::Ean13, codigo), en_code39) {
                (Ok(e), Ok(c)) if c.modulos.len() < e.modulos.len() => Ok(c),
                (Ok(e), _) => Ok(e),
                (Err(_), Ok(c)) => Ok(c),
                (Err(e), Err(_)) => Err(e),
            };
        }
    };
    Ok(Barras { simbologia, codigo, modulos })
}

/// Opciones de dibujo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesSvg {
    /// Ancho del módulo (barra más estrecha) en mm; 0,33 mm es el tamaño nominal de EAN.
    pub modulo_mm: f64,
    /// Alto de las barras en mm.
    pub alto_mm: f64,
    /// Escribir el código legible bajo las barras.
    pub texto: bool,
}

impl Default for OpcionesSvg {
    fn default() -> Self {
        Self { modulo_mm: 0.33, alto_mm: 15.0, texto: true }
    }
}

/// Dibujo SVG del código. Las coordenadas están en módulos y el tamaño final en mm, para que
/// las barras conserven su proporción exacta en cualquier impresora.
pub fn svg(simbologia: Simbologia, codigo: &str, opciones: &OpcionesSvg) -> Result<String, ErrorCodigoBarras> {
    let barras = barras(simbologia, codigo)?;
    let silencio = match barras.simbologia {
        Simbologia::Ean13 => (11, 7),
        Simbologia::Ean8 => (7, 7),
        _ => (10, 10),
    };
    let modulo = if opciones.modulo_mm > 0.0 { opciones.modulo_mm } else { OpcionesSvg::default().modulo_mm };
    let alto = (if opciones.alto_mm > 0.0 { opciones.alto_mm } else { OpcionesSvg::default().alto_mm }) / modulo;
    let texto = if opciones.texto { 9.0 } else { 0.0 };
    let ancho = (silencio.0 + barras.modulos.len() + silencio.1) as f64;
    let total_alto = alto + texto;

    let mut rects = String::new();
    let mut i = 0;
    while i < barras.modulos.len() {
        if barras.modulos[i] {
            let inicio = i;
            while i < barras.modulos.len() && barras.modulos[i] {
                i += 1;
            }
            rects.push_str(&format!(r#"<rect x="{}" y="0" width="{}" height="{}"/>"#, silencio.0 + inicio, i - inicio, num(alto)));
        } else {
            i += 1;
        }
    }
    let leyenda = if opciones.texto {
        format!(
            r#"<text x="{}" y="{}" font-family="monospace" font-size="8" text-anchor="middle">{}</text>"#,
            num(ancho / 2.0),
            num(total_alto - 1.0),
            escapar(&barras.codigo)
        )
    } else {
        String::new()
    };
    Ok(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}mm" height="{}mm" viewBox="0 0 {} {}" shape-rendering="crispEdges"><rect width="100%" height="100%" fill="#fff"/><g fill="#000">{rects}{leyenda}</g></svg>"##,
        num(ancho * modulo),
        num(total_alto * modulo),
        num(ancho),
        num(total_alto),
    ))
}

/// Número con hasta 3 decimales y sin ceros sobrantes.
fn num(valor: f64) -> String {
    let texto = format!("{valor:.3}");
    texto.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn escapar(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ean13_del_ejemplo_de_la_ayuda() {
        assert_eq!(ean13("2937"), Ok("0000000029377".into()));
        assert_eq!(digito_control("000000002937"), 7);
    }

    #[test]
    fn ean13_completa_o_comprueba_el_control() {
        assert_eq!(ean13("400638133393"), Ok("4006381333931".into()));
        assert_eq!(ean13("4006381333931"), Ok("4006381333931".into()));
        assert_eq!(ean13("4006381333932"), Err(ErrorCodigoBarras::Control("4006381333932".into(), 1)));
        assert!(matches!(ean13("12A4"), Err(ErrorCodigoBarras::NoNumerico(..))));
        assert!(matches!(ean13("12345678901234"), Err(ErrorCodigoBarras::Largo(..))));
        assert_eq!(ean13(" "), Err(ErrorCodigoBarras::Vacio));
    }

    #[test]
    fn ean8() {
        assert_eq!(super::ean8("9638507"), Ok("96385074".into()));
        assert_eq!(super::ean8("96385074"), Ok("96385074".into()));
        assert!(super::ean8("96385075").is_err());
        assert_eq!(super::ean8("1"), Ok("00000017".into()));
    }

    #[test]
    fn code39_juego_reducido() {
        assert_eq!(code39("ABC-12 ./+$%"), Ok("ABC-12 ./+$%".into()));
        assert_eq!(code39("ab#1"), Err(ErrorCodigoBarras::CaracterCode39("ab#1".into(), "«a» «b» «#»".into())));
        assert_eq!(code39_control("CODE39"), Ok('W'));
    }

    #[test]
    fn modulos_de_ean13_y_ean8() {
        let b = barras(Simbologia::Ean13, "4006381333931").unwrap();
        assert_eq!(b.modulos.len(), 95);
        let texto: String = b.modulos.iter().map(|&m| if m { '1' } else { '0' }).collect();
        // Guarda inicial, «0» con paridad L, «0» con G y «6» con L (primer dígito 4 = LGLLGG).
        assert!(texto.starts_with("101000110101001110101111"));
        assert!(texto.ends_with("101"));
        assert_eq!(&texto[45..50], "01010");
        assert_eq!(barras(Simbologia::Ean8, "9638507").unwrap().modulos.len(), 67);
    }

    #[test]
    fn code39_de_4_caracteres_ocupa_como_un_ean13() {
        let c = barras(Simbologia::Code39, "AB12").unwrap();
        assert_eq!(c.modulos.len(), 6 * 16 - 1);
        assert_eq!(barras(Simbologia::Optima, "AB12").unwrap().simbologia, Simbologia::Code39);
        assert_eq!(barras(Simbologia::Optima, "123").unwrap().simbologia, Simbologia::Code39);
        assert_eq!(barras(Simbologia::Optima, "12345").unwrap().simbologia, Simbologia::Ean13);
        assert!(barras(Simbologia::Optima, "a#").is_err());
    }

    #[test]
    fn svg_con_tamano_en_mm_y_texto() {
        let s = svg(Simbologia::Ean13, "2937", &OpcionesSvg::default()).unwrap();
        assert!(s.starts_with("<svg"));
        assert!(s.contains(r#"width="37.29mm""#), "{s}");
        assert!(s.contains("0000000029377</text>"));
        assert!(!svg(Simbologia::Code39, "X", &OpcionesSvg { texto: false, ..Default::default() }).unwrap().contains("<text"));
        assert!(svg(Simbologia::Code39, "<a>", &OpcionesSvg::default()).is_err());
    }

    #[test]
    fn claves_para_el_lector() {
        assert_eq!(claves_busqueda("0000000029377"), ["0000000029377", "2937"]);
        assert_eq!(claves_busqueda("000000029377"), ["000000029377", "2937"], "lector que omite el cero inicial");
        assert_eq!(claves_busqueda("ABC"), ["ABC"]);
    }
}
