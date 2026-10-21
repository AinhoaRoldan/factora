//! Tallas y colores y trazabilidad (lotes).

use chrono::NaiveDate;
use factora_app::{FiltroExistenciasVariantes, LecturaCodigo};
use factora_core::trazabilidad::{ExistenciaLote, LoteDefinido, TrazaLote};
use factora_core::variantes::{ConfiguracionVariantes, ExistenciaVariante, VariantesArticulo};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn obtener_configuracion_variantes(estado: State<'_, Estado>) -> Resultado<ConfiguracionVariantes> {
    estado.app()?.variantes.configuracion()
}

#[tauri::command]
pub fn actualizar_configuracion_variantes(estado: State<'_, Estado>, configuracion: ConfiguracionVariantes) -> Resultado<ConfiguracionVariantes> {
    estado.app()?.variantes.actualizar_configuracion(configuracion)
}

#[tauri::command]
pub fn obtener_variantes_articulo(estado: State<'_, Estado>, articulo_id: i64) -> Resultado<VariantesArticulo> {
    estado.app()?.variantes.variantes_articulo(articulo_id)
}

#[tauri::command]
pub fn guardar_variantes_articulo(estado: State<'_, Estado>, articulo_id: i64, variantes: VariantesArticulo) -> Resultado<VariantesArticulo> {
    estado.app()?.variantes.guardar_variantes_articulo(articulo_id, variantes)
}

#[tauri::command]
pub fn existencias_variantes(estado: State<'_, Estado>, filtro: FiltroExistenciasVariantes) -> Resultado<Vec<ExistenciaVariante>> {
    estado.app()?.variantes.existencias(&filtro)
}

#[tauri::command]
pub fn componer_codigo_variante(estado: State<'_, Estado>, articulo_id: i64, talla: String, color: String) -> Resultado<String> {
    estado.app()?.variantes.componer_codigo(articulo_id, &talla, &color)
}

#[tauri::command]
pub fn leer_codigo_variante(estado: State<'_, Estado>, codigo: String) -> Resultado<Option<LecturaCodigo>> {
    estado.app()?.variantes.leer_codigo(&codigo)
}

#[tauri::command]
pub fn trazabilidad_articulo(estado: State<'_, Estado>, articulo_id: i64, activa: Option<bool>) -> Resultado<bool> {
    let app = estado.app()?;
    match activa {
        Some(activa) => app.trazabilidad.fijar_trazabilidad(articulo_id, activa),
        None => app.trazabilidad.tiene_trazabilidad(articulo_id),
    }
}

#[tauri::command]
pub fn listar_lotes(estado: State<'_, Estado>, articulo_id: Option<i64>) -> Resultado<Vec<ExistenciaLote>> {
    estado.app()?.trazabilidad.lotes(articulo_id)
}

#[tauri::command]
pub fn lotes_disponibles(estado: State<'_, Estado>, articulo_id: i64, documento_id: Option<i64>) -> Resultado<Vec<ExistenciaLote>> {
    estado.app()?.trazabilidad.disponibles(articulo_id, documento_id)
}

#[tauri::command]
pub fn guardar_lote(estado: State<'_, Estado>, lote: LoteDefinido) -> Resultado<LoteDefinido> {
    estado.app()?.trazabilidad.guardar_lote(lote)
}

#[tauri::command]
pub fn borrar_lote(estado: State<'_, Estado>, articulo_id: i64, lote: String) -> Resultado<()> {
    estado.app()?.trazabilidad.borrar_lote(articulo_id, &lote)
}

#[tauri::command]
pub fn siguiente_lote(estado: State<'_, Estado>, articulo_id: i64) -> Resultado<String> {
    estado.app()?.trazabilidad.siguiente_lote(articulo_id)
}

#[tauri::command]
pub fn caducidades_lotes(estado: State<'_, Estado>, hasta: Option<NaiveDate>, familia: Option<String>) -> Resultado<Vec<ExistenciaLote>> {
    estado.app()?.trazabilidad.caducidades(hasta, familia.as_deref())
}

#[tauri::command]
pub fn trazar_lote(estado: State<'_, Estado>, codigo: String, lote: String) -> Resultado<TrazaLote> {
    estado.app()?.trazabilidad.trazar(&codigo, &lote)
}
