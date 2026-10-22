//! Servidor MCP de Factora por entrada/salida estándar.
//!
//! Uso: `factora-mcp [--datos DIR] [--empresa CODIGO]`. `DIR` es el directorio de empresas
//! (también `FACTORA_DATOS`); por defecto el mismo que usa la aplicación de escritorio, de modo
//! que el agente y el usuario ven los mismos datos. Si solo hay una empresa se abre sola.

use std::path::PathBuf;
use std::sync::Arc;

use factora_app::GestorEmpresas;
use factora_db::AlmacenSqlite;
use rmcp::ServiceExt;

/// Mismo identificador que la aplicación Tauri (`tauri.conf.json`).
const IDENTIFICADOR: &str = "es.factora.app";

struct Opciones {
    datos: Option<PathBuf>,
    empresa: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let opciones = opciones()?;
    let directorio = opciones
        .datos
        .or_else(|| std::env::var_os("FACTORA_DATOS").map(PathBuf::from))
        .or_else(|| directorio_datos().map(|d| d.join(IDENTIFICADOR).join("empresas")))
        .ok_or("no se encuentra el directorio de datos del usuario; usa --datos")?;
    eprintln!("factora-mcp: empresas en {}", directorio.display());

    let certificados = factora_certificados::gestor(directorio.join("certificados"))?;
    let empresas = GestorEmpresas::new(Arc::new(AlmacenSqlite::new(&directorio)?))
        .con_maquetador(Arc::new(factora_print::MaquetadorTypst))
        .con_enviador_correo(Arc::new(factora_correo::EnviadorLettre))
        .con_envio_aeat(certificados.clone(), Arc::new(factora_aeat::ClienteHttpsAeat::new()));
    let codigo = match opciones.empresa {
        Some(codigo) => Some(codigo),
        None => match empresas.listar().map_err(|e| e.to_string())?.as_slice() {
            [unica] => Some(unica.codigo.clone()),
            _ => None,
        },
    };
    let abierta = codigo.map(|c| empresas.abrir(&c)).transpose().map_err(|e| e.to_string())?;

    let servicio = factora_mcp::ServidorFactora::new(empresas, certificados, abierta).serve(rmcp::transport::stdio()).await?;
    servicio.waiting().await?;
    Ok(())
}

fn opciones() -> Result<Opciones, String> {
    let mut opciones = Opciones { datos: None, empresa: None };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut valor = || args.next().ok_or_else(|| format!("falta el valor de {arg}"));
        match arg.as_str() {
            "--datos" => opciones.datos = Some(PathBuf::from(valor()?)),
            "--empresa" => opciones.empresa = Some(valor()?),
            "-h" | "--help" => {
                println!("factora-mcp [--datos DIR] [--empresa CODIGO]   (también FACTORA_DATOS)");
                std::process::exit(0);
            }
            otro => return Err(format!("argumento desconocido: {otro}")),
        }
    }
    Ok(opciones)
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
