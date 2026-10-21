use chrono::NaiveDate;
use factora_core::trazabilidad::{ExistenciaLote, LoteDefinido, TrazaLote};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::{Codigo, Listado};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Trazabilidad {
    pub articulo_id: i64,
    /// `true` para llevar el artículo por lotes; si se omite, solo se consulta.
    #[serde(default)]
    pub activa: Option<bool>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct EstadoTrazabilidad {
    pub articulo_id: i64,
    pub activa: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FiltroLotes {
    /// Artículo; si se omite, los lotes de todos.
    #[serde(default)]
    pub articulo_id: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoLote {
    /// Lote (hasta 10 letras, números, espacio, / o -), caducidad y existencias iniciales.
    pub lote: LoteDefinido,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct LoteDeArticulo {
    pub articulo_id: i64,
    pub lote: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ArticuloLote {
    pub articulo_id: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct LotesDisponibles {
    pub articulo_id: i64,
    /// Documento que se está modificando: sus propias líneas no descuentan existencias.
    #[serde(default)]
    pub documento_id: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Caducidades {
    /// Fecha límite (AAAA-MM-DD); por omisión, hoy + 30 días.
    #[serde(default)]
    pub hasta: Option<NaiveDate>,
    #[serde(default)]
    pub familia: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Traza {
    /// Código del artículo.
    pub codigo: String,
    pub lote: String,
}

#[tool_router(router = r_trazabilidad, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Consulta o cambia si un artículo lleva trazabilidad (existencias por lote y caducidad). La \
        empresa debe tener la trazabilidad activa (variantes_activar).")]
    fn lotes_trazabilidad_articulo(&self, Parameters(p): Parameters<Trazabilidad>) -> Resultado<EstadoTrazabilidad> {
        let app = self.app()?;
        let activa = match p.activa {
            Some(activa) => app.trazabilidad.fijar_trazabilidad(p.articulo_id, activa),
            None => app.trazabilidad.tiene_trazabilidad(p.articulo_id),
        }
        .map_err(error)?;
        Ok(Json(EstadoTrazabilidad { articulo_id: p.articulo_id, activa }))
    }

    #[tool(description = "Lotes conocidos (dados de alta o con movimientos) con caducidad, entradas, salidas, \
        existencias y situación (vigente, caducado con existencias u obsoleto); de un artículo o de todos.")]
    fn lotes_listar(&self, Parameters(p): Parameters<FiltroLotes>) -> Resultado<Listado<ExistenciaLote>> {
        self.app()?.trazabilidad.lotes(p.articulo_id).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Da de alta o modifica a mano un lote de un artículo con trazabilidad (fabricantes). Sus \
        existencias iniciales se suman a las del artículo. Lo normal es que los lotes entren con las compras.")]
    fn lotes_guardar(&self, Parameters(p): Parameters<NuevoLote>) -> Resultado<LoteDefinido> {
        self.app()?.trazabilidad.guardar_lote(p.lote).map(Json).map_err(error)
    }

    #[tool(description = "Borra un lote dado de alta a mano (sus existencias iniciales se restan del artículo).")]
    fn lotes_borrar(&self, Parameters(p): Parameters<LoteDeArticulo>) -> Result<String, String> {
        self.app()?.trazabilidad.borrar_lote(p.articulo_id, &p.lote).map_err(error)?;
        Ok(format!("lote {} borrado", p.lote))
    }

    #[tool(description = "Lote propuesto para una entrada nueva: el siguiente al mayor del artículo (AA-0000 → AA-0001; \
        AA-9999 → AB-0000).")]
    fn lotes_siguiente(&self, Parameters(p): Parameters<ArticuloLote>) -> Resultado<Codigo> {
        self.app()?.trazabilidad.siguiente_lote(p.articulo_id).map(|codigo| Json(Codigo { codigo })).map_err(error)
    }

    #[tool(description = "Lotes con existencias de un artículo para elegir en una venta, por orden FEFO (primero el \
        que caduca antes; los caducados, al final), con caducidad, existencias y situación. Vacío si el artículo no \
        lleva trazabilidad.")]
    fn lotes_disponibles(&self, Parameters(p): Parameters<LotesDisponibles>) -> Resultado<Listado<ExistenciaLote>> {
        self.app()?.trazabilidad.disponibles(p.articulo_id, p.documento_id).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Caducidad de lotes: lotes con existencias que caducan hasta una fecha (por omisión, en los \
        próximos 30 días), incluidos los ya caducados, ordenados por caducidad.")]
    fn lotes_caducidades(&self, Parameters(p): Parameters<Caducidades>) -> Resultado<Listado<ExistenciaLote>> {
        self.app()?.trazabilidad.caducidades(p.hasta, p.familia.as_deref()).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Trazar un lote: de qué proveedores entró y a qué clientes salió (documento, fecha, titular y \
        cantidad), con el total de entradas y salidas.")]
    fn trazar_lote(&self, Parameters(p): Parameters<Traza>) -> Resultado<TrazaLote> {
        self.app()?.trazabilidad.trazar(&p.codigo, &p.lote).map(Json).map_err(error)
    }
}
