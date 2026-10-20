use factora_core::documento::TipoDocumento;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use super::Resultado;
use crate::estado::Estado;

/// Genera el PDF del documento en la carpeta temporal de la aplicación y, si se pide, lo abre
/// con el visor del sistema (desde donde se imprime). Devuelve la ruta del PDF.
#[tauri::command]
pub fn imprimir_documento(app: AppHandle, estado: State<'_, Estado>, id: i64, copias: u32, abrir: bool) -> Resultado<String> {
    let aplicacion = estado.app()?;
    let pdf = aplicacion.impresion.documento_pdf(id, copias)?;
    let numero = aplicacion.documentos.obtener(id)?.numero_visible().replace('/', "-");
    let directorio = app.path().app_cache_dir().unwrap_or_else(|_| std::env::temp_dir()).join("impresion");
    let ruta = directorio.join(format!("{numero}.pdf"));
    std::fs::create_dir_all(&directorio)
        .and_then(|()| std::fs::write(&ruta, pdf))
        .map_err(|e| factora_app::ErrorApp::Almacenamiento { mensaje: format!("no se pudo guardar el PDF: {e}") })?;
    if abrir {
        app.opener()
            .open_path(ruta.display().to_string(), None::<&str>)
            .map_err(|e| factora_app::ErrorApp::Almacenamiento { mensaje: format!("no se pudo abrir el PDF: {e}") })?;
    }
    Ok(ruta.display().to_string())
}

#[tauri::command]
pub fn plantilla_impresion(estado: State<'_, Estado>, tipo: TipoDocumento) -> Resultado<String> {
    estado.app()?.impresion.plantilla(tipo)
}

#[tauri::command]
pub fn guardar_plantilla_impresion(estado: State<'_, Estado>, tipo: TipoDocumento, contenido: String) -> Resultado<()> {
    estado.app()?.impresion.guardar_plantilla(tipo, &contenido)
}

#[tauri::command]
pub fn restablecer_plantilla_impresion(estado: State<'_, Estado>, tipo: TipoDocumento) -> Resultado<()> {
    estado.app()?.impresion.restablecer_plantilla(tipo)
}

/// Vista previa de una plantilla sin guardarla (con el documento `id` o uno de ejemplo): escribe
/// el PDF en la carpeta temporal de la aplicación y lo abre con el visor del sistema.
#[tauri::command]
pub fn vista_previa_plantilla(
    app: AppHandle,
    estado: State<'_, Estado>,
    tipo: TipoDocumento,
    contenido: String,
    id: Option<i64>,
) -> Resultado<String> {
    let pdf = estado.app()?.impresion.vista_previa(tipo, &contenido, id)?;
    let directorio = app.path().app_cache_dir().unwrap_or_else(|_| std::env::temp_dir()).join("impresion");
    let nombre = format!("{tipo:?}").to_lowercase();
    let ruta = directorio.join(format!("vista-previa-{nombre}.pdf"));
    std::fs::create_dir_all(&directorio)
        .and_then(|()| std::fs::write(&ruta, pdf))
        .map_err(|e| factora_app::ErrorApp::Almacenamiento { mensaje: format!("no se pudo guardar el PDF: {e}") })?;
    abrir_fichero(app, ruta.display().to_string())?;
    Ok(ruta.display().to_string())
}

/// Abre un fichero (PDF exportado…) con la aplicación predeterminada del sistema.
#[tauri::command]
pub fn abrir_fichero(app: AppHandle, ruta: String) -> Resultado<()> {
    app.opener()
        .open_path(ruta, None::<&str>)
        .map_err(|e| factora_app::ErrorApp::Almacenamiento { mensaje: format!("no se pudo abrir el fichero: {e}") })
}
