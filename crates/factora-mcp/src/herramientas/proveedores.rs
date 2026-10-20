use factora_app::PropuestaTercero;
use factora_core::proveedor::{DatosProveedor, Proveedor};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use super::{Codigo, Filtro, Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoProveedor {
    /// Datos del proveedor; si `codigo` va vacío se asigna el siguiente libre.
    pub datos: DatosProveedor,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioProveedor {
    pub id: i64,
    /// Datos completos que sustituyen a los actuales.
    pub datos: DatosProveedor,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorProveedor {
    pub proveedor_id: i64,
}

#[tool_router(router = r_proveedores, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Lista los proveedores, ordenados por código, filtrando por código, nombre, nombre fiscal o NIF.")]
    fn proveedores_listar(&self, Parameters(p): Parameters<Filtro>) -> Resultado<Listado<Proveedor>> {
        self.app()?.proveedores.listar(&p.filtro).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Devuelve un proveedor por su id.")]
    fn proveedores_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<Proveedor> {
        self.app()?.proveedores.obtener(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Código que se propondría para el próximo proveedor.")]
    fn proveedores_siguiente_codigo(&self) -> Resultado<Codigo> {
        self.app()?.proveedores.siguiente_codigo().map(|codigo| Json(Codigo { codigo })).map_err(error)
    }

    #[tool(description = "Da de alta un proveedor. Valida NIF, código postal, email e IBAN; un BIC8 se completa a BIC11.")]
    fn proveedores_crear(&self, Parameters(p): Parameters<NuevoProveedor>) -> Resultado<Proveedor> {
        self.app()?.proveedores.crear(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Sustituye los datos de un proveedor existente.")]
    fn proveedores_actualizar(&self, Parameters(p): Parameters<CambioProveedor>) -> Resultado<Proveedor> {
        self.app()?.proveedores.actualizar(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra un proveedor por su id (sus artículos se quedan sin proveedor).")]
    fn proveedores_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.proveedores.borrar(p.id).map_err(error)?;
        Ok(format!("proveedor {} borrado", p.id))
    }

    #[tool(description = "Tercero y condiciones (retención del proveedor, exento, recargo si la empresa está en \
        recargo de equivalencia) para un gasto o pedido a un proveedor.")]
    fn documentos_propuesta_proveedor(&self, Parameters(p): Parameters<PorProveedor>) -> Resultado<PropuestaTercero> {
        self.app()?.documentos.propuesta_proveedor(p.proveedor_id).map(Json).map_err(error)
    }
}
