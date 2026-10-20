use factora_app::{FiltroExistenciasVariantes, LecturaCodigo};
use factora_core::variantes::{Color, ConfiguracionVariantes, ExistenciaVariante, Talla, VariantesArticulo};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::{Codigo, Listado};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevaConfiguracion {
    /// Configuración completa que sustituye a la actual.
    pub configuracion: ConfiguracionVariantes,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Activacion {
    #[serde(default)]
    pub usar_tallas: bool,
    #[serde(default)]
    pub usar_colores: bool,
    #[serde(default)]
    pub usar_trazabilidad: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevasTallas {
    /// Lista completa de tallas, en el orden en que se muestran.
    pub tallas: Vec<Talla>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevosColores {
    /// Lista completa de colores, en el orden en que se muestran.
    pub colores: Vec<Color>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorArticulo {
    pub articulo_id: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioVariantes {
    pub articulo_id: i64,
    /// Tallas y colores en uso y existencias iniciales y mínimas de cada combinación.
    pub variantes: VariantesArticulo,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Combinacion {
    pub articulo_id: i64,
    /// Vacía = talla genérica.
    #[serde(default)]
    pub talla: String,
    /// Vacío = color genérico.
    #[serde(default)]
    pub color: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CodigoLeido {
    /// Código leído con el lector (compuesto artículo + talla + color, o de artículo).
    pub codigo: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ResultadoLectura {
    pub encontrado: bool,
    pub lectura: Option<LecturaCodigo>,
}

#[tool_router(router = r_variantes, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Configuración de tallas y colores de la empresa: activación (tallas, colores, trazabilidad), \
        listas de tallas y colores con sus equivalencias de código de barras y patrones de códigos compuestos.")]
    fn variantes_configuracion(&self) -> Resultado<ConfiguracionVariantes> {
        self.app()?.variantes.configuracion().map(Json).map_err(error)
    }

    #[tool(description = "Sustituye la configuración de tallas y colores. No se puede quitar una talla o un color que \
        use algún artículo. Patrones: plantillas con A (artículo), T (talla), C (color) y dígitos fijos; el primero es el Estándar.")]
    fn variantes_configurar(&self, Parameters(p): Parameters<NuevaConfiguracion>) -> Resultado<ConfiguracionVariantes> {
        self.app()?.variantes.actualizar_configuracion(p.configuracion).map(Json).map_err(error)
    }

    #[tool(description = "Activa o desactiva tallas, colores y trazabilidad (lotes) en la empresa; es reversible y no \
        borra datos.")]
    fn variantes_activar(&self, Parameters(p): Parameters<Activacion>) -> Resultado<ConfiguracionVariantes> {
        self.app()?.variantes.activar(p.usar_tallas, p.usar_colores, p.usar_trazabilidad).map(Json).map_err(error)
    }

    #[tool(description = "Tallas de la empresa (nombre de hasta 4 caracteres y su equivalencia en códigos de barras).")]
    fn tallas_listar(&self) -> Resultado<Listado<Talla>> {
        self.app()?.variantes.configuracion().map(|c| Json(c.tallas.into())).map_err(error)
    }

    #[tool(description = "Sustituye la lista de tallas de la empresa.")]
    fn tallas_guardar(&self, Parameters(p): Parameters<NuevasTallas>) -> Resultado<Listado<Talla>> {
        self.app()?.variantes.guardar_tallas(p.tallas).map(|t| Json(t.into())).map_err(error)
    }

    #[tool(description = "Colores de la empresa: nombre, muestra (#RRGGBB principal y secundario, patrón liso, \
        listas, cuadros o estampado) y equivalencia en códigos de barras.")]
    fn colores_listar(&self) -> Resultado<Listado<Color>> {
        self.app()?.variantes.configuracion().map(|c| Json(c.colores.into())).map_err(error)
    }

    #[tool(description = "Sustituye la lista de colores de la empresa.")]
    fn colores_guardar(&self, Parameters(p): Parameters<NuevosColores>) -> Resultado<Listado<Color>> {
        self.app()?.variantes.guardar_colores(p.colores).map(|c| Json(c.into())).map_err(error)
    }

    #[tool(description = "Tallas y colores en uso de un artículo y sus combinaciones con existencias iniciales y mínimas.")]
    fn variantes_articulo_obtener(&self, Parameters(p): Parameters<PorArticulo>) -> Resultado<VariantesArticulo> {
        self.app()?.variantes.variantes_articulo(p.articulo_id).map(Json).map_err(error)
    }

    #[tool(description = "Guarda las tallas y colores en uso de un artículo (se generan todas las combinaciones, \
        conservando las existencias indicadas). Las existencias iniciales y mínimas del artículo pasan a ser la suma de \
        las combinaciones. Sin tallas ni colores, el artículo deja de usarlos.")]
    fn variantes_articulo_guardar(&self, Parameters(p): Parameters<CambioVariantes>) -> Resultado<VariantesArticulo> {
        self.app()?.variantes.guardar_variantes_articulo(p.articulo_id, p.variantes).map(Json).map_err(error)
    }

    #[tool(description = "Existencias por combinación talla × color (iniciales, entradas, salidas, existencias y mínimo), \
        filtrando por artículo, familia o solo las combinaciones bajo mínimos.")]
    fn variantes_existencias(&self, Parameters(filtro): Parameters<FiltroExistenciasVariantes>) -> Resultado<Listado<ExistenciaVariante>> {
        self.app()?.variantes.existencias(&filtro).map(|e| Json(e.into())).map_err(error)
    }

    #[tool(description = "Compone el código de barras de una combinación con el patrón Estándar (p. ej. \
        AAAAAAAATTCC: artículo 826710, talla 38, color 25 → 008267103825 + control EAN-13).")]
    fn variantes_codigo_componer(&self, Parameters(p): Parameters<Combinacion>) -> Resultado<Codigo> {
        self.app()?.variantes.componer_codigo(p.articulo_id, &p.talla, &p.color).map(|codigo| Json(Codigo { codigo })).map_err(error)
    }

    #[tool(description = "Reconoce un código leído con el lector: artículo, talla y color según los patrones (o el \
        artículo si es su código o su código de barras).")]
    fn variantes_codigo_leer(&self, Parameters(p): Parameters<CodigoLeido>) -> Resultado<ResultadoLectura> {
        let lectura = self.app()?.variantes.leer_codigo(&p.codigo).map_err(error)?;
        Ok(Json(ResultadoLectura { encontrado: lectura.is_some(), lectura }))
    }
}
