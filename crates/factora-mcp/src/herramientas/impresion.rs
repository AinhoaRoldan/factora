use std::path::PathBuf;

use factora_app::DocumentoImprimible;
use factora_core::documento::TipoDocumento;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::PorId;
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Impresion {
    pub id: i64,
    /// Número de ejemplares (el primero es el original; si ya se imprimió, duplicados).
    #[serde(default = "uno")]
    pub copias: u32,
    /// Fichero PDF de salida; por defecto uno temporal.
    #[serde(default)]
    pub ruta: Option<PathBuf>,
}

fn uno() -> u32 {
    1
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct PdfGenerado {
    pub ruta: String,
    pub bytes: usize,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorTipo {
    pub tipo: TipoDocumento,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevaPlantilla {
    pub tipo: TipoDocumento,
    /// Código Typst; recibe los datos en `sys.inputs.datos` (ver impresion_datos).
    pub contenido: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct VistaPrevia {
    pub tipo: TipoDocumento,
    /// Código Typst que se quiere probar (no se guarda).
    pub contenido: String,
    /// Documento cuyos datos se usan; si falta, un documento de ejemplo del tipo.
    #[serde(default)]
    pub id: Option<i64>,
    /// Fichero PDF de salida; por defecto uno temporal.
    #[serde(default)]
    pub ruta: Option<PathBuf>,
}

#[tool_router(router = r_impresion, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Genera el PDF de un documento con la plantilla de la empresa y lo guarda en `ruta`.")]
    fn impresion_documento_pdf(&self, Parameters(p): Parameters<Impresion>) -> Resultado<PdfGenerado> {
        let pdf = self.app()?.impresion.documento_pdf(p.id, p.copias).map_err(error)?;
        let ruta = p.ruta.unwrap_or_else(|| std::env::temp_dir().join(format!("factora-documento-{}.pdf", p.id)));
        std::fs::write(&ruta, &pdf).map_err(|e| format!("no se pudo escribir {}: {e}", ruta.display()))?;
        Ok(Json(PdfGenerado { ruta: ruta.display().to_string(), bytes: pdf.len() }))
    }

    #[tool(description = "Datos (ya formateados) que recibe la plantilla al imprimir un documento. No anota la impresión.")]
    fn impresion_datos(&self, Parameters(p): Parameters<PorId>) -> Resultado<DocumentoImprimible> {
        self.app()?.impresion.datos(p.id, 1).map(Json).map_err(error)
    }

    #[tool(description = "Plantilla Typst en uso para un tipo de documento (la personalizada o la incorporada).")]
    fn impresion_plantilla_obtener(&self, Parameters(p): Parameters<PorTipo>) -> Result<String, String> {
        self.app()?.impresion.plantilla(p.tipo).map_err(error)
    }

    #[tool(description = "Guarda una plantilla Typst personalizada (se valida generando un documento de ejemplo).")]
    fn impresion_plantilla_guardar(&self, Parameters(p): Parameters<NuevaPlantilla>) -> Result<String, String> {
        self.app()?.impresion.guardar_plantilla(p.tipo, &p.contenido).map_err(error)?;
        Ok("plantilla guardada".into())
    }

    #[tool(description = "Vuelve a la plantilla incorporada para un tipo de documento.")]
    fn impresion_plantilla_restablecer(&self, Parameters(p): Parameters<PorTipo>) -> Result<String, String> {
        self.app()?.impresion.restablecer_plantilla(p.tipo).map_err(error)?;
        Ok("plantilla restablecida".into())
    }

    #[tool(description = "Vista previa de una plantilla Typst sin guardarla: genera el PDF con un documento real (`id`) o de ejemplo y lo guarda en `ruta`. No anota la impresión.")]
    fn impresion_vista_previa(&self, Parameters(p): Parameters<VistaPrevia>) -> Resultado<PdfGenerado> {
        let pdf = self.app()?.impresion.vista_previa(p.tipo, &p.contenido, p.id).map_err(error)?;
        let ruta = p.ruta.unwrap_or_else(|| std::env::temp_dir().join(format!("factora-vista-previa-{}.pdf", std::process::id())));
        std::fs::write(&ruta, &pdf).map_err(|e| format!("no se pudo escribir {}: {e}", ruta.display()))?;
        Ok(Json(PdfGenerado { ruta: ruta.display().to_string(), bytes: pdf.len() }))
    }
}
