//! Servidor MCP: estado de la sesión (empresa abierta) y unión de las herramientas de cada módulo.
//! Las herramientas viven en `herramientas/<módulo>.rs`, una por caso de uso y sin lógica propia.

use std::sync::{Arc, RwLock};

use factora_app::{Aplicacion, EnvioMultiempresa, ErrorApp, GestorCertificados, GestorEmpresas, RelojSistema};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Json;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, tool_handler};

const INSTRUCCIONES: &str = "Factora es un programa de facturación para España (clon funcional de FactuCont). \
Primero abre una empresa (empresas_listar / empresas_abrir, o empresas_crear); el resto de herramientas \
trabajan sobre la empresa abierta. Los importes y porcentajes son decimales (número o texto, p. ej. \
\"10.333\"); las fechas, AAAA-MM-DD. Los errores devuelven un JSON con el campo `tipo` (validacion, \
duplicado, no_encontrado, sin_empresa, no_permitido, almacenamiento).";

pub(crate) type Resultado<T> = Result<Json<T>, String>;

pub(crate) fn error(e: ErrorApp) -> String {
    serde_json::to_string(&e).unwrap_or_else(|_| e.to_string())
}

#[derive(Clone)]
pub struct ServidorFactora {
    pub(crate) empresas: GestorEmpresas,
    pub(crate) certificados: GestorCertificados,
    /// Envío a la AEAT de todas las empresas (guarda su planificación entre llamadas).
    pub(crate) envio_empresas: EnvioMultiempresa,
    abierta: Arc<RwLock<Option<Aplicacion>>>,
    #[allow(dead_code, reason = "lo usa la macro tool_handler")]
    tool_router: ToolRouter<Self>,
}

impl ServidorFactora {
    pub fn new(empresas: GestorEmpresas, certificados: GestorCertificados, abierta: Option<Aplicacion>) -> Self {
        let tool_router = Self::r_empresas()
            + Self::r_clientes()
            + Self::r_documentos()
            + Self::r_calculo()
            + Self::r_impresion()
            + Self::r_verifactu()
            + Self::r_informes()
            + Self::r_correo()
            + Self::r_articulos()
            + Self::r_avisos()
            + Self::r_proveedores()
            + Self::r_agentes()
            + Self::r_catalogos()
            + Self::r_edicion()
            + Self::r_fiscal()
            + Self::r_bancos()
            + Self::r_utilidades()
            + Self::r_configuracion()
            + Self::r_codigo_barras()
            + Self::r_importacion()
            + Self::r_remesas()
            + Self::r_etiquetas()
            + Self::r_variantes()
            + Self::r_trazabilidad()
            + Self::r_certificados()
            + Self::r_multiempresa();
        let envio_empresas = EnvioMultiempresa::new(empresas.clone(), Arc::new(RelojSistema));
        Self { empresas, certificados, envio_empresas, abierta: Arc::new(RwLock::new(abierta)), tool_router }
    }

    /// Casos de uso de la empresa abierta.
    pub(crate) fn app(&self) -> Result<Aplicacion, String> {
        self.abierta.read().unwrap_or_else(|e| e.into_inner()).clone().ok_or_else(|| error(ErrorApp::SinEmpresa))
    }

    pub(crate) fn cambiar_empresa(&self, app: Aplicacion) {
        *self.abierta.write().unwrap_or_else(|e| e.into_inner()) = Some(app);
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ServidorFactora {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("factora", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCCIONES)
    }
}
