//! Importación desde FactuCont y desde CSV. La lectura de los ficheros puede tardar: se hace fuera
//! del hilo de la interfaz. La empresa importada de FactuCont no se abre sola: la interfaz muestra
//! antes el informe. El CSV se importa en la empresa abierta.

use std::sync::Arc;

use factora_app::{AnalisisFactuCont, ErrorApp, InformeCsv, InformeImportacion, OpcionesCsv, ServicioImportacion, VistaPreviaCsv};
use factora_core::importacion_csv::{CampoCsv, DestinoCsv};
use factora_import::LectorDbf;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

fn importador(estado: &Estado) -> ServicioImportacion {
    ServicioImportacion::new(estado.empresas.clone(), Arc::new(LectorDbf))
}

async fn en_segundo_plano<T: Send + 'static>(trabajo: impl FnOnce() -> Resultado<T> + Send + 'static) -> Resultado<T> {
    tauri::async_runtime::spawn_blocking(trabajo)
        .await
        .map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("la importación se ha interrumpido: {e}") })?
}

#[tauri::command]
pub async fn analizar_factucont(estado: State<'_, Estado>, carpeta: String) -> Resultado<AnalisisFactuCont> {
    let servicio = importador(&estado);
    en_segundo_plano(move || servicio.analizar(&carpeta)).await
}

#[tauri::command]
pub async fn importar_factucont(
    estado: State<'_, Estado>,
    carpeta: String,
    empresa: String,
    codigo_destino: Option<String>,
) -> Resultado<InformeImportacion> {
    let servicio = importador(&estado);
    en_segundo_plano(move || Ok(servicio.importar(&carpeta, &empresa, codigo_destino.as_deref())?.informe)).await
}

fn leer_csv(ruta: &str) -> Resultado<Vec<u8>> {
    std::fs::read(ruta.trim()).map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("no se puede leer {ruta}: {e}") })
}

#[tauri::command]
pub fn campos_csv(estado: State<'_, Estado>, destino: DestinoCsv) -> Resultado<Vec<CampoCsv>> {
    Ok(estado.app()?.importacion_csv.campos(destino))
}

#[tauri::command]
pub async fn analizar_csv(estado: State<'_, Estado>, ruta: String, opciones: OpcionesCsv) -> Resultado<VistaPreviaCsv> {
    let app = estado.app()?;
    en_segundo_plano(move || app.importacion_csv.analizar(&leer_csv(&ruta)?, &opciones)).await
}

#[tauri::command]
pub async fn importar_csv(estado: State<'_, Estado>, ruta: String, opciones: OpcionesCsv) -> Resultado<InformeCsv> {
    let app = estado.app()?;
    en_segundo_plano(move || app.importacion_csv.importar(&leer_csv(&ruta)?, &opciones)).await
}
