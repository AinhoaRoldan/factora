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
    fn codigo_postal() {
        assert!(es_codigo_postal("21240"));
        assert!(!es_codigo_postal("2124"));
        assert!(!es_codigo_postal("2124A"));
    }
}
