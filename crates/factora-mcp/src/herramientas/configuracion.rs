use factora_core::configuracion::Configuracion;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioConfiguracion {
    /// Configuración completa; los campos que falten toman su valor por omisión.
    pub configuracion: Configuracion,
}

#[tool_router(router = r_configuracion, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Configuración de funcionamiento de la empresa abierta (límite de tiques, textos de \
        copia y duplicado, conceptos bancarios, avisos…).")]
    fn configuracion_obtener(&self) -> Resultado<Configuracion> {
        self.app()?.configuracion.obtener().map(Json).map_err(error)
    }

    #[tool(description = "Sustituye la configuración de funcionamiento de la empresa abierta.")]
    fn configuracion_actualizar(&self, Parameters(p): Parameters<CambioConfiguracion>) -> Resultado<Configuracion> {
        self.app()?.configuracion.actualizar(p.configuracion).map(Json).map_err(error)
    }

    #[tool(description = "Vuelve a la configuración por omisión.")]
    fn configuracion_restablecer(&self) -> Resultado<Configuracion> {
        self.app()?.configuracion.restablecer().map(Json).map_err(error)
    }
}
