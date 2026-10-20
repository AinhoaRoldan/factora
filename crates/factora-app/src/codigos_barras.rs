//! Códigos de barras: normalización y dibujo (no dependen de la empresa abierta).

use factora_core::codigo_barras::{self, OpcionesSvg, Simbologia};
use factora_core::validacion::ErrorCampo;
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;

/// Código listo para imprimir en una simbología.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CodigoBarras {
    /// Simbología elegida (con `optima`, la que ocupa menos).
    pub simbologia: Simbologia,
    /// Código completo (EAN con su dígito de control).
    pub codigo: String,
    /// Anchura en módulos, sin zonas de silencio.
    pub modulos: usize,
    /// Carácter de control módulo 43 (solo Code39; opcional al imprimir).
    pub control_code39: Option<char>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ServicioCodigosBarras;

impl ServicioCodigosBarras {
    pub fn normalizar(&self, simbologia: Simbologia, codigo: &str) -> Result<CodigoBarras, ErrorApp> {
        let barras = codigo_barras::barras(simbologia, codigo).map_err(error)?;
        let control_code39 = match barras.simbologia {
            Simbologia::Code39 => codigo_barras::code39_control(&barras.codigo).ok(),
            _ => None,
        };
        Ok(CodigoBarras { simbologia: barras.simbologia, modulos: barras.modulos.len(), codigo: barras.codigo, control_code39 })
    }

    pub fn svg(&self, simbologia: Simbologia, codigo: &str, opciones: &OpcionesSvg) -> Result<String, ErrorApp> {
        codigo_barras::svg(simbologia, codigo, opciones).map_err(error)
    }
}

fn error(e: codigo_barras::ErrorCodigoBarras) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![ErrorCampo { campo: "codigo", mensaje: e.to_string() }] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_y_traduce_errores() {
        let s = ServicioCodigosBarras;
        let c = s.normalizar(Simbologia::Ean13, "2937").unwrap();
        assert_eq!((c.codigo.as_str(), c.modulos, c.control_code39), ("0000000029377", 95, None));
        assert_eq!(s.normalizar(Simbologia::Code39, "CODE39").unwrap().control_code39, Some('W'));
        assert!(matches!(s.normalizar(Simbologia::Ean13, "12A"), Err(ErrorApp::Validacion { .. })));
        assert!(s.svg(Simbologia::Ean8, "1234567", &OpcionesSvg::default()).unwrap().contains("12345670"));
    }
}
