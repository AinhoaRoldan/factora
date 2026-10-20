use factora_core::listas::{FormaPagoGuardada, Lista};
use factora_core::plazos::FormaPago;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_formas_pago(estado: State<'_, Estado>) -> Resultado<Vec<FormaPagoGuardada>> {
    estado.app()?.formas_pago.listar()
}

#[tauri::command]
pub fn crear_forma_pago(estado: State<'_, Estado>, forma: FormaPago) -> Resultado<FormaPagoGuardada> {
    estado.app()?.formas_pago.crear(forma)
}

#[tauri::command]
pub fn actualizar_forma_pago(estado: State<'_, Estado>, id: i64, forma: FormaPago) -> Resultado<FormaPagoGuardada> {
    estado.app()?.formas_pago.actualizar(id, forma)
}

#[tauri::command]
pub fn borrar_forma_pago(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.formas_pago.borrar(id)
}

#[tauri::command]
pub fn obtener_lista(estado: State<'_, Estado>, lista: Lista) -> Resultado<Vec<String>> {
    estado.app()?.listas.obtener(lista)
}

#[tauri::command]
pub fn guardar_lista(estado: State<'_, Estado>, lista: Lista, valores: Vec<String>) -> Resultado<Vec<String>> {
    estado.app()?.listas.guardar(lista, valores)
}
