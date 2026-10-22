use factora_app::ResultadoEnvio;
use factora_core::correo::{ConfiguracionCorreo, DatosMensaje, EstadoMensaje, Mensaje, PlantillaCorreo};
use factora_core::documento::TipoDocumento;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use super::{Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Configuracion {
    pub configuracion: ConfiguracionCorreo,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EnvioDocumento {
    pub id: i64,
    /// Destinatarios; por defecto el correo de la ficha del cliente.
    #[serde(default)]
    pub para: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct PorEstado {
    #[serde(default)]
    pub estado: Option<EstadoMensaje>,
    /// Texto a buscar en los destinatarios (para y copia) o en el asunto.
    #[serde(default)]
    pub texto: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoMensaje {
    pub datos: DatosMensaje,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Plantilla {
    pub tipo: TipoDocumento,
    /// Campos: {documento} {numero} {fecha} {total} {cliente} {empresa}. `null` restablece la incorporada.
    #[serde(default)]
    pub plantilla: Option<PlantillaCorreo>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorTipo {
    pub tipo: TipoDocumento,
}

#[tool_router(router = r_correo, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Configuración de envío de correo (modo smtp o carpeta, servidor, remitente, firma).")]
    fn correo_configuracion(&self) -> Resultado<ConfiguracionCorreo> {
        self.app()?.correo.configuracion().map(Json).map_err(error)
    }

    #[tool(description = "Guarda la configuración de correo. Modo \"carpeta\" escribe .eml en una carpeta en lugar de enviar.")]
    fn correo_configurar(&self, Parameters(p): Parameters<Configuracion>) -> Resultado<ConfiguracionCorreo> {
        self.app()?.correo.guardar_configuracion(p.configuracion).map(Json).map_err(error)
    }

    #[tool(description = "Prepara en la bandeja de salida el envío de un documento en PDF a su cliente.")]
    fn correo_documento(&self, Parameters(p): Parameters<EnvioDocumento>) -> Resultado<Mensaje> {
        self.app()?.correo.redactar_documento(p.id, p.para).map(Json).map_err(error)
    }

    #[tool(description = "Nuevo mensaje libre en la bandeja de salida.")]
    fn correo_redactar(&self, Parameters(p): Parameters<NuevoMensaje>) -> Resultado<Mensaje> {
        self.app()?.correo.redactar(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Mensajes de la bandeja (pendiente, enviado, error), los más recientes primero. Con `texto` solo los que \
        lo contienen en un destinatario (para o copia) o en el asunto.")]
    fn correo_mensajes(&self, Parameters(p): Parameters<PorEstado>) -> Resultado<Listado<Mensaje>> {
        self.app()?.correo.buscar_mensajes(p.estado, p.texto.as_deref()).map(|m| Json(m.into())).map_err(error)
    }

    #[tool(description = "Envía los mensajes pendientes o con error; anota el resultado en cada uno.")]
    fn correo_enviar_pendientes(&self) -> Resultado<ResultadoEnvio> {
        self.app()?.correo.enviar_pendientes().map(Json).map_err(error)
    }

    #[tool(description = "Borra un mensaje de la bandeja.")]
    fn correo_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.correo.borrar(p.id).map_err(error)?;
        Ok(format!("mensaje {} borrado", p.id))
    }

    #[tool(description = "Plantilla de asunto y cuerpo para enviar un tipo de documento.")]
    fn correo_plantilla(&self, Parameters(p): Parameters<PorTipo>) -> Resultado<PlantillaCorreo> {
        self.app()?.correo.plantilla(p.tipo).map(Json).map_err(error)
    }

    #[tool(description = "Guarda (o restablece con null) la plantilla de correo de un tipo de documento.")]
    fn correo_guardar_plantilla(&self, Parameters(p): Parameters<Plantilla>) -> Result<String, String> {
        self.app()?.correo.guardar_plantilla(p.tipo, p.plantilla).map_err(error)?;
        Ok("plantilla guardada".into())
    }
}
