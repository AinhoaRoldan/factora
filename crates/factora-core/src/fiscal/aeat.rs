//! Piezas comunes de los ficheros de presentación de la AEAT (diseños de registro de longitud
//! fija): campos alfanuméricos en mayúsculas sin tildes, numéricos rellenos a ceros, importes con
//! signo «N» y codificación ISO-8859-1.
//!
//! Reglas tomadas de los «diseños lógicos» publicados en la Sede de la AEAT (347, 180, 190):
//! - Alfanuméricos: a la izquierda, rellenos de blancos, en mayúsculas, sin caracteres especiales
//!   y sin vocales acentuadas; la «Ñ» y la «Ç» se mantienen (ISO-8859-1: 0xD1 y 0xC7).
//! - Numéricos: a la derecha, rellenos de ceros, sin signo ni coma decimal.
//! - Importes con signo: una posición de signo («N» si es negativo, blanco si no) y el importe
//!   sin coma (parte entera y dos decimales).
//! - NIF: ajustado a la derecha, rellenando con ceros por la izquierda.

use rust_decimal::Decimal;

use crate::dinero::redondear;

/// Texto normalizado para un campo alfanumérico: mayúsculas, vocales sin tilde, solo letras,
/// cifras y blancos. Los puntos, comas y apóstrofos se quitan («S.L.» → «SL»); el resto de
/// signos pasa a blanco y los blancos repetidos se juntan (criterio de Factora: la norma solo
/// dice «sin caracteres especiales»).
pub fn normalizar(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    for c in texto.chars().flat_map(char::to_uppercase) {
        let c = match c {
            'Á' | 'À' | 'Â' | 'Ä' => 'A',
            'É' | 'È' | 'Ê' | 'Ë' => 'E',
            'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
            'Ó' | 'Ò' | 'Ô' | 'Ö' => 'O',
            'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
            '.' | ',' | '\'' | '´' | '`' | 'º' | 'ª' => continue,
            c if c.is_ascii_alphanumeric() || c == 'Ñ' || c == 'Ç' => c,
            _ => ' ',
        };
        if c == ' ' && (salida.is_empty() || salida.ends_with(' ')) {
            continue;
        }
        salida.push(c);
    }
    salida.trim_end().to_string()
}

/// Campo alfanumérico de `longitud` posiciones (se trunca si no cabe).
pub fn alfanumerico(texto: &str, longitud: usize) -> String {
    let mut campo: String = normalizar(texto).chars().take(longitud).collect();
    let largo = campo.chars().count();
    campo.extend(std::iter::repeat_n(' ', longitud - largo));
    campo
}

/// Campo numérico entero de `longitud` posiciones, relleno de ceros (los negativos cuentan como 0).
pub fn numerico(valor: u64, longitud: usize) -> String {
    let texto = valor.to_string();
    if texto.len() > longitud { "9".repeat(longitud) } else { format!("{texto:0>longitud$}") }
}

/// Solo las cifras de un texto, a la derecha y rellenas de ceros (teléfonos, códigos).
pub fn cifras(texto: &str, longitud: usize) -> String {
    let solo: String = texto.chars().filter(char::is_ascii_digit).collect();
    let recorte = &solo[solo.len().saturating_sub(longitud)..];
    format!("{recorte:0>longitud$}")
}

/// Importe sin signo ni coma: `longitud` posiciones con las dos últimas para los céntimos.
/// Se usa el valor absoluto (el signo va en su propio campo).
pub fn importe(valor: Decimal, longitud: usize) -> String {
    let centimos = (redondear(valor).abs() * Decimal::ONE_HUNDRED).trunc();
    let texto = centimos.to_string();
    if texto.len() > longitud { "9".repeat(longitud) } else { format!("{texto:0>longitud$}") }
}

/// Signo de un importe: «N» si es negativo, blanco si no.
pub fn signo(valor: Decimal) -> &'static str {
    if redondear(valor) < Decimal::ZERO { "N" } else { " " }
}

/// Signo seguido del importe (`longitud` incluye la posición del signo).
pub fn importe_con_signo(valor: Decimal, longitud: usize) -> String {
    format!("{}{}", signo(valor), importe(valor, longitud - 1))
}

/// Importe del formato del 390 y del 303 («N» con signo): `longitud` posiciones a ceros por la
/// izquierda; si es negativo, la primera posición es «N».
pub fn importe_n(valor: Decimal, longitud: usize) -> String {
    if redondear(valor) < Decimal::ZERO { format!("N{}", importe(valor, longitud - 1)) } else { importe(valor, longitud) }
}

/// NIF de 9 posiciones ajustado a la derecha con ceros (sin espacios, guiones ni prefijo «ES»).
pub fn nif(texto: &str) -> String {
    let mut limpio: String = texto.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase();
    if limpio.len() == 11 && limpio.starts_with("ES") {
        limpio.drain(..2);
    }
    if limpio.len() > 9 {
        return limpio[..9].to_string();
    }
    format!("{limpio:0>9}")
}

/// Código de provincia (dos cifras, 01-52) de un código postal español; `None` si no lo es.
pub fn provincia_de_codigo_postal(codigo_postal: &str) -> Option<String> {
    let cp = codigo_postal.trim();
    if cp.len() != 5 || !cp.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let provincia: u8 = cp[..2].parse().ok()?;
    (1..=52).contains(&provincia).then(|| cp[..2].to_string())
}

/// Registro de longitud fija: se rellena por posiciones (numeradas desde 1, como en los diseños).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registro {
    caracteres: Vec<char>,
}

impl Registro {
    /// Registro de `longitud` blancos.
    pub fn new(longitud: usize) -> Self {
        Self { caracteres: vec![' '; longitud] }
    }

    /// Escribe `valor` desde la posición `posicion` (1 = primera).
    ///
    /// # Panics
    /// Si el valor se sale del registro (error de programación del diseño).
    pub fn poner(&mut self, posicion: usize, valor: &str) -> &mut Self {
        let inicio = posicion - 1;
        let largo = valor.chars().count();
        assert!(inicio + largo <= self.caracteres.len(), "el campo en {posicion} ({largo}) se sale del registro");
        for (i, c) in valor.chars().enumerate() {
            self.caracteres[inicio + i] = c;
        }
        self
    }

    pub fn longitud(&self) -> usize {
        self.caracteres.len()
    }

    pub fn texto(&self) -> String {
        self.caracteres.iter().collect()
    }
}

/// Campo numérico de una página de los ficheros que importan los formularios de la Sede
/// (`<T…>`): posición, longitud, si admite signo («N») y casilla (0 = sin casilla o repetida).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CampoNumerico {
    pub posicion: u16,
    pub longitud: u8,
    pub con_signo: bool,
    pub casilla: u16,
}

pub(crate) const fn c(posicion: u16, longitud: u8, con_signo: bool, casilla: u16) -> CampoNumerico {
    CampoNumerico { posicion, longitud, con_signo, casilla }
}

/// Página de uno de esos ficheros: los alfanuméricos quedan en blanco y los numéricos a cero
/// salvo que se les dé valor.
pub(crate) struct PaginaFormulario {
    /// Código de página del diseño: "01000", "02B00", "DID00"…
    pub codigo: &'static str,
    pub longitud: usize,
    pub campos: &'static [CampoNumerico],
}

impl PaginaFormulario {
    /// Registro de la página con su cabecera `<T{modelo}{codigo}>` y su cierre. Los importes (17
    /// posiciones) toman el valor que devuelva `valor`; los negativos solo caben en los campos
    /// con signo (en los demás quedan a cero). El resto de numéricos, a cero.
    pub(crate) fn registro(&self, modelo: &str, valor: impl Fn(&CampoNumerico) -> Option<Decimal>) -> Registro {
        let mut r = Registro::new(self.longitud);
        r.poner(1, &format!("<T{modelo}{}>", self.codigo));
        for campo in self.campos {
            let longitud = usize::from(campo.longitud);
            let texto = if campo.longitud == 17 {
                let v = valor(campo).unwrap_or_default();
                if campo.con_signo { importe_n(v, longitud) } else { importe(v.max(Decimal::ZERO), longitud) }
            } else {
                numerico(0, longitud)
            };
            r.poner(usize::from(campo.posicion), &texto);
        }
        r.poner(self.longitud - 11, &format!("</T{modelo}{}>", self.codigo));
        r
    }
}

/// Fichero para importar en un formulario de la Sede: cabecera `<T{modelo}0{ejercicio}{periodo}0000>`,
/// bloque `<AUX>` (versión del programa y NIF de la entidad desarrolladora en blanco: Factora no
/// es una entidad registrada), las páginas seguidas y el cierre.
pub(crate) fn fichero_formulario(modelo: &str, ejercicio: i32, periodo: &str, paginas: &[Registro]) -> String {
    let identificador = format!("{modelo}0{}{periodo}0000", numerico(u64::try_from(ejercicio).unwrap_or(0), 4));
    let mut contenido = format!("<T{identificador}><AUX>{}</AUX>", " ".repeat(300));
    contenido.extend(paginas.iter().map(Registro::texto));
    contenido.push_str(&format!("</T{identificador}>"));
    contenido
}

/// Texto en ISO-8859-1 (Latin-1). Los caracteres fuera de Latin-1 pasan a «?» (no debería haber
/// ninguno tras [`normalizar`]).
pub fn latin1(texto: &str) -> Vec<u8> {
    texto.chars().map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?')).collect()
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    #[test]
    fn alfanumericos_en_mayusculas_sin_tildes() {
        assert_eq!(normalizar("Peña Ibáñez, José-María (Comunicación) S.L."), "PEÑA IBAÑEZ JOSE MARIA COMUNICACION SL");
        assert_eq!(normalizar("  Çedilla  & Pingüino "), "ÇEDILLA PINGUINO");
        assert_eq!(alfanumerico("Ana", 6), "ANA   ");
        assert_eq!(alfanumerico("Muy largo", 3), "MUY");
        assert_eq!(alfanumerico("", 2), "  ");
    }

    #[test]
    fn numericos_e_importes() {
        assert_eq!(numerico(42, 5), "00042");
        assert_eq!(numerico(123_456, 3), "999");
        assert_eq!(cifras("+34 600-11 22 33", 9), "600112233");
        assert_eq!(cifras("", 9), "000000000");
        assert_eq!(importe(dec!(3025.5), 15), "000000000302550");
        assert_eq!(importe(dec!(-12.345), 6), "001235");
        assert_eq!(importe_con_signo(dec!(-100), 16), "N000000000010000");
        assert_eq!(importe_con_signo(dec!(100), 16), " 000000000010000");
        assert_eq!(importe_con_signo(dec!(-0.001), 4), " 000");
        assert_eq!(importe_n(dec!(1.5), 17), "00000000000000150");
        assert_eq!(importe_n(dec!(-1.5), 17), "N0000000000000150");
    }

    #[test]
    fn nif_a_la_derecha_y_provincias() {
        assert_eq!(nif("b-1234567-4"), "B12345674");
        assert_eq!(nif("ES B12345674"), "B12345674");
        assert_eq!(nif("1234567L"), "01234567L");
        assert_eq!(nif(""), "000000000");
        assert_eq!(provincia_de_codigo_postal("28001").as_deref(), Some("28"));
        assert_eq!(provincia_de_codigo_postal("07800").as_deref(), Some("07"));
        assert_eq!(provincia_de_codigo_postal("53000"), None);
        assert_eq!(provincia_de_codigo_postal("2800"), None);
    }

    #[test]
    fn registro_por_posiciones_y_latin1() {
        let mut r = Registro::new(10);
        r.poner(1, "1").poner(2, "347").poner(9, "ÑÇ");
        assert_eq!(r.texto(), "1347    ÑÇ");
        assert_eq!(r.longitud(), 10);
        assert_eq!(latin1("ÑÇA"), vec![0xD1, 0xC7, b'A']);
        assert_eq!(latin1("€"), vec![b'?']);
    }

    #[test]
    fn paginas_y_envoltura_de_formulario() {
        const CAMPOS: [CampoNumerico; 3] = [c(13, 17, true, 1), c(30, 17, false, 2), c(47, 2, false, 0)];
        let p = PaginaFormulario { codigo: "01000", longitud: 72, campos: &CAMPOS };
        let r = p.registro("999", |c| match c.casilla {
            1 => Some(dec!(-1.5)),
            2 => Some(dec!(-3)),
            _ => None,
        });
        let texto = r.texto();
        assert_eq!(texto.chars().count(), 72);
        assert!(texto.starts_with("<T99901000> N0000000000000150"));
        assert_eq!(&texto[29..49], format!("{}00 ", "0".repeat(17)), "sin signo no hay negativos; el 2.º campo, a cero");
        assert!(texto.ends_with("</T99901000>"));
        let f = fichero_formulario("999", 2026, "1T", &[r]);
        assert!(f.starts_with("<T999020261T0000><AUX>"));
        assert!(f.ends_with("</T99901000></T999020261T0000>"));
        assert_eq!(f.chars().count(), 17 + 5 + 300 + 6 + 72 + 18);
    }

    #[test]
    #[should_panic(expected = "se sale")]
    fn un_campo_fuera_del_registro_es_un_error() {
        Registro::new(3).poner(3, "AB");
    }
}
