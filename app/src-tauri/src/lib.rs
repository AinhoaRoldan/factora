//! Aplicación de escritorio de Factora.
//!
//! Adaptador fino: abre la base de datos, guarda [`Aplicacion`] en el estado de Tauri y expone
//! los casos de uso como comandos. Ninguna regla de negocio vive aquí.

mod comandos;

use std::path::PathBuf;

use factora_app::Aplicacion;
use tauri::Manager;

/// Variable de entorno para usar otra base de datos (pruebas, varias empresas…).
const VARIABLE_BASE: &str = "FACTORA_DB";
const FICHERO_BASE: &str = "factora.sqlite";

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let ruta = ruta_base(app.handle())?;
            let base = factora_db::BaseDatos::abrir(&ruta)
                .map_err(|e| format!("no se puede abrir la base de datos {}: {e}", ruta.display()))?;
            app.manage::<Aplicacion>(factora_db::aplicacion(base));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::listar_clientes,
            comandos::obtener_cliente,
            comandos::siguiente_codigo_cliente,
            comandos::crear_cliente,
            comandos::actualizar_cliente,
            comandos::borrar_cliente,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Factora");
}

fn ruta_base(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Some(ruta) = std::env::var_os(VARIABLE_BASE).filter(|r| !r.is_empty()) {
        return Ok(PathBuf::from(ruta));
    }
    let directorio = app.path().app_data_dir()?;
    std::fs::create_dir_all(&directorio)?;
    Ok(directorio.join(FICHERO_BASE))
}
