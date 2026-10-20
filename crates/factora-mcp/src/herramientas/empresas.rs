use factora_core::empresa::{DatosEmpresa, ResumenEmpresa};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use super::{Codigo, Listado};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevaEmpresa {
    /// Datos de la empresa; si `codigo` va vacío se asigna el siguiente ("00001"…).
    pub datos: DatosEmpresa,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CodigoEmpresa {
    /// Código de 5 dígitos.
    pub codigo: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioEmpresa {
    pub datos: DatosEmpresa,
}

#[tool_router(router = r_empresas, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Lista las empresas disponibles.")]
    fn empresas_listar(&self) -> Resultado<Listado<ResumenEmpresa>> {
        self.empresas.listar().map(|e| Json(e.into())).map_err(error)
    }

    #[tool(description = "Código que se asignaría a una empresa nueva.")]
    fn empresas_siguiente_codigo(&self) -> Resultado<Codigo> {
        self.empresas.siguiente_codigo().map(|codigo| Json(Codigo { codigo })).map_err(error)
    }

    #[tool(description = "Crea una empresa y la deja abierta. Obligatorios: nombre, NIF y ejercicio.")]
    fn empresas_crear(&self, Parameters(p): Parameters<NuevaEmpresa>) -> Resultado<DatosEmpresa> {
        let app = self.empresas.crear(p.datos).map_err(error)?;
        let datos = app.empresa.obtener().map_err(error)?;
        self.cambiar_empresa(app);
        Ok(Json(datos))
    }

    #[tool(description = "Abre una empresa por su código; el resto de herramientas trabajan sobre ella.")]
    fn empresas_abrir(&self, Parameters(p): Parameters<CodigoEmpresa>) -> Resultado<DatosEmpresa> {
        let app = self.empresas.abrir(&p.codigo).map_err(error)?;
        let datos = app.empresa.obtener().map_err(error)?;
        self.cambiar_empresa(app);
        Ok(Json(datos))
    }

    #[tool(description = "Datos de la empresa abierta.")]
    fn empresa_obtener(&self) -> Resultado<DatosEmpresa> {
        self.app()?.empresa.obtener().map(Json).map_err(error)
    }

    #[tool(description = "Sustituye los datos de la empresa abierta (el código no cambia).")]
    fn empresa_actualizar(&self, Parameters(p): Parameters<CambioEmpresa>) -> Resultado<DatosEmpresa> {
        self.app()?.empresa.actualizar(p.datos).map(Json).map_err(error)
    }
}
