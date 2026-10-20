use factora_core::agente::{Agente, DatosAgente};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_agentes(estado: State<'_, Estado>, filtro: Option<String>) -> Resultado<Vec<Agente>> {
    estado.app()?.agentes.listar(filtro.as_deref().unwrap_or_default())
}

#[tauri::command]
pub fn obtener_agente(estado: State<'_, Estado>, id: i64) -> Resultado<Agente> {
    estado.app()?.agentes.obtener(id)
}

#[tauri::command]
pub fn siguiente_codigo_agente(estado: State<'_, Estado>) -> Resultado<String> {
    estado.app()?.agentes.siguiente_codigo()
}

#[tauri::command]
pub fn crear_agente(estado: State<'_, Estado>, datos: DatosAgente) -> Resultado<Agente> {
    estado.app()?.agentes.crear(datos)
}

#[tauri::command]
pub fn actualizar_agente(estado: State<'_, Estado>, id: i64, datos: DatosAgente) -> Resultado<Agente> {
    estado.app()?.agentes.actualizar(id, datos)
}

#[tauri::command]
pub fn borrar_agente(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.agentes.borrar(id)
}
