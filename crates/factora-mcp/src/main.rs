//! Servidor MCP de Factora por entrada/salida estándar.
//!
//! Uso: `factora-mcp [--db RUTA]`. Sin `--db` usa `FACTORA_DB` o, en su defecto, la misma base
//! de datos que la aplicación de escritorio, de modo que el agente y el usuario ven los mismos datos.

use std::path::PathBuf;

use rmcp::ServiceExt;

/// Mismo identificador que la aplicación Tauri (`tauri.conf.json`).
const IDENTIFICADOR: &str = "es.factora.app";
const FICHERO: &str = "factora.sqlite";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ruta = ruta_base_datos()?;
    if let Some(directorio) = ruta.parent() {
        std::fs::create_dir_all(directorio)?;
    }
    eprintln!("factora-mcp: base de datos {}", ruta.display());

    let app = factora_db::aplicacion(factora_db::BaseDatos::abrir(&ruta)?);
    let servicio = factora_mcp::ServidorFactora::new(app).serve(rmcp::transport::stdio()).await?;
    servicio.waiting().await?;
    Ok(())
}

fn ruta_base_datos() -> Result<PathBuf, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {}
        [opcion, ruta] if opcion == "--db" => return Ok(PathBuf::from(ruta)),
        [opcion] if opcion == "-h" || opcion == "--help" => {
            println!("factora-mcp [--db RUTA]   (también FACTORA_DB)");
            std::process::exit(0);
        }
        _ => return Err(format!("argumentos no válidos: {}", args.join(" "))),
    }
    if let Some(ruta) = std::env::var_os("FACTORA_DB") {
        return Ok(PathBuf::from(ruta));
    }
    directorio_datos()
        .map(|d| d.join(IDENTIFICADOR).join(FICHERO))
        .ok_or_else(|| "no se encuentra el directorio de datos del usuario; usa --db".into())
}

/// Directorio de datos de aplicación, el mismo que usa Tauri para `app_data_dir`.
fn directorio_datos() -> Option<PathBuf> {
    let var = |nombre| std::env::var_os(nombre).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    }
}
