//! Aplicación de escritorio de Factora.
//!
//! Adaptador fino: prepara el almacén de empresas, guarda el [`Estado`] en Tauri y expone los
//! casos de uso como comandos. Ninguna regla de negocio vive aquí.

mod comandos;
mod estado;

use std::path::PathBuf;
use std::sync::Arc;

use factora_app::GestorEmpresas;
use factora_db::AlmacenSqlite;
use tauri::Manager;

use crate::comandos::{clientes, documentos, empresas, fiscal};
use crate::estado::Estado;

/// Variable de entorno para usar otro directorio de empresas (pruebas…). La misma que el MCP.
const VARIABLE_DATOS: &str = "FACTORA_DATOS";

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let datos = app.path().app_data_dir()?;
            let directorio = std::env::var_os(VARIABLE_DATOS)
                .filter(|r| !r.is_empty())
                .map_or_else(|| datos.join("empresas"), PathBuf::from);
            let almacen = AlmacenSqlite::new(&directorio)
                .map_err(|e| format!("no se puede preparar el directorio de empresas {}: {e}", directorio.display()))?;
            let ultima = directorio.join("ultima-empresa");
            app.manage(Estado::new(GestorEmpresas::new(Arc::new(almacen)), ultima));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            empresas::listar_empresas,
            empresas::siguiente_codigo_empresa,
            empresas::crear_empresa,
            empresas::abrir_empresa,
            empresas::cerrar_empresa,
            empresas::empresa_actual,
            empresas::actualizar_empresa,
            clientes::listar_clientes,
            clientes::obtener_cliente,
            clientes::siguiente_codigo_cliente,
            clientes::crear_cliente,
            clientes::actualizar_cliente,
            clientes::borrar_cliente,
            documentos::listar_documentos,
            documentos::obtener_documento,
            documentos::crear_documento,
            documentos::actualizar_documento,
            documentos::emitir_documento,
            documentos::borrar_documento,
            documentos::anular_documento,
            documentos::convertir_documentos,
            documentos::rectificar_documento,
            documentos::marcar_plazo,
            documentos::recibir_pedido,
            documentos::series_documento,
            documentos::propuesta_cliente,
            documentos::calcular_totales,
            fiscal::libro_fiscal,
            fiscal::modelo_303,
            fiscal::guardar_303,
            fiscal::modelo_130,
            fiscal::guardar_130,
            fiscal::liquidaciones_fiscales,
            fiscal::borrar_liquidacion,
            fiscal::modelo_111,
            fiscal::modelo_115,
            fiscal::modelo_347,
            fiscal::terceros_superan,
            fiscal::modelo_390,
            fiscal::modelo_180,
            fiscal::modelo_190,
            fiscal::reordenar_gastos,
            fiscal::ruta_exportacion,
            fiscal::exportar_libro_fiscal,
            fiscal::listar_bienes,
            fiscal::crear_bien,
            fiscal::actualizar_bien,
            fiscal::borrar_bien,
            fiscal::cuadro_bien,
            fiscal::libro_bienes,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Factora");
}
