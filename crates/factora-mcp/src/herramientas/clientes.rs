use factora_core::cliente::{Cliente, DatosCliente};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use super::{Codigo, Filtro, Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoCliente {
    /// Datos del cliente; si `codigo` va vacío se asigna el siguiente libre.
    pub datos: DatosCliente,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioCliente {
    pub id: i64,
    /// Datos completos que sustituyen a los actuales.
    pub datos: DatosCliente,
}

#[tool_router(router = r_clientes, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Lista los clientes, ordenados por código, filtrando por código, nombre, nombre fiscal o NIF.")]
    fn clientes_listar(&self, Parameters(p): Parameters<Filtro>) -> Resultado<Listado<Cliente>> {
        self.app()?.clientes.listar(&p.filtro).map(|c| Json(c.into())).map_err(error)
    }

    #[tool(description = "Devuelve un cliente por su id.")]
    fn clientes_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<Cliente> {
        self.app()?.clientes.obtener(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Código que se propondría para el próximo cliente.")]
    fn clientes_siguiente_codigo(&self) -> Resultado<Codigo> {
        self.app()?.clientes.siguiente_codigo().map(|codigo| Json(Codigo { codigo })).map_err(error)
    }

    #[tool(description = "Da de alta un cliente. Valida NIF/NIE/CIF españoles, código postal y email.")]
    fn clientes_crear(&self, Parameters(p): Parameters<NuevoCliente>) -> Resultado<Cliente> {
        self.app()?.clientes.crear(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Sustituye los datos de un cliente existente.")]
    fn clientes_actualizar(&self, Parameters(p): Parameters<CambioCliente>) -> Resultado<Cliente> {
        self.app()?.clientes.actualizar(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra un cliente por su id.")]
    fn clientes_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.clientes.borrar(p.id).map_err(error)?;
        Ok(format!("cliente {} borrado", p.id))
    }
}
