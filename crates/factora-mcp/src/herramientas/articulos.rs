use factora_core::articulo::{Articulo, DatosArticulo, FiltroArticulos};
use factora_core::documento::Linea;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use super::{Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoArticulo {
    /// Datos del artículo (el código es obligatorio: no se autonumera).
    pub datos: DatosArticulo,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioArticulo {
    pub id: i64,
    /// Datos completos que sustituyen a los actuales.
    pub datos: DatosArticulo,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Recalculo {
    pub datos: DatosArticulo,
    /// Tarifa (0, 1 o 2) cuyo precio se acaba de escribir: si tiene margen, el margen se ajusta.
    #[serde(default)]
    pub tarifa_editada: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PropuestaLinea {
    pub articulo_id: i64,
    /// Tarifa de venta 1, 2 o 3 (la del cliente); 0 = precio de compra (gastos y pedidos).
    #[serde(default = "tarifa_1")]
    pub tarifa: u8,
    /// El documento lleva los precios con IVA incluido.
    #[serde(default)]
    pub iva_incluido: bool,
}

fn tarifa_1() -> u8 {
    1
}

#[tool_router(router = r_articulos, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Lista los artículos (con sus existencias actuales) filtrando por texto en código, descripción, \
        referencia del proveedor o código de barras, por familia, por proveedor o solo los que están bajo mínimos.")]
    fn articulos_listar(&self, Parameters(filtro): Parameters<FiltroArticulos>) -> Resultado<Listado<Articulo>> {
        self.app()?.articulos.listar(&filtro).map(|a| Json(a.into())).map_err(error)
    }

    #[tool(description = "Devuelve un artículo por su id, con sus existencias actuales.")]
    fn articulos_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<Articulo> {
        self.app()?.articulos.obtener(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Da de alta un artículo. Las tarifas con margen calculan su precio desde la compra (con los \
        decimales de la compra); el IVA debe ser uno de los tipos de la empresa.")]
    fn articulos_crear(&self, Parameters(p): Parameters<NuevoArticulo>) -> Resultado<Articulo> {
        self.app()?.articulos.crear(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Sustituye los datos de un artículo existente.")]
    fn articulos_actualizar(&self, Parameters(p): Parameters<CambioArticulo>) -> Resultado<Articulo> {
        self.app()?.articulos.actualizar(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra un artículo por su id (las líneas de documentos conservan su código y descripción).")]
    fn articulos_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.articulos.borrar(p.id).map_err(error)?;
        Ok(format!("artículo {} borrado", p.id))
    }

    #[tool(description = "Recalcula los precios de una ficha sin guardarla: tarifas con margen desde la compra y, si se \
        indica la tarifa cuyo precio se ha escrito, su margen.")]
    fn articulos_recalcular(&self, Parameters(p): Parameters<Recalculo>) -> Resultado<DatosArticulo> {
        self.app()?.articulos.recalcular(p.datos, p.tarifa_editada).map(Json).map_err(error)
    }

    #[tool(description = "Artículos con existencias por debajo de las existencias mínimas.")]
    fn articulos_bajo_minimos(&self) -> Resultado<Listado<Articulo>> {
        self.app()?.articulos.bajo_minimos().map(|a| Json(a.into())).map_err(error)
    }

    #[tool(description = "Línea de documento para un artículo: código, descripción, precio de la tarifa (convertido si \
        el documento y el artículo difieren en IVA incluido), IVA y descuento del artículo.")]
    fn documentos_propuesta_linea(&self, Parameters(p): Parameters<PropuestaLinea>) -> Resultado<Linea> {
        self.app()?.documentos.propuesta_linea(p.articulo_id, p.tarifa, p.iva_incluido).map(Json).map_err(error)
    }
}
