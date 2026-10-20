//! Ficheros INI de FactuCont (`FactuCont.ini` y `Empresa.ini`), en Windows-1252.

use std::collections::HashMap;

use crate::dbf::decodificar;

/// Secciones y claves (sin distinguir mayúsculas).
#[derive(Debug, Clone, Default)]
pub struct Ini {
    secciones: HashMap<String, HashMap<String, String>>,
}

impl Ini {
    pub fn leer(bytes: &[u8]) -> Self {
        Self::desde_texto(&decodificar(bytes))
    }

    pub fn desde_texto(texto: &str) -> Self {
        let mut secciones: HashMap<String, HashMap<String, String>> = HashMap::new();
        let mut actual = String::new();
        for linea in texto.lines().map(str::trim) {
            if let Some(nombre) = linea.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                actual = nombre.trim().to_lowercase();
            } else if let Some((clave, valor)) = linea.split_once('=') {
                secciones.entry(actual.clone()).or_default().insert(clave.trim().to_lowercase(), valor.trim().to_string());
            }
        }
        Self { secciones }
    }

    pub fn valor(&self, seccion: &str, clave: &str) -> Option<&str> {
        self.secciones.get(&seccion.to_lowercase())?.get(&clave.to_lowercase()).map(String::as_str)
    }

    /// `Sí` / `No`; `None` si falta o no se reconoce.
    pub fn si_no(&self, seccion: &str, clave: &str) -> Option<bool> {
        match self.valor(seccion, clave)?.to_lowercase().as_str() {
            "sí" | "si" | "s" | "1" | "true" => Some(true),
            "no" | "n" | "0" | "false" => Some(false),
            _ => None,
        }
    }

    /// Lista con el formato `(a,"b c",d)`.
    pub fn lista(&self, seccion: &str, clave: &str) -> Vec<String> {
        self.valor(seccion, clave).map(lista).unwrap_or_default()
    }
}

/// Interpreta una lista de FactuCont: entre paréntesis, separada por comas y con comillas dobles
/// para los elementos que llevan espacios o comas.
pub fn lista(texto: &str) -> Vec<String> {
    let interior = texto.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(texto.trim());
    let mut elementos = Vec::new();
    let mut actual = String::new();
    let mut entre_comillas = false;
    for c in interior.chars() {
        match c {
            '"' => entre_comillas = !entre_comillas,
            ',' if !entre_comillas => elementos.push(std::mem::take(&mut actual)),
            _ => actual.push(c),
        }
    }
    elementos.push(actual);
    elementos.into_iter().map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dbf::codificar;

    #[test]
    fn lee_secciones_y_listas() {
        let texto = "[Funcionamiento]\r\nResumir artículos=No\r\nDescuento en líneas=Sí\r\n[Listas]\r\nFamilias=()\r\n\
                     Formas de pago=(Contado,\"30 días\",\"30/60 días\")\r\n";
        let ini = Ini::leer(&codificar(texto));
        assert_eq!(ini.si_no("funcionamiento", "Resumir artículos"), Some(false));
        assert_eq!(ini.si_no("Funcionamiento", "DESCUENTO EN LÍNEAS"), Some(true));
        assert_eq!(ini.si_no("Funcionamiento", "no existe"), None);
        assert!(ini.lista("Listas", "Familias").is_empty());
        assert_eq!(ini.lista("Listas", "Formas de pago"), ["Contado", "30 días", "30/60 días"]);
    }

    #[test]
    fn lista_con_comas_entre_comillas() {
        assert_eq!(lista("(IVA,RE,\"0\",\"0\",\"4\",\"0,5\")"), ["IVA", "RE", "0", "0", "4", "0,5"]);
        assert_eq!(lista("sin paréntesis"), ["sin paréntesis"]);
    }
}
