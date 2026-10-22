use factora_app::ResultadoEnvio;
use factora_core::correo::{ConfiguracionCorreo, DatosMensaje, EstadoMensaje, Mensaje, PlantillaCorreo};
use factora_core::documento::TipoDocumento;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn configuracion_correo(estado: State<'_, Estado>) -> Resultado<ConfiguracionCorreo> {
    estado.app()?.correo.configuracion()
}

#[tauri::command]
pub fn configurar_correo(estado: State<'_, Estado>, configuracion: ConfiguracionCorreo) -> Resultado<ConfiguracionCorreo> {
    estado.app()?.correo.guardar_configuracion(configuracion)
}

#[tauri::command]
pub fn enviar_documento_correo(estado: State<'_, Estado>, id: i64, para: Option<Vec<String>>) -> Resultado<Mensaje> {
    estado.app()?.correo.redactar_documento(id, para)
}

#[tauri::command]
pub fn redactar_correo(estado: State<'_, Estado>, datos: DatosMensaje) -> Resultado<Mensaje> {
    estado.app()?.correo.redactar(datos)
}

#[tauri::command]
pub fn mensajes_correo(estado: State<'_, Estado>, filtro: Option<EstadoMensaje>, texto: Option<String>) -> Resultado<Vec<Mensaje>> {
    estado.app()?.correo.buscar_mensajes(filtro, texto.as_deref())
}

#[tauri::command]
pub fn enviar_pendientes_correo(estado: State<'_, Estado>) -> Resultado<ResultadoEnvio> {
    estado.app()?.correo.enviar_pendientes()
}

#[tauri::command]
pub fn borrar_mensaje_correo(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.correo.borrar(id)
}

#[tauri::command]
pub fn plantilla_correo(estado: State<'_, Estado>, tipo: TipoDocumento) -> Resultado<PlantillaCorreo> {
    estado.app()?.correo.plantilla(tipo)
}

#[tauri::command]
pub fn guardar_plantilla_correo(estado: State<'_, Estado>, tipo: TipoDocumento, plantilla: Option<PlantillaCorreo>) -> Resultado<()> {
    estado.app()?.correo.guardar_plantilla(tipo, plantilla)
}
