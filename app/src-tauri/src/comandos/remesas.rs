use factora_app::{
    Devolucion, DevolucionDetallada, ErrorApp, ReciboManualDetallado, ReciboPendiente, Remesa, ResultadoFicheroDevoluciones,
    ResultadoRemesa, ResumenRemesa, SolicitudDevolucion, SolicitudRemesa,
};
use factora_core::recibos::{DatosReciboManual, FiltroRecibos, ReciboManual, RefRecibo};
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
pub fn imprimir_recibos(app: AppHandle, estado: State<'_, Estado>, plazos: Vec<RefRecibo>, abrir: bool) -> Resultado<String> {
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

/// Remesa completa (recibos incluidos y XML).
#[tauri::command]
pub fn obtener_remesa(estado: State<'_, Estado>, id: i64) -> Resultado<Remesa> {
    estado.app()?.recibos.remesa(id)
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

#[tauri::command]
pub fn recibos_manuales(estado: State<'_, Estado>) -> Resultado<Vec<ReciboManualDetallado>> {
    estado.app()?.recibos.recibos_manuales()
}

#[tauri::command]
pub fn crear_recibo_manual(estado: State<'_, Estado>, datos: DatosReciboManual) -> Resultado<ReciboManual> {
    estado.app()?.recibos.crear_recibo_manual(datos)
}

#[tauri::command]
pub fn actualizar_recibo_manual(estado: State<'_, Estado>, id: i64, datos: DatosReciboManual) -> Resultado<ReciboManual> {
    estado.app()?.recibos.actualizar_recibo_manual(id, datos)
}

#[tauri::command]
pub fn borrar_recibo_manual(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.recibos.borrar_recibo_manual(id)
}

/// Códigos de motivo SEPA con su descripción: `[["AM04", "Saldo insuficiente"], …]`.
#[tauri::command]
pub fn motivos_devolucion(estado: State<'_, Estado>) -> Resultado<Vec<(String, String)>> {
    Ok(estado.app()?.devoluciones.motivos())
}

#[tauri::command]
pub fn listar_devoluciones(estado: State<'_, Estado>) -> Resultado<Vec<DevolucionDetallada>> {
    estado.app()?.devoluciones.devoluciones()
}

#[tauri::command]
pub fn registrar_devolucion(estado: State<'_, Estado>, solicitud: SolicitudDevolucion) -> Resultado<Devolucion> {
    estado.app()?.devoluciones.registrar(solicitud)
}

/// Lee el fichero de rechazos o devoluciones del banco; con `registrar = false` solo lo analiza.
#[tauri::command]
pub fn importar_devoluciones(estado: State<'_, Estado>, ruta: String, registrar: bool) -> Resultado<ResultadoFicheroDevoluciones> {
    let xml = std::fs::read_to_string(&ruta).map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("no se pudo leer {ruta}: {e}") })?;
    estado.app()?.devoluciones.importar(&xml, registrar)
}

#[tauri::command]
pub fn anular_devolucion(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.devoluciones.anular(id)
}
