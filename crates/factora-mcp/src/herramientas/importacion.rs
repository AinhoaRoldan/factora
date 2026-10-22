use std::sync::Arc;

use factora_app::{
    AnalisisFactuCont, ErrorApp, Importacion, InformeCsv, InformeImportacion, InformeImportacionMasiva, OpcionesCsv,
    OpcionesImportacionMasiva, ServicioImportacion, VistaPreviaCsv, sin_progreso,
};
use factora_core::importacion_csv::{CampoCsv, DestinoCsv};
use factora_core::validacion::ErrorCampo;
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

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FicheroCsv {
    /// Ruta del fichero CSV (la primera fila es la cabecera con los nombres de las columnas).
    #[serde(default)]
    pub ruta: Option<String>,
    /// O el contenido del CSV como texto, en lugar de la ruta.
    #[serde(default)]
    pub contenido: Option<String>,
    #[serde(flatten)]
    pub opciones: OpcionesCsv,
}

impl FicheroCsv {
    fn bytes(&self) -> Result<Vec<u8>, String> {
        let falta = |mensaje: String| error(ErrorApp::Validacion { errores: vec![ErrorCampo { campo: "ruta", mensaje }] });
        match (&self.ruta, &self.contenido) {
            (_, Some(texto)) => Ok(texto.as_bytes().to_vec()),
            (Some(ruta), None) => std::fs::read(ruta.trim()).map_err(|e| falta(format!("no se puede leer {ruta}: {e}"))),
            (None, None) => Err(falta("indica la ruta del fichero CSV o su contenido".into())),
        }
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DestinoCampos {
    pub destino: DestinoCsv,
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

    #[tool(description = "Importa TODAS las empresas de una carpeta de FactuCont (o las indicadas en `empresas`, por su \
        código de FactuCont), cada una en una empresa nueva de Factora, igual que importacion_ejecutar. Las que ya \
        existen en Factora con el mismo NIF se saltan (salvo incluir_existentes: true) y un fallo en una no detiene a \
        las demás. Devuelve un informe por empresa con cifras (registros, omitidos, descuadres, avisos). Ninguna queda abierta.")]
    fn importacion_ejecutar_todas(&self, Parameters(p): Parameters<OpcionesImportacionMasiva>) -> Resultado<InformeImportacionMasiva> {
        self.importador().importar_todas(&p, &sin_progreso).map(Json).map_err(error)
    }

    #[tool(description = "Campos de Factora a los que puede ir una columna de un CSV según el destino (clientes, \
        proveedores, articulos o formas_pago), con su nombre visible y si son obligatorios.")]
    fn importacion_csv_campos(&self, Parameters(p): Parameters<DestinoCampos>) -> Resultado<Vec<CampoCsv>> {
        Ok(Json(self.app()?.importacion_csv.campos(p.destino)))
    }

    #[tool(description = "Analiza un CSV para importarlo en la empresa abierta SIN guardar nada: codificación y \
        separador detectados, campo de Factora asignado a cada columna (por su nombre, con sinónimos y los nombres de \
        campo de FactuCont), qué se haría con cada fila (nueva, actualiza, salta o rechazada con el motivo) y un \
        resumen. Opciones: destino, separador (; , o tabulador), codificacion (utf8 o windows1252), columnas (campo \
        de cada columna en orden, \"\" = no importar) y existentes (saltar o actualizar, por código; por nombre en \
        las formas de pago).")]
    fn importacion_csv_analizar(&self, Parameters(p): Parameters<FicheroCsv>) -> Resultado<VistaPreviaCsv> {
        let bytes = p.bytes()?;
        self.app()?.importacion_csv.analizar(&bytes, &p.opciones).map(Json).map_err(error)
    }

    #[tool(description = "Importa un CSV en la empresa abierta con las mismas opciones que importacion_csv_analizar: \
        da de alta las filas nuevas y actualiza o salta las existentes. Devuelve el resumen, las filas rechazadas con \
        su motivo y las que entraron con algún aviso.")]
    fn importacion_csv_ejecutar(&self, Parameters(p): Parameters<FicheroCsv>) -> Resultado<InformeCsv> {
        let bytes = p.bytes()?;
        self.app()?.importacion_csv.importar(&bytes, &p.opciones).map(Json).map_err(error)
    }
}
