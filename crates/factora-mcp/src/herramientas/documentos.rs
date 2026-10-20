use factora_app::{OpcionesConversion, PropuestaTercero};
use factora_core::documento::{Acciones, DatosDocumento, Documento, FiltroDocumentos, Linea, ResumenDocumento, TipoDocumento};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::{Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoDocumento {
    /// Tipo, fecha, tercero (basta `{"id": N}` para un cliente existente), líneas, condiciones…
    pub datos: DatosDocumento,
    /// Facturas y tiques: `false` lo deja en borrador sin número. El resto siempre se emite.
    #[serde(default = "verdadero")]
    pub emitir: bool,
}

fn verdadero() -> bool {
    true
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioDocumento {
    pub id: i64,
    pub datos: DatosDocumento,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Anulacion {
    pub id: i64,
    pub motivo: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Conversion {
    /// Documentos de origen (del mismo tipo, serie y tercero).
    pub ids: Vec<i64>,
    pub destino: TipoDocumento,
    #[serde(default)]
    pub opciones: OpcionesConversion,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Rectificacion {
    pub id: i64,
    pub motivo: String,
    /// Líneas de la rectificativa (cantidades negativas para devoluciones). Sin líneas anula la factura entera.
    #[serde(default)]
    pub lineas: Option<Vec<Linea>>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct MarcaPlazo {
    pub id: i64,
    pub numero: u32,
    pub pagado: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Recepcion {
    pub id: i64,
    pub recibido: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorTipo {
    pub tipo: TipoDocumento,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Numeracion {
    pub tipo: TipoDocumento,
    #[serde(default)]
    pub serie: String,
    pub ejercicio: i32,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Numero {
    pub numero: u32,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorCliente {
    pub cliente_id: i64,
}

#[tool_router(router = r_documentos, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Lista documentos (presupuesto, albaran, factura, tique, gasto, pedido_proveedor) con filtros \
        por tipo, serie, ejercicio, tercero, fechas, estado, texto, pendientes de cobro, vencidos o sin convertir. \
        Cada resumen lleva su `situacion` a fecha de hoy (borrador, emitido, pendiente, vencido, cobrado, anulado, rectificado).")]
    fn documentos_listar(&self, Parameters(filtro): Parameters<FiltroDocumentos>) -> Resultado<Listado<ResumenDocumento>> {
        self.app()?.documentos.listar(&filtro).map(|d| Json(d.into())).map_err(error)
    }

    #[tool(description = "Documento completo: líneas, totales por tipo de IVA, plazos, orígenes y destino.")]
    fn documentos_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<Documento> {
        self.app()?.documentos.obtener(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Crea un documento. Calcula totales y plazos (según forma de pago) y le asigna número.")]
    fn documentos_crear(&self, Parameters(p): Parameters<NuevoDocumento>) -> Resultado<Documento> {
        self.app()?.documentos.crear(p.datos, p.emitir).map(Json).map_err(error)
    }

    #[tool(description = "Sustituye los datos de un documento modificable (no facturas emitidas ni documentos ya convertidos).")]
    fn documentos_actualizar(&self, Parameters(p): Parameters<CambioDocumento>) -> Resultado<Documento> {
        self.app()?.documentos.actualizar(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Emite un borrador de factura o tique: recibe número y queda inmutable.")]
    fn documentos_emitir(&self, Parameters(p): Parameters<PorId>) -> Resultado<Documento> {
        self.app()?.documentos.emitir(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Borra un documento (no facturas emitidas ni documentos convertidos). Libera sus orígenes.")]
    fn documentos_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.documentos.borrar(p.id).map_err(error)?;
        Ok(format!("documento {} borrado", p.id))
    }

    #[tool(description = "Anula una factura o tique emitido (conserva el número, deja de computar y libera sus orígenes).")]
    fn documentos_anular(&self, Parameters(p): Parameters<Anulacion>) -> Resultado<Documento> {
        self.app()?.documentos.anular(p.id, &p.motivo).map(Json).map_err(error)
    }

    #[tool(description = "Convierte documentos: facturar albaranes o tiques, presupuesto a albarán o factura, \
        pedido a proveedor a gasto. Las líneas copiadas no vuelven a mover existencias si el origen ya lo hizo.")]
    fn documentos_convertir(&self, Parameters(p): Parameters<Conversion>) -> Resultado<Documento> {
        self.app()?.documentos.convertir(&p.ids, p.destino, p.opciones).map(Json).map_err(error)
    }

    #[tool(description = "Operaciones → Facturar albaranes / presupuestos / tiques / pedidos: convierte los documentos \
        elegidos generando uno por cliente o proveedor (los tiques van todos al `opciones.tercero`). Valida todos antes de grabar.")]
    fn documentos_facturar(&self, Parameters(p): Parameters<Conversion>) -> Resultado<Listado<Documento>> {
        self.app()?.documentos.facturar(&p.ids, p.destino, p.opciones).map(|d| Json(d.into())).map_err(error)
    }

    #[tool(description = "Operaciones permitidas sobre un documento (modificar, borrar, emitir, anular, rectificar, \
        convertir, marcar plazos, recibir) con el motivo de las que no se pueden hacer.")]
    fn documentos_acciones(&self, Parameters(p): Parameters<PorId>) -> Resultado<Acciones> {
        self.app()?.documentos.acciones(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Crea una factura rectificativa (serie R) de una factura emitida.")]
    fn documentos_rectificar(&self, Parameters(p): Parameters<Rectificacion>) -> Resultado<Documento> {
        self.app()?.documentos.rectificar(p.id, &p.motivo, p.lineas).map(Json).map_err(error)
    }

    #[tool(description = "Marca o desmarca un plazo como cobrado/pagado.")]
    fn documentos_marcar_plazo(&self, Parameters(p): Parameters<MarcaPlazo>) -> Resultado<Documento> {
        self.app()?.documentos.marcar_plazo(p.id, p.numero, p.pagado).map(Json).map_err(error)
    }

    #[tool(description = "Marca un pedido a proveedor como recibido (da entrada en el almacén) o no.")]
    fn documentos_recibir_pedido(&self, Parameters(p): Parameters<Recepcion>) -> Resultado<Documento> {
        self.app()?.documentos.recibir_pedido(p.id, p.recibido).map(Json).map_err(error)
    }

    #[tool(description = "Series usadas en un tipo de documento (la general es \"\").")]
    fn documentos_series(&self, Parameters(p): Parameters<PorTipo>) -> Resultado<Listado<String>> {
        self.app()?.documentos.series(p.tipo).map(|s| Json(s.into())).map_err(error)
    }

    #[tool(description = "Número que recibiría el próximo documento emitido de un tipo, serie y ejercicio.")]
    fn documentos_siguiente_numero(&self, Parameters(p): Parameters<Numeracion>) -> Resultado<Numero> {
        self.app()?.documentos.siguiente_numero(p.tipo, &p.serie, p.ejercicio).map(|numero| Json(Numero { numero })).map_err(error)
    }

    #[tool(description = "Tercero y condiciones (recargo, retención, exento) para un documento de venta a un cliente.")]
    fn documentos_propuesta_cliente(&self, Parameters(p): Parameters<PorCliente>) -> Resultado<PropuestaTercero> {
        self.app()?.documentos.propuesta_cliente(p.cliente_id).map(Json).map_err(error)
    }
}
