use factora_app::ResultadoEdicion;
use factora_core::edicion::{CambioPrecio, ModificacionPrecios, SeleccionArticulos};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use rust_decimal::Decimal;
use serde::Deserialize;

use super::Listado;
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EdicionPrecios {
    /// Artículos (familia, proveedor, rango de códigos), precio afectado (compra, tarifa1..3) y
    /// variación (`{"tipo": "porcentaje"|"importe", "valor": "10"}`).
    pub modificacion: ModificacionPrecios,
    /// `false` (por defecto) solo simula; `true` guarda los cambios.
    #[serde(default)]
    pub aplicar: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EdicionComisiones {
    #[serde(default)]
    pub seleccion: SeleccionArticulos,
    /// % de comisión que se asigna.
    pub comision: Decimal,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EdicionAgentes {
    /// Ruta de los clientes (sin distinguir mayúsculas).
    pub ruta: String,
    pub agente_id: i64,
    /// Copiar también la comisión del agente en cada cliente.
    #[serde(default)]
    pub copiar_comision: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EdicionExistencias {
    /// Sin criterios afecta a todos los artículos.
    #[serde(default)]
    pub seleccion: SeleccionArticulos,
}

#[tool_router(router = r_edicion, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Editar › Modificación automática de precios: sube o baja por porcentaje o importe la compra o \
        una tarifa de los artículos seleccionados. Las tarifas con margen siguen a la compra; si se cambia una tarifa \
        con margen, se recalcula el margen. Devuelve el precio antes y después de cada artículo.")]
    fn editar_precios(&self, Parameters(p): Parameters<EdicionPrecios>) -> Resultado<Listado<CambioPrecio>> {
        self.app()?.edicion.modificar_precios(&p.modificacion, p.aplicar).map(|c| Json(c.into())).map_err(error)
    }

    #[tool(description = "Editar › Asignar comisiones a artículos (por familia, proveedor o rango de códigos).")]
    fn editar_comisiones(&self, Parameters(p): Parameters<EdicionComisiones>) -> Resultado<ResultadoEdicion> {
        self.app()?.edicion.asignar_comisiones(&p.seleccion, p.comision).map(Json).map_err(error)
    }

    #[tool(description = "Editar › Asignar agentes a clientes por rutas.")]
    fn editar_agentes_por_ruta(&self, Parameters(p): Parameters<EdicionAgentes>) -> Resultado<ResultadoEdicion> {
        self.app()?.edicion.asignar_agente_por_ruta(&p.ruta, p.agente_id, p.copiar_comision).map(Json).map_err(error)
    }

    #[tool(description = "Editar › Poner las existencias a cero: ajusta las existencias iniciales para que las \
        actuales queden a cero (los documentos posteriores vuelven a moverlas).")]
    fn editar_existencias_a_cero(&self, Parameters(p): Parameters<EdicionExistencias>) -> Resultado<ResultadoEdicion> {
        self.app()?.edicion.existencias_a_cero(&p.seleccion).map(Json).map_err(error)
    }
}
