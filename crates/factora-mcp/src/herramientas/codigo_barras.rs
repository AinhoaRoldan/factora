use factora_app::{CodigoBarras, ServicioCodigosBarras};
use factora_core::codigo_barras::{OpcionesSvg, Simbologia};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Codigo {
    pub codigo: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Dibujo {
    pub simbologia: Simbologia,
    pub codigo: String,
    #[serde(default)]
    pub opciones: OpcionesSvg,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Svg {
    pub svg: String,
}

#[tool_router(router = r_codigo_barras, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "EAN-13: rellena con ceros hasta 12 dígitos y añade el dígito de control \
        (2937 → 0000000029377); con 13 dígitos comprueba el control.")]
    fn codigo_barras_ean13(&self, Parameters(p): Parameters<Codigo>) -> Resultado<CodigoBarras> {
        ServicioCodigosBarras.normalizar(Simbologia::Ean13, &p.codigo).map(Json).map_err(error)
    }

    #[tool(description = "EAN-8: 7 dígitos de datos + control; con 8 comprueba el control.")]
    fn codigo_barras_ean8(&self, Parameters(p): Parameters<Codigo>) -> Resultado<CodigoBarras> {
        ServicioCodigosBarras.normalizar(Simbologia::Ean8, &p.codigo).map(Json).map_err(error)
    }

    #[tool(description = "Code39: comprueba el juego de caracteres (0-9, A-Z, espacio y - . / + $ %) y \
        calcula el control módulo 43.")]
    fn codigo_barras_code39(&self, Parameters(p): Parameters<Codigo>) -> Resultado<CodigoBarras> {
        ServicioCodigosBarras.normalizar(Simbologia::Code39, &p.codigo).map(Json).map_err(error)
    }

    #[tool(description = "Dibujo SVG del código (ean13, ean8, code39 u optima = la más estrecha), con tamaño en mm.")]
    fn codigo_barras_svg(&self, Parameters(p): Parameters<Dibujo>) -> Resultado<Svg> {
        ServicioCodigosBarras.svg(p.simbologia, &p.codigo, &p.opciones).map(|svg| Json(Svg { svg })).map_err(error)
    }
}
