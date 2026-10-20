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

use crate::comandos::{clientes, correo, documentos, empresas, impresion, informes, verifactu};
use crate::estado::Estado;

/// Variable de entorno para usar otro directorio de empresas (pruebas…). La misma que el MCP.
const VARIABLE_DATOS: &str = "FACTORA_DATOS";

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let datos = app.path().app_data_dir()?;
            let directorio = std::env::var_os(VARIABLE_DATOS)
                .filter(|r| !r.is_empty())
                .map_or_else(|| datos.join("empresas"), PathBuf::from);
            let almacen = AlmacenSqlite::new(&directorio)
                .map_err(|e| format!("no se puede preparar el directorio de empresas {}: {e}", directorio.display()))?;
            let ultima = directorio.join("ultima-empresa");
            let empresas = GestorEmpresas::new(Arc::new(almacen))
                .con_maquetador(Arc::new(factora_print::MaquetadorTypst))
                .con_enviador_correo(Arc::new(factora_correo::EnviadorLettre));
            app.manage(Estado::new(empresas, ultima));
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
            impresion::imprimir_documento,
            impresion::plantilla_impresion,
            impresion::guardar_plantilla_impresion,
            impresion::restablecer_plantilla_impresion,
            verifactu::registros_verifactu,
            verifactu::verificar_verifactu,
            informes::generar_informe,
            informes::exportar_informe,
            correo::configuracion_correo,
            correo::configurar_correo,
            correo::enviar_documento_correo,
            correo::redactar_correo,
            correo::mensajes_correo,
            correo::enviar_pendientes_correo,
            correo::borrar_mensaje_correo,
            correo::plantilla_correo,
            correo::guardar_plantilla_correo,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Factora");
}
