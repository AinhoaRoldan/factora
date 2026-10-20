//! Comandos invocables desde la interfaz. Cada uno delega en un caso de uso de [`Aplicacion`].

use factora_app::{Aplicacion, ErrorApp};
use factora_core::cliente::{Cliente, DatosCliente};
use tauri::State;

type Resultado<T> = Result<T, ErrorApp>;

#[tauri::command]
pub fn listar_clientes(app: State<'_, Aplicacion>, filtro: Option<String>) -> Resultado<Vec<Cliente>> {
    app.clientes.listar(filtro.as_deref().unwrap_or_default())
}

#[tauri::command]
pub fn obtener_cliente(app: State<'_, Aplicacion>, id: i64) -> Resultado<Cliente> {
    app.clientes.obtener(id)
}

#[tauri::command]
pub fn siguiente_codigo_cliente(app: State<'_, Aplicacion>) -> Resultado<String> {
    app.clientes.siguiente_codigo()
}

#[tauri::command]
pub fn crear_cliente(app: State<'_, Aplicacion>, datos: DatosCliente) -> Resultado<Cliente> {
    app.clientes.crear(datos)
}

#[tauri::command]
pub fn actualizar_cliente(app: State<'_, Aplicacion>, id: i64, datos: DatosCliente) -> Resultado<Cliente> {
    app.clientes.actualizar(id, datos)
}

#[tauri::command]
pub fn borrar_cliente(app: State<'_, Aplicacion>, id: i64) -> Resultado<()> {
    app.clientes.borrar(id)
}
