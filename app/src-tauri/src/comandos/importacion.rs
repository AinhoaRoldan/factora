//! Importación desde FactuCont. La lectura de los ficheros puede tardar: se hace fuera del hilo
//! de la interfaz. La empresa importada no se abre sola: la interfaz muestra antes el informe.

use std::sync::Arc;

use factora_app::{AnalisisFactuCont, ErrorApp, InformeImportacion, ServicioImportacion};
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
