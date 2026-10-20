use factora_core::agente::{Agente, DatosAgente};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use super::{Codigo, Filtro, Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoAgente {
    /// Datos del agente; si `codigo` va vacío se asigna el siguiente libre ("001"…).
    pub datos: DatosAgente,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioAgente {
    pub id: i64,
    pub datos: DatosAgente,
}

#[tool_router(router = r_agentes, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Lista los agentes y vendedores, ordenados por código, filtrando por código o nombre.")]
    fn agentes_listar(&self, Parameters(p): Parameters<Filtro>) -> Resultado<Listado<Agente>> {
        self.app()?.agentes.listar(&p.filtro).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Devuelve un agente por su id.")]
    fn agentes_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<Agente> {
        self.app()?.agentes.obtener(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Código que se propondría para el próximo agente.")]
    fn agentes_siguiente_codigo(&self) -> Resultado<Codigo> {
        self.app()?.agentes.siguiente_codigo().map(|codigo| Json(Codigo { codigo })).map_err(error)
    }

    #[tool(description = "Da de alta un agente o vendedor: nombre, % de comisión y rutas que atiende.")]
    fn agentes_crear(&self, Parameters(p): Parameters<NuevoAgente>) -> Resultado<Agente> {
        self.app()?.agentes.crear(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Sustituye los datos de un agente existente.")]
    fn agentes_actualizar(&self, Parameters(p): Parameters<CambioAgente>) -> Resultado<Agente> {
        self.app()?.agentes.actualizar(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra un agente por su id (sus clientes se quedan sin agente).")]
    fn agentes_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.agentes.borrar(p.id).map_err(error)?;
        Ok(format!("agente {} borrado", p.id))
    }
}
