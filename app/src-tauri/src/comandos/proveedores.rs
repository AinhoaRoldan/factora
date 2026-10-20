use factora_app::PropuestaTercero;
use factora_core::proveedor::{DatosProveedor, Proveedor};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_proveedores(estado: State<'_, Estado>, filtro: Option<String>) -> Resultado<Vec<Proveedor>> {
    estado.app()?.proveedores.listar(filtro.as_deref().unwrap_or_default())
}

#[tauri::command]
pub fn obtener_proveedor(estado: State<'_, Estado>, id: i64) -> Resultado<Proveedor> {
    estado.app()?.proveedores.obtener(id)
}

#[tauri::command]
pub fn siguiente_codigo_proveedor(estado: State<'_, Estado>) -> Resultado<String> {
    estado.app()?.proveedores.siguiente_codigo()
}

#[tauri::command]
pub fn crear_proveedor(estado: State<'_, Estado>, datos: DatosProveedor) -> Resultado<Proveedor> {
    estado.app()?.proveedores.crear(datos)
}

#[tauri::command]
pub fn actualizar_proveedor(estado: State<'_, Estado>, id: i64, datos: DatosProveedor) -> Resultado<Proveedor> {
    estado.app()?.proveedores.actualizar(id, datos)
}

#[tauri::command]
pub fn borrar_proveedor(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.proveedores.borrar(id)
}

#[tauri::command]
pub fn propuesta_proveedor(estado: State<'_, Estado>, proveedor_id: i64) -> Resultado<PropuestaTercero> {
    estado.app()?.documentos.propuesta_proveedor(proveedor_id)
}
