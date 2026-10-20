use factora_app::{InfoCopia, InformeBorrado, InformeOptimizacion, OpcionesRestauracion, RangoDocumentos};
use factora_core::ejercicio::{EjercicioCerrado, EstadoEjercicios};
use factora_core::empresa::DatosEmpresa;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn hacer_copia(estado: State<'_, Estado>, destino: Option<String>) -> Resultado<InfoCopia> {
    estado.app()?.mantenimiento.hacer_copia(destino.as_deref())
}

#[tauri::command]
pub fn listar_copias(estado: State<'_, Estado>, directorio: Option<String>) -> Resultado<Vec<InfoCopia>> {
    estado.empresas.listar_copias(directorio.as_deref())
}

#[tauri::command]
pub fn leer_copia(estado: State<'_, Estado>, origen: String) -> Resultado<InfoCopia> {
    estado.empresas.leer_copia(&origen)
}

/// Restaura la copia y abre la empresa restaurada.
#[tauri::command]
pub fn restaurar_copia(estado: State<'_, Estado>, opciones: OpcionesRestauracion) -> Resultado<DatosEmpresa> {
    let app = estado.empresas.restaurar_copia(&opciones)?;
    let datos = app.empresa.obtener()?;
    estado.abrir(app, &datos.codigo);
    Ok(datos)
}

#[tauri::command]
pub fn optimizar_base(estado: State<'_, Estado>) -> Resultado<InformeOptimizacion> {
    estado.app()?.mantenimiento.optimizar()
}

#[tauri::command]
pub fn borrar_rango_documentos(estado: State<'_, Estado>, rango: RangoDocumentos) -> Resultado<InformeBorrado> {
    estado.app()?.borrado.borrar(&rango)
}

#[tauri::command]
pub fn estado_ejercicios(estado: State<'_, Estado>) -> Resultado<EstadoEjercicios> {
    estado.app()?.ejercicios.estado()
}

#[tauri::command]
pub fn archivar_ejercicio(estado: State<'_, Estado>, ejercicio: i32, destino: Option<String>) -> Resultado<EjercicioCerrado> {
    estado.app()?.ejercicios.archivar(ejercicio, destino.as_deref())
}

#[tauri::command]
pub fn cambiar_ejercicio_en_curso(estado: State<'_, Estado>, ejercicio: i32) -> Resultado<DatosEmpresa> {
    estado.app()?.ejercicios.cambiar_en_curso(ejercicio)
}
