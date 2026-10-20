use factora_app::{EtiquetaArticuloElegida, EtiquetaCorrespondencia, SolicitudCorrespondencia, SolicitudEtiquetasArticulos};
use tauri::{AppHandle, State};

use super::Resultado;
use super::remesas::guardar_pdf;
use crate::estado::Estado;

#[tauri::command]
pub fn etiquetas_correspondencia(estado: State<'_, Estado>, solicitud: SolicitudCorrespondencia) -> Resultado<Vec<EtiquetaCorrespondencia>> {
    estado.app()?.etiquetas.correspondencia(&solicitud)
}

#[tauri::command]
pub fn etiquetas_articulos(estado: State<'_, Estado>, solicitud: SolicitudEtiquetasArticulos) -> Resultado<Vec<EtiquetaArticuloElegida>> {
    estado.app()?.etiquetas.articulos(&solicitud)
}

/// PDF de etiquetas de correspondencia; devuelve su ruta y, si se pide, lo abre.
#[tauri::command]
pub fn imprimir_etiquetas_correspondencia(
    app: AppHandle,
    estado: State<'_, Estado>,
    solicitud: SolicitudCorrespondencia,
    abrir: bool,
) -> Resultado<String> {
    let pdf = estado.app()?.etiquetas.correspondencia_pdf(&solicitud)?;
    guardar_pdf(&app, "etiquetas-correspondencia.pdf", &pdf, abrir)
}

/// PDF de etiquetas de artículos; devuelve su ruta y, si se pide, lo abre.
#[tauri::command]
pub fn imprimir_etiquetas_articulos(
    app: AppHandle,
    estado: State<'_, Estado>,
    solicitud: SolicitudEtiquetasArticulos,
    abrir: bool,
) -> Resultado<String> {
    let pdf = estado.app()?.etiquetas.articulos_pdf(&solicitud)?;
    guardar_pdf(&app, "etiquetas-articulos.pdf", &pdf, abrir)
}
