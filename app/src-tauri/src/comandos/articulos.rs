use factora_core::articulo::{Articulo, DatosArticulo, FiltroArticulos};
use factora_core::documento::Linea;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_articulos(estado: State<'_, Estado>, filtro: FiltroArticulos) -> Resultado<Vec<Articulo>> {
    estado.app()?.articulos.listar(&filtro)
}

#[tauri::command]
pub fn obtener_articulo(estado: State<'_, Estado>, id: i64) -> Resultado<Articulo> {
    estado.app()?.articulos.obtener(id)
}

#[tauri::command]
pub fn crear_articulo(estado: State<'_, Estado>, datos: DatosArticulo) -> Resultado<Articulo> {
    estado.app()?.articulos.crear(datos)
}

#[tauri::command]
pub fn actualizar_articulo(estado: State<'_, Estado>, id: i64, datos: DatosArticulo) -> Resultado<Articulo> {
    estado.app()?.articulos.actualizar(id, datos)
}

#[tauri::command]
pub fn borrar_articulo(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.articulos.borrar(id)
}

/// Precios recalculados mientras se edita la ficha (sin guardar).
#[tauri::command]
pub fn recalcular_articulo(estado: State<'_, Estado>, datos: DatosArticulo, tarifa_editada: Option<usize>) -> Resultado<DatosArticulo> {
    estado.app()?.articulos.recalcular(datos, tarifa_editada)
}

#[tauri::command]
pub fn propuesta_linea(estado: State<'_, Estado>, articulo_id: i64, tarifa: u8, iva_incluido: bool) -> Resultado<Linea> {
    estado.app()?.documentos.propuesta_linea(articulo_id, tarifa, iva_incluido)
}
