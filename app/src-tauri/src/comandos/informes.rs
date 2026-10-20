use factora_app::{DescripcionInforme, SolicitudInforme};
use factora_core::informes::Informe;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn catalogo_informes(estado: State<'_, Estado>) -> Resultado<Vec<DescripcionInforme>> {
    Ok(estado.app()?.informes.catalogo())
}

#[tauri::command]
pub fn generar_informe(estado: State<'_, Estado>, solicitud: SolicitudInforme) -> Resultado<Informe> {
    estado.app()?.informes.generar(&solicitud)
}

/// Escribe el informe en `ruta` como PDF o CSV según la extensión.
#[tauri::command]
pub fn exportar_informe(estado: State<'_, Estado>, solicitud: SolicitudInforme, ruta: String) -> Resultado<()> {
    let app = estado.app()?;
    let informe = app.informes.generar(&solicitud)?;
    let contenido = if ruta.to_lowercase().ends_with(".csv") { informe.csv().into_bytes() } else { app.impresion.informe_pdf(&informe)? };
    std::fs::write(&ruta, contenido)
        .map_err(|e| factora_app::ErrorApp::Almacenamiento { mensaje: format!("no se pudo escribir {ruta}: {e}") })
}
