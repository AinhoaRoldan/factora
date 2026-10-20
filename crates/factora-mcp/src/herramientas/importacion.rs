use std::sync::Arc;

use factora_app::{AnalisisFactuCont, Importacion, InformeImportacion, ServicioImportacion};
use factora_import::LectorDbf;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CarpetaFactuCont {
    /// Carpeta de datos de FactuCont: la que contiene EMPRESA.dbf (p. ej. C:\Binarema\FC5). También
    /// vale la carpeta superior o la de una empresa.
    pub carpeta: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportarFactuCont {
    /// Carpeta de datos de FactuCont.
    pub carpeta: String,
    /// Código de la empresa en FactuCont ("00001").
    pub empresa: String,
    /// Código de la empresa nueva de Factora; por omisión, el mismo si está libre o el siguiente.
    #[serde(default)]
    pub codigo_destino: Option<String>,
}

impl ServidorFactora {
    fn importador(&self) -> ServicioImportacion {
        ServicioImportacion::new(self.empresas.clone(), Arc::new(LectorDbf))
    }
}

#[tool_router(router = r_importacion, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Analiza una carpeta de FactuCont 5: empresas que contiene, registros de cada tabla \
        (vigentes y borrados) y avisos de lo que no se importará.")]
    fn importacion_analizar(&self, Parameters(p): Parameters<CarpetaFactuCont>) -> Resultado<AnalisisFactuCont> {
        self.importador().analizar(&p.carpeta).map(Json).map_err(error)
    }

    #[tool(description = "Importa una empresa de FactuCont en una empresa NUEVA de Factora (que queda abierta): \
        empresa, configuración, formas de pago, familias, rutas, agentes, clientes, proveedores, artículos y todos \
        los documentos con sus líneas y plazos. Las facturas entran emitidas y sin registros Veri*factu nuevos. \
        Devuelve el informe: importados, omitidos (con el motivo), descuadres entre las bases de FactuCont y el \
        cálculo de Factora, y avisos.")]
    fn importacion_ejecutar(&self, Parameters(p): Parameters<ImportarFactuCont>) -> Resultado<InformeImportacion> {
        let Importacion { app, informe } =
            self.importador().importar(&p.carpeta, &p.empresa, p.codigo_destino.as_deref()).map_err(error)?;
        self.cambiar_empresa(app);
        Ok(Json(informe))
    }
}
