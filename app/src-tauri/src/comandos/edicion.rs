use factora_app::ResultadoEdicion;
use factora_core::edicion::{CambioPrecio, ModificacionPrecios, SeleccionArticulos};
use rust_decimal::Decimal;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn editar_precios(estado: State<'_, Estado>, modificacion: ModificacionPrecios, aplicar: bool) -> Resultado<Vec<CambioPrecio>> {
    estado.app()?.edicion.modificar_precios(&modificacion, aplicar)
}

#[tauri::command]
pub fn editar_comisiones(estado: State<'_, Estado>, seleccion: SeleccionArticulos, comision: Decimal) -> Resultado<ResultadoEdicion> {
    estado.app()?.edicion.asignar_comisiones(&seleccion, comision)
}

#[tauri::command]
pub fn editar_agentes_por_ruta(
    estado: State<'_, Estado>,
    ruta: String,
    agente_id: i64,
    copiar_comision: bool,
) -> Resultado<ResultadoEdicion> {
    estado.app()?.edicion.asignar_agente_por_ruta(&ruta, agente_id, copiar_comision)
}

#[tauri::command]
pub fn editar_existencias_a_cero(estado: State<'_, Estado>, seleccion: SeleccionArticulos) -> Resultado<ResultadoEdicion> {
    estado.app()?.edicion.existencias_a_cero(&seleccion)
}
