//! Herramientas MCP: cada una delega en un caso de uso de [`Aplicacion`], sin lógica propia.

use chrono::NaiveDate;
use factora_app::{Aplicacion, ErrorApp};
use factora_core::calculo::{Condiciones, LineaCalculo, Totales};
use factora_core::cliente::{Cliente, DatosCliente};
use factora_core::plazos::{FormaPago, Plazo};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, schemars, tool, tool_handler, tool_router};
use rust_decimal::Decimal;
use serde::Deserialize;

const INSTRUCCIONES: &str = "Factora es un programa de facturación para España. Estas herramientas \
manejan la empresa abierta: el fichero de clientes y los cálculos de documentos (totales con IVA, \
recargo de equivalencia, retención y descuentos) y de plazos de cobro. Los importes y porcentajes \
son decimales (se aceptan como número o texto, p. ej. \"10.333\"); las fechas, AAAA-MM-DD. \
Los errores devuelven un JSON con el campo `tipo` (validacion, duplicado, no_encontrado, almacenamiento).";

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Filtro {
    /// Texto a buscar en código, nombre, nombre fiscal o NIF. Vacío = todos.
    #[serde(default)]
    pub filtro: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorId {
    pub id: i64,
}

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

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Documento {
    pub lineas: Vec<LineaCalculo>,
    #[serde(default)]
    pub condiciones: Condiciones,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SolicitudPlazos {
    /// Importe a repartir (normalmente el total del documento).
    pub importe: Decimal,
    /// Fecha del documento, desde la que cuentan los vencimientos.
    pub fecha: NaiveDate,
    pub forma_pago: FormaPago,
}

#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
pub struct Codigo {
    pub codigo: String,
}

#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
pub struct Listado<T> {
    pub total: usize,
    pub elementos: Vec<T>,
}

type Resultado<T> = Result<Json<T>, String>;

fn error(e: ErrorApp) -> String {
    serde_json::to_string(&e).unwrap_or_else(|_| e.to_string())
}

#[derive(Clone)]
pub struct ServidorFactora {
    app: Aplicacion,
    #[allow(dead_code, reason = "lo usa la macro tool_handler")]
    tool_router: ToolRouter<Self>,
}

impl ServidorFactora {
    pub fn new(app: Aplicacion) -> Self {
        Self { app, tool_router: Self::tool_router() }
    }
}

#[tool_router]
impl ServidorFactora {
    #[tool(description = "Lista los clientes, ordenados por código, filtrando opcionalmente por texto.")]
    fn clientes_listar(&self, Parameters(p): Parameters<Filtro>) -> Resultado<Listado<Cliente>> {
        let elementos = self.app.clientes.listar(&p.filtro).map_err(error)?;
        Ok(Json(Listado { total: elementos.len(), elementos }))
    }

    #[tool(description = "Devuelve un cliente por su id.")]
    fn clientes_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<Cliente> {
        self.app.clientes.obtener(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Código que se propondría para el próximo cliente.")]
    fn clientes_siguiente_codigo(&self) -> Resultado<Codigo> {
        let codigo = self.app.clientes.siguiente_codigo().map_err(error)?;
        Ok(Json(Codigo { codigo }))
    }

    #[tool(description = "Da de alta un cliente. Valida NIF/NIE/CIF españoles, código postal y email.")]
    fn clientes_crear(&self, Parameters(p): Parameters<NuevoCliente>) -> Resultado<Cliente> {
        self.app.clientes.crear(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Sustituye los datos de un cliente existente.")]
    fn clientes_actualizar(&self, Parameters(p): Parameters<CambioCliente>) -> Resultado<Cliente> {
        self.app.clientes.actualizar(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra un cliente por su id.")]
    fn clientes_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app.clientes.borrar(p.id).map_err(error)?;
        Ok(format!("cliente {} borrado", p.id))
    }

    #[tool(description = "Calcula los totales de un documento: importe de cada línea, bases y cuotas por tipo \
        de IVA, recargo de equivalencia, retención y total. No guarda nada.")]
    fn documento_calcular(&self, Parameters(p): Parameters<Documento>) -> Resultado<Totales> {
        Ok(Json(self.app.calculo.totales(&p.lineas, &p.condiciones)))
    }

    #[tool(description = "Reparte un importe en los plazos de una forma de pago. Cada vencimiento es \
        {\"unidad\":\"meses\"|\"dias\",\"cantidad\":N} contado desde la fecha del documento.")]
    fn plazos_generar(&self, Parameters(p): Parameters<SolicitudPlazos>) -> Resultado<Listado<Plazo>> {
        let elementos = self.app.calculo.plazos(p.importe, p.fecha, &p.forma_pago);
        Ok(Json(Listado { total: elementos.len(), elementos }))
    }
}

#[tool_handler]
impl ServerHandler for ServidorFactora {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("factora", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCCIONES)
    }
}
