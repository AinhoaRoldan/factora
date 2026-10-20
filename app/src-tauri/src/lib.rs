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

use crate::comandos::{clientes, documentos, empresas};
use crate::comandos::{agentes, articulos, catalogos, edicion, proveedores};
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
            articulos::listar_articulos,
            articulos::obtener_articulo,
            articulos::crear_articulo,
            articulos::actualizar_articulo,
            articulos::borrar_articulo,
            articulos::recalcular_articulo,
            articulos::propuesta_linea,
            proveedores::listar_proveedores,
            proveedores::obtener_proveedor,
            proveedores::siguiente_codigo_proveedor,
            proveedores::crear_proveedor,
            proveedores::actualizar_proveedor,
            proveedores::borrar_proveedor,
            proveedores::propuesta_proveedor,
            agentes::listar_agentes,
            agentes::obtener_agente,
            agentes::siguiente_codigo_agente,
            agentes::crear_agente,
            agentes::actualizar_agente,
            agentes::borrar_agente,
            catalogos::listar_formas_pago,
            catalogos::crear_forma_pago,
            catalogos::actualizar_forma_pago,
            catalogos::borrar_forma_pago,
            catalogos::obtener_lista,
            catalogos::guardar_lista,
            edicion::editar_precios,
            edicion::editar_comisiones,
            edicion::editar_agentes_por_ruta,
            edicion::editar_existencias_a_cero,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Factora");
}
