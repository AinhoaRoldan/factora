//! Errores de validación por campo, comunes a todas las entidades.

use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Error)]
#[error("{campo}: {mensaje}")]
pub struct ErrorCampo {
    pub campo: &'static str,
    pub mensaje: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Error)]
#[error("datos no válidos: {}", .0.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))]
pub struct ErroresValidacion(pub Vec<ErrorCampo>);

/// Acumula errores para devolverlos todos a la vez.
#[derive(Debug, Default)]
pub struct Validador(Vec<ErrorCampo>);

impl Validador {
    pub fn error(&mut self, campo: &'static str, mensaje: impl Into<String>) {
        self.0.push(ErrorCampo { campo, mensaje: mensaje.into() });
    }

    /// Añade el error si `condicion` es falsa.
    pub fn exigir(&mut self, condicion: bool, campo: &'static str, mensaje: &str) {
        if !condicion {
            self.error(campo, mensaje);
        }
    }

    pub fn obligatorio(&mut self, valor: &str, campo: &'static str) {
        self.exigir(!valor.trim().is_empty(), campo, "es obligatorio");
    }

    pub fn resultado<T>(self, valor: T) -> Result<T, ErroresValidacion> {
        if self.0.is_empty() { Ok(valor) } else { Err(ErroresValidacion(self.0)) }
    }
}

/// Quita espacios sobrantes de varios campos de texto.
pub fn recortar(campos: &mut [&mut String]) {
    for campo in campos {
        **campo = campo.trim().to_string();
    }
}

pub fn es_codigo_postal(cp: &str) -> bool {
    cp.len() == 5 && cp.bytes().all(|b| b.is_ascii_digit())
}

/// Siguiente código correlativo a partir del mayor código numérico existente, conservando su
/// longitud ("009" → "010"). Si no hay ninguno numérico, el 1 con `ancho` cifras.
pub fn siguiente_codigo_numerico<'a>(existentes: impl IntoIterator<Item = &'a str>, ancho: usize) -> String {
    existentes
        .into_iter()
        .filter(|c| !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|c| c.parse::<u64>().ok().map(|n| (n, c.len())))
        .max()
        .map_or_else(|| format!("{:0ancho$}", 1), |(n, ancho)| format!("{:0ancho$}", n + 1))
}

/// Exige un porcentaje entre 0 y 100 (descuentos, comisiones…).
pub fn porcentaje(v: &mut Validador, valor: rust_decimal::Decimal, campo: &'static str) {
    v.exigir(
        (rust_decimal::Decimal::ZERO..=rust_decimal::Decimal::ONE_HUNDRED).contains(&valor),
        campo,
        "debe estar entre 0 y 100",
    );
}

/// Valida y normaliza un NIF español (solo si el país es España y no está vacío).
pub fn nif_espanol(v: &mut Validador, nif: &mut String, pais: &str) {
    if !nif.is_empty() && pais == "ES" {
        match crate::nif::validar(nif) {
            Ok((normalizado, _)) => *nif = normalizado,
            Err(e) => v.error("nif", e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acumula_errores_en_orden() {
        let mut v = Validador::default();
        v.obligatorio("", "nombre");
        v.exigir(false, "nif", "no válido");
        v.exigir(true, "otro", "nunca");
        let errores = v.resultado(()).unwrap_err().0;
        assert_eq!(errores.iter().map(|e| e.campo).collect::<Vec<_>>(), ["nombre", "nif"]);
    }

    #[test]
    fn codigos_correlativos_con_ancho() {
        assert_eq!(siguiente_codigo_numerico(["001", "009", "AB"], 3), "010");
        assert_eq!(siguiente_codigo_numerico(Vec::<&str>::new(), 3), "001");
    }

    #[test]
    fn codigo_postal() {
        assert!(es_codigo_postal("21240"));
        assert!(!es_codigo_postal("2124"));
        assert!(!es_codigo_postal("2124A"));
    }
}
