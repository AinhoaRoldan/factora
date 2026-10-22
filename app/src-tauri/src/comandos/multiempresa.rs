//! Operaciones sobre varias empresas a la vez (gestoría). Duran segundos o minutos: se hacen fuera
//! del hilo de la interfaz y avisan de su avance con el evento `avance-multiempresa`
//! (`{ tarea, hecho, total, empresa }`). Solo se permite una a la vez; ninguna toca la empresa abierta.

use std::sync::Arc;

use factora_app::{
    Avance, ErrorApp, GestorEmpresas, InformeCierre, InformeCopiaConfiguracion, InformeCopiaMasiva, InformeEmpresasCsv,
    InformeImpuestos, InformeImportacionMasiva, OpcionesEmpresasCsv, OpcionesImportacionMasiva, ServicioImportacion,
    SolicitudCierre, SolicitudCopiaConfiguracion, SolicitudImpuestos, VistaPreviaEmpresasCsv,
};
use factora_core::copias_programadas::AjustesCopias;
use factora_core::importacion_csv::CampoCsv;
use factora_import::LectorDbf;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use super::Resultado;
use crate::estado::Estado;

/// Evento que recibe la interfaz mientras avanza una operación.
#[derive(Clone, Serialize)]
struct EventoAvance {
    tarea: &'static str,
    hecho: usize,
    total: usize,
    empresa: String,
}

/// Ejecuta `trabajo` en un hilo aparte, con el cerrojo de operaciones masivas y emitiendo el avance.
async fn ejecutar<T: Send + 'static>(
    app: AppHandle,
    estado: &Estado,
    tarea: &'static str,
    trabajo: impl FnOnce(GestorEmpresas, &dyn Fn(&Avance)) -> Resultado<T> + Send + 'static,
) -> Resultado<T> {
    let gestor = estado.empresas.clone();
    let cerrojo = Arc::clone(&estado.masiva);
    tauri::async_runtime::spawn_blocking(move || {
        let Ok(_en_marcha) = cerrojo.try_lock() else {
            return Err(ErrorApp::NoPermitido { mensaje: "hay otra operación sobre varias empresas en marcha: espera a que termine".into() });
        };
        let emitir = |a: &Avance| {
            let _ = app.emit("avance-multiempresa", EventoAvance { tarea, hecho: a.hecho, total: a.total, empresa: a.empresa.clone() });
        };
        trabajo(gestor, &emitir)
    })
    .await
    .map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("la operación se ha interrumpido: {e}") })?
}

fn leer_csv(ruta: &str) -> Resultado<Vec<u8>> {
    std::fs::read(ruta.trim()).map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("no se puede leer {ruta}: {e}") })
}

#[tauri::command]
pub async fn copiar_todas_empresas(app: AppHandle, estado: State<'_, Estado>, empresas: Option<Vec<String>>) -> Resultado<InformeCopiaMasiva> {
    ejecutar(app, &estado, "copias", move |g, p| g.copiar_todas(empresas.as_deref(), p)).await
}

#[tauri::command]
pub fn ajustes_copias(estado: State<'_, Estado>) -> Resultado<AjustesCopias> {
    estado.empresas.ajustes_copias()
}

#[tauri::command]
pub fn guardar_ajustes_copias(estado: State<'_, Estado>, ajustes: AjustesCopias) -> Resultado<AjustesCopias> {
    estado.empresas.guardar_ajustes_copias(ajustes)
}

/// «Hacer ahora la copia programada» (sin esperar a la hora).
#[tauri::command]
pub async fn ejecutar_copia_programada(app: AppHandle, estado: State<'_, Estado>) -> Resultado<InformeCopiaMasiva> {
    let informe = ejecutar(app, &estado, "copias", |g, p| {
        g.ejecutar_copia_programada(chrono::Local::now().naive_local(), true, p)
    })
    .await?;
    informe.ok_or_else(|| ErrorApp::NoPermitido { mensaje: "no se ha hecho ninguna copia".into() })
}

#[tauri::command]
pub fn campos_csv_empresas(estado: State<'_, Estado>) -> Vec<CampoCsv> {
    estado.empresas.campos_csv_empresas()
}

#[tauri::command]
pub async fn analizar_csv_empresas(app: AppHandle, estado: State<'_, Estado>, ruta: String, opciones: OpcionesEmpresasCsv) -> Resultado<VistaPreviaEmpresasCsv> {
    ejecutar(app, &estado, "csv-empresas", move |g, _| g.analizar_csv_empresas(&leer_csv(&ruta)?, &opciones)).await
}

#[tauri::command]
pub async fn importar_csv_empresas(app: AppHandle, estado: State<'_, Estado>, ruta: String, opciones: OpcionesEmpresasCsv) -> Resultado<InformeEmpresasCsv> {
    ejecutar(app, &estado, "csv-empresas", move |g, p| g.importar_csv_empresas(&leer_csv(&ruta)?, &opciones, p)).await
}

#[tauri::command]
pub async fn importar_todas_factucont(app: AppHandle, estado: State<'_, Estado>, opciones: OpcionesImportacionMasiva) -> Resultado<InformeImportacionMasiva> {
    ejecutar(app, &estado, "factucont", move |g, p| ServicioImportacion::new(g, Arc::new(LectorDbf)).importar_todas(&opciones, p)).await
}

#[tauri::command]
pub async fn impuestos_pendientes(app: AppHandle, estado: State<'_, Estado>, solicitud: SolicitudImpuestos) -> Resultado<InformeImpuestos> {
    ejecutar(app, &estado, "impuestos", move |g, p| g.impuestos_pendientes(&solicitud, p)).await
}

#[tauri::command]
pub async fn cerrar_ejercicio_en_empresas(app: AppHandle, estado: State<'_, Estado>, solicitud: SolicitudCierre) -> Resultado<InformeCierre> {
    ejecutar(app, &estado, "cierre", move |g, p| g.cerrar_ejercicio_en(&solicitud, p)).await
}

#[tauri::command]
pub async fn copiar_configuracion(app: AppHandle, estado: State<'_, Estado>, solicitud: SolicitudCopiaConfiguracion) -> Resultado<InformeCopiaConfiguracion> {
    ejecutar(app, &estado, "configuracion", move |g, p| g.copiar_configuracion(&solicitud, p)).await
}
