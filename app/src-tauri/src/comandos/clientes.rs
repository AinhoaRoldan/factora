use factora_core::cliente::{Cliente, DatosCliente};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_clientes(estado: State<'_, Estado>, filtro: Option<String>) -> Resultado<Vec<Cliente>> {
    estado.app()?.clientes.listar(filtro.as_deref().unwrap_or_default())
}

#[tauri::command]
pub fn obtener_cliente(estado: State<'_, Estado>, id: i64) -> Resultado<Cliente> {
    estado.app()?.clientes.obtener(id)
}

#[tauri::command]
pub fn siguiente_codigo_cliente(estado: State<'_, Estado>) -> Resultado<String> {
    estado.app()?.clientes.siguiente_codigo()
}

#[tauri::command]
pub fn crear_cliente(estado: State<'_, Estado>, datos: DatosCliente) -> Resultado<Cliente> {
    estado.app()?.clientes.crear(datos)
}

#[tauri::command]
pub fn actualizar_cliente(estado: State<'_, Estado>, id: i64, datos: DatosCliente) -> Resultado<Cliente> {
    estado.app()?.clientes.actualizar(id, datos)
}

#[tauri::command]
pub fn borrar_cliente(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.clientes.borrar(id)
}
