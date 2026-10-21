use std::path::PathBuf;

use factora_app::{EtiquetaArticuloElegida, EtiquetaCorrespondencia, SolicitudCorrespondencia, SolicitudEtiquetasArticulos};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::Listado;
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Correspondencia {
    /// Origen (clientes o proveedores), selección [{id, copias}] o filtros (texto, codigo_postal,
    /// agente_id, ruta), copias y formato de hoja (filas, columnas, márgenes en mm, primera posición).
    #[serde(default)]
    pub solicitud: SolicitudCorrespondencia,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CorrespondenciaPdf {
    #[serde(default)]
    pub solicitud: SolicitudCorrespondencia,
    /// Fichero PDF de salida.
    pub ruta: PathBuf,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Articulos {
    /// Selección [{id, copias}] o filtros (texto, familia, proveedor_id), copias, tarifa (1-3),
    /// con_iva, simbología (ean13, ean8, code39, optima), por_variantes (una etiqueta por talla y
    /// color) y formato de hoja.
    #[serde(default)]
    pub solicitud: SolicitudEtiquetasArticulos,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ArticulosPdf {
    #[serde(default)]
    pub solicitud: SolicitudEtiquetasArticulos,
    pub ruta: PathBuf,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct PdfEtiquetas {
    pub ruta: String,
    pub bytes: usize,
}

fn escribir(ruta: &PathBuf, contenido: &[u8]) -> Resultado<PdfEtiquetas> {
    std::fs::write(ruta, contenido).map_err(|e| format!("no se pudo escribir {}: {e}", ruta.display()))?;
    Ok(Json(PdfEtiquetas { ruta: ruta.display().to_string(), bytes: contenido.len() }))
}

#[tool_router(router = r_etiquetas, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Destinatarios de etiquetas de correspondencia (clientes o proveedores) con las líneas de \
        su dirección y el número de etiquetas de cada uno.")]
    fn etiquetas_correspondencia(&self, Parameters(p): Parameters<Correspondencia>) -> Resultado<Listado<EtiquetaCorrespondencia>> {
        self.app()?.etiquetas.correspondencia(&p.solicitud).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Imprime en PDF las etiquetas de correspondencia sobre hojas A4 (rejilla filas × columnas; \
        por omisión 3 × 8 de 70 × 37 mm). `formato.primera` permite empezar en una hoja ya usada.")]
    fn etiquetas_correspondencia_pdf(&self, Parameters(p): Parameters<CorrespondenciaPdf>) -> Resultado<PdfEtiquetas> {
        let pdf = self.app()?.etiquetas.correspondencia_pdf(&p.solicitud).map_err(error)?;
        escribir(&p.ruta, &pdf)
    }

    #[tool(description = "Etiquetas de artículos: precio de la tarifa (con o sin IVA) y el código que se dibuja en \
        barras (el código de barras de la ficha o, si no tiene, el código del artículo). `aviso` explica por qué una \
        etiqueta saldría sin barras. Con `por_variantes` (empresas con tallas o colores) sale una etiqueta por cada \
        combinación talla × color en uso, con su talla y color y el código de barras compuesto (patrón Estándar).")]
    fn etiquetas_articulos(&self, Parameters(p): Parameters<Articulos>) -> Resultado<Listado<EtiquetaArticuloElegida>> {
        self.app()?.etiquetas.articulos(&p.solicitud).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Imprime en PDF las etiquetas de artículos con precio y código de barras (EAN-13, EAN-8, \
        Code39 u óptima) sobre hojas A4.")]
    fn etiquetas_articulos_pdf(&self, Parameters(p): Parameters<ArticulosPdf>) -> Resultado<PdfEtiquetas> {
        let pdf = self.app()?.etiquetas.articulos_pdf(&p.solicitud).map_err(error)?;
        escribir(&p.ruta, &pdf)
    }
}
