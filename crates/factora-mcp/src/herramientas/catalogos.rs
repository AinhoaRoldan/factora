use factora_core::listas::{FormaPagoGuardada, Lista};
use factora_core::plazos::FormaPago;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use super::{Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevaFormaPago {
    /// Nombre y vencimientos; sin vencimientos se interpretan del nombre («30/60», «3 meses», «Contado»).
    pub forma: FormaPago,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioFormaPago {
    pub id: i64,
    pub forma: FormaPago,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorLista {
    /// `familias` o `rutas`.
    pub lista: Lista,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListaNueva {
    pub lista: Lista,
    /// Elementos en orden; se quitan vacíos y repetidos.
    pub valores: Vec<String>,
}

#[tool_router(router = r_catalogos, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Formas de pago del catálogo de la empresa (cada empresa nace con las de FactuCont).")]
    fn formas_pago_listar(&self) -> Resultado<Listado<FormaPagoGuardada>> {
        self.app()?.formas_pago.listar().map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Devuelve una forma de pago por su id.")]
    fn formas_pago_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<FormaPagoGuardada> {
        self.app()?.formas_pago.obtener(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Crea una forma de pago. Vencimientos: [{\"unidad\": \"dias\"|\"meses\", \"cantidad\": n}].")]
    fn formas_pago_crear(&self, Parameters(p): Parameters<NuevaFormaPago>) -> Resultado<FormaPagoGuardada> {
        self.app()?.formas_pago.crear(p.forma).map(Json).map_err(error)
    }

    #[tool(description = "Sustituye el nombre y los vencimientos de una forma de pago.")]
    fn formas_pago_actualizar(&self, Parameters(p): Parameters<CambioFormaPago>) -> Resultado<FormaPagoGuardada> {
        self.app()?.formas_pago.actualizar(p.id, p.forma).map(Json).map_err(error)
    }

    #[tool(description = "Borra una forma de pago (los documentos guardan su propia copia).")]
    fn formas_pago_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.formas_pago.borrar(p.id).map_err(error)?;
        Ok(format!("forma de pago {} borrada", p.id))
    }

    #[tool(description = "Elementos de una lista de la empresa: familias (de artículos) o rutas (de clientes y agentes).")]
    fn listas_obtener(&self, Parameters(p): Parameters<PorLista>) -> Resultado<Listado<String>> {
        self.app()?.listas.obtener(p.lista).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Sustituye los elementos de una lista (familias o rutas).")]
    fn listas_guardar(&self, Parameters(p): Parameters<ListaNueva>) -> Resultado<Listado<String>> {
        self.app()?.listas.guardar(p.lista, p.valores).map(|l| Json(l.into())).map_err(error)
    }
}
