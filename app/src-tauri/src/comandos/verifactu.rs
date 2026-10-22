use chrono::NaiveDate;
use factora_app::{CorreccionRegistro, EstadoEnvioAutomatico, ResumenEnvioEmpresa, RegistroConProblema, ResultadoEnvioAeat, VistaPreviaEnvio};
use factora_core::declaracion::Declaracion;
use factora_core::envio_aeat::{EntornoAeat, EnvioAeat, FiltroEnvios, PaginaEnvios, SituacionRegistro};
use factora_core::verifactu::{FiltroRegistros, PaginaRegistros, RegistroFacturacion};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn registros_verifactu(estado: State<'_, Estado>, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Resultado<Vec<RegistroFacturacion>> {
    estado.app()?.verifactu.registros(desde, hasta)
}

/// Una página de registros con filtro (fechas, texto, estado ante la AEAT), los más recientes primero.
#[tauri::command]
pub fn buscar_registros_verifactu(estado: State<'_, Estado>, filtro: FiltroRegistros) -> Resultado<PaginaRegistros> {
    estado.app()?.verifactu.buscar(&filtro)
}

/// Ids de registros alterados (vacío = cadena íntegra).
#[tauri::command]
pub fn verificar_verifactu(estado: State<'_, Estado>) -> Resultado<Vec<i64>> {
    estado.app()?.verifactu.verificar()
}

/// QR tributario de una factura o tique registrado: la URL y su dibujo en SVG.
#[derive(serde::Serialize)]
pub struct QrVerifactu {
    pub url: String,
    pub svg: String,
}

#[tauri::command]
pub fn qr_verifactu(estado: State<'_, Estado>, id: i64) -> Resultado<Option<QrVerifactu>> {
    let Some(url) = estado.app()?.verifactu.url_qr(id)? else { return Ok(None) };
    let svg = factora_print::qr_svg(&url).map_err(|mensaje| factora_app::ErrorApp::NoPermitido { mensaje })?;
    Ok(Some(QrVerifactu { url, svg }))
}

/// Qué se enviaría a la AEAT (sin enviar nada).
#[tauri::command]
pub fn vista_previa_envio_aeat(estado: State<'_, Estado>, entorno: EntornoAeat, limite: Option<usize>) -> Resultado<VistaPreviaEnvio> {
    estado.app()?.envio_aeat.vista_previa(entorno, limite.unwrap_or(1000))
}

/// Envía los registros pendientes a la AEAT (solo pruebas; producción está bloqueada).
#[tauri::command]
pub async fn enviar_registros_aeat(
    estado: State<'_, Estado>,
    entorno: EntornoAeat,
    limite: Option<usize>,
    clave: Option<String>,
) -> Resultado<ResultadoEnvioAeat> {
    let app = estado.app()?;
    tauri::async_runtime::spawn_blocking(move || app.envio_aeat.enviar_pendientes(entorno, limite.unwrap_or(1000), clave.as_deref()))
        .await
        .map_err(|e| factora_app::ErrorApp::Almacenamiento { mensaje: e.to_string() })?
}

#[tauri::command]
pub fn envios_aeat(estado: State<'_, Estado>, entorno: EntornoAeat, limite: Option<usize>) -> Resultado<Vec<EnvioAeat>> {
    estado.app()?.envio_aeat.envios(entorno, limite.unwrap_or(50))
}

/// «Envíos hechos»: una página filtrada por estado, el más reciente primero.
#[tauri::command]
pub fn buscar_envios_aeat(estado: State<'_, Estado>, filtro: FiltroEnvios) -> Resultado<PaginaEnvios> {
    estado.app()?.envio_aeat.buscar_envios(&filtro)
}

#[tauri::command]
pub fn situaciones_aeat(estado: State<'_, Estado>, entorno: EntornoAeat) -> Resultado<Vec<SituacionRegistro>> {
    estado.app()?.envio_aeat.situaciones(entorno)
}

/// Declaración responsable de esta versión del programa (la norma exige que esté a la vista).
#[tauri::command]
pub fn declaracion_responsable() -> Declaracion {
    factora_app::declaracion_responsable()
}

/// Guarda la declaración responsable en un fichero: `pdf` o `txt`.
#[tauri::command]
pub fn exportar_declaracion_responsable(ruta: String, formato: String) -> Resultado<()> {
    let declaracion = factora_app::declaracion_responsable();
    let contenido = match formato.as_str() {
        "pdf" => factora_print::declaracion_pdf(&declaracion).map_err(|mensaje| factora_app::ErrorApp::NoPermitido { mensaje })?,
        "txt" => declaracion.a_texto().into_bytes(),
        otro => return Err(factora_app::ErrorApp::NoPermitido { mensaje: format!("formato no admitido: {otro}") }),
    };
    std::fs::write(&ruta, contenido)
        .map_err(|e| factora_app::ErrorApp::NoPermitido { mensaje: format!("no se puede guardar {ruta}: {e}") })
}

/// Cómo va el envío automático de la empresa abierta (el aviso permanente de la interfaz lo consulta).
#[tauri::command]
pub fn estado_envio_automatico(estado: State<'_, Estado>) -> Resultado<EstadoEnvioAutomatico> {
    estado.app()?.envio_aeat.estado_automatico(EntornoAeat::Pruebas)
}

/// Registros que la AEAT rechazó o aceptó con errores y siguen sin corregir.
#[tauri::command]
pub fn registros_con_problemas_aeat(estado: State<'_, Estado>, entorno: EntornoAeat) -> Resultado<Vec<RegistroConProblema>> {
    estado.app()?.envio_aeat.registros_con_problemas(entorno)
}

/// Subsana un registro: genera uno nuevo con la corrección, pendiente de enviar. Devuelve su id.
#[tauri::command]
pub fn subsanar_registro_aeat(
    estado: State<'_, Estado>,
    entorno: EntornoAeat,
    registro_id: i64,
    correccion: CorreccionRegistro,
) -> Resultado<RegistroFacturacion> {
    estado.app()?.envio_aeat.subsanar(entorno, registro_id, correccion)
}

/// Cómo va el envío a la AEAT de cada empresa (pantalla «Todas las empresas»). No envía nada ni
/// cambia la empresa abierta. Abre la base de cada empresa, así que va en un hilo aparte.
#[tauri::command]
pub async fn envio_todas_empresas(estado: State<'_, Estado>) -> Resultado<Vec<ResumenEnvioEmpresa>> {
    let envio = estado.envio_empresas.clone();
    tauri::async_runtime::spawn_blocking(move || envio.resumen())
        .await
        .map_err(|e| factora_app::ErrorApp::Almacenamiento { mensaje: e.to_string() })?
}
