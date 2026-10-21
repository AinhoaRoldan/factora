use factora_app::{ErrorApp, ReciboPendiente, ResultadoRemesa, ResumenRemesa, SolicitudRemesa};
use factora_core::recibos::{FiltroRecibos, RefPlazo};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use super::Resultado;
use crate::estado::Estado;

fn escribir(ruta: &str, contenido: &[u8]) -> Resultado<()> {
    std::fs::write(ruta, contenido).map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("no se pudo escribir {ruta}: {e}") })
}

/// Guarda un PDF en la carpeta temporal de la aplicación y, si se pide, lo abre con el visor del sistema.
pub fn guardar_pdf(app: &AppHandle, nombre: &str, pdf: &[u8], abrir: bool) -> Resultado<String> {
    let directorio = app.path().app_cache_dir().unwrap_or_else(|_| std::env::temp_dir()).join("impresion");
    let ruta = directorio.join(nombre);
    std::fs::create_dir_all(&directorio)
        .and_then(|()| std::fs::write(&ruta, pdf))
        .map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("no se pudo guardar el PDF: {e}") })?;
    if abrir {
        app.opener()
            .open_path(ruta.display().to_string(), None::<&str>)
            .map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("no se pudo abrir el PDF: {e}") })?;
    }
    Ok(ruta.display().to_string())
}

#[tauri::command]
pub fn recibos_pendientes(estado: State<'_, Estado>, filtro: FiltroRecibos) -> Resultado<Vec<ReciboPendiente>> {
    estado.app()?.recibos.pendientes(&filtro)
}

/// PDF con los recibos elegidos (no los marca como cobrados). Devuelve la ruta del PDF.
#[tauri::command]
pub fn imprimir_recibos(app: AppHandle, estado: State<'_, Estado>, plazos: Vec<RefPlazo>, abrir: bool) -> Resultado<String> {
    let pdf = estado.app()?.recibos.pdf(&plazos)?;
    guardar_pdf(&app, "recibos.pdf", &pdf, abrir)
}

/// Genera la remesa y escribe el XML en `ruta`; si no se puede escribir, la remesa se deshace.
#[tauri::command]
pub fn generar_remesa(estado: State<'_, Estado>, solicitud: SolicitudRemesa, ruta: String) -> Resultado<ResultadoRemesa> {
    let aplicacion = estado.app()?;
    let resultado = aplicacion.recibos.generar_remesa(&solicitud)?;
    if let Err(e) = escribir(&ruta, resultado.xml.as_bytes()) {
        aplicacion.recibos.deshacer_remesa(resultado.remesa.id)?;
        return Err(e);
    }
    Ok(resultado)
}

#[tauri::command]
pub fn listar_remesas(estado: State<'_, Estado>) -> Resultado<Vec<ResumenRemesa>> {
    estado.app()?.recibos.remesas()
}

/// Vuelve a guardar el XML de una remesa ya generada.
#[tauri::command]
pub fn guardar_xml_remesa(estado: State<'_, Estado>, id: i64, ruta: String) -> Resultado<()> {
    let remesa = estado.app()?.recibos.remesa(id)?;
    escribir(&ruta, remesa.datos.xml.as_bytes())
}

#[tauri::command]
pub fn deshacer_remesa(estado: State<'_, Estado>, id: i64) -> Resultado<ResumenRemesa> {
    estado.app()?.recibos.deshacer_remesa(id)
}

/// Identificador de acreedor SEPA que corresponde a un NIF y un sufijo (vacío = el sufijo de
/// recibos de la configuración de la empresa abierta, el que llevan las remesas).
#[tauri::command]
pub fn identificador_acreedor(estado: State<'_, Estado>, nif: String, sufijo: String) -> Resultado<String> {
    match estado.app() {
        Ok(app) => app.recibos.identificador_acreedor(&nif, &sufijo),
        Err(_) => Ok(factora_core::sepa::identificador_acreedor(&nif, &sufijo)),
    }
}
