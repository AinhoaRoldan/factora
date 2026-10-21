use factora_app::AvisoAlbaranes;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Antelacion {
    /// Días de antelación; por omisión, los de la configuración (`dias_aviso_albaranes`).
    #[serde(default)]
    pub dias: Option<u32>,
}

#[tool_router(router = r_avisos, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Aviso que la aplicación muestra al abrir la empresa: albaranes emitidos sin facturar \
        cuyo plazo legal de facturación (antes del día 16 del mes siguiente a la entrega, art. 11 del \
        Reglamento de facturación) llega en los días de antelación configurados o ya ha pasado. Sin \
        albaranes si la opción aviso_albaranes de la configuración está desactivada.")]
    fn avisos_al_abrir(&self) -> Resultado<AvisoAlbaranes> {
        self.app()?.avisos.albaranes_al_abrir().map(Json).map_err(error)
    }

    #[tool(description = "Albaranes emitidos sin facturar cuyo plazo legal de facturación llega en `dias` días \
        o menos (o ya ha pasado), del más urgente al menos, aunque el aviso al abrir esté desactivado. \
        En cada albarán, `dias` negativo = días que lleva pasado el límite.")]
    fn avisos_albaranes_por_facturar(&self, Parameters(p): Parameters<Antelacion>) -> Resultado<AvisoAlbaranes> {
        self.app()?.avisos.albaranes_por_facturar(p.dias).map(Json).map_err(error)
    }
}
