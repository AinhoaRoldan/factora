use std::path::PathBuf;

use factora_app::{DescripcionInforme, SolicitudInforme};
use factora_core::informes::Informe;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::Listado;
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Peticion {
    /// Informe y parámetros, p. ej. {"informe": "consumo_articulos", "desde": "2026-01-01"}.
    pub solicitud: SolicitudInforme,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Exportacion {
    pub solicitud: SolicitudInforme,
    /// Fichero de salida (.pdf o .csv según la herramienta).
    pub ruta: PathBuf,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Fichero {
    pub ruta: String,
    pub bytes: usize,
}

fn escribir(ruta: &PathBuf, contenido: &[u8]) -> Result<Json<Fichero>, String> {
    std::fs::write(ruta, contenido).map_err(|e| format!("no se pudo escribir {}: {e}", ruta.display()))?;
    Ok(Json(Fichero { ruta: ruta.display().to_string(), bytes: contenido.len() }))
}

#[tool_router(router = r_informes, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Catálogo de listados y estadísticas disponibles, con sus parámetros.")]
    fn informes_catalogo(&self) -> Resultado<Listado<DescripcionInforme>> {
        Ok(Json(self.app()?.informes.catalogo().into()))
    }

    #[tool(description = "Genera un listado o estadística como tabla: documentos, ventas_forma_pago, cobros, pagos, \
        consumo_articulos, consumo_clientes, consumidores_articulo, beneficio, liquidacion_agentes, tarifa_precios, \
        existencias, inventario, listado_clientes, listado_proveedores, liquidacion_vendedores.")]
    fn informes_generar(&self, Parameters(p): Parameters<Peticion>) -> Resultado<Informe> {
        self.app()?.informes.generar(&p.solicitud).map(Json).map_err(error)
    }

    #[tool(description = "Genera un listado o estadística en PDF.")]
    fn informes_pdf(&self, Parameters(p): Parameters<Exportacion>) -> Resultado<Fichero> {
        let app = self.app()?;
        let informe = app.informes.generar(&p.solicitud).map_err(error)?;
        escribir(&p.ruta, &app.impresion.informe_pdf(&informe).map_err(error)?)
    }

    #[tool(description = "Exporta un listado o estadística a CSV (separador ';' y coma decimal).")]
    fn informes_csv(&self, Parameters(p): Parameters<Exportacion>) -> Resultado<Fichero> {
        let informe = self.app()?.informes.generar(&p.solicitud).map_err(error)?;
        escribir(&p.ruta, informe.csv().as_bytes())
    }
}
