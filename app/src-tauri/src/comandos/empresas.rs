use factora_core::empresa::{DatosEmpresa, ResumenEmpresa};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_empresas(estado: State<'_, Estado>) -> Resultado<Vec<ResumenEmpresa>> {
    estado.empresas.listar()
}

#[tauri::command]
pub fn siguiente_codigo_empresa(estado: State<'_, Estado>) -> Resultado<String> {
    estado.empresas.siguiente_codigo()
}

#[tauri::command]
pub fn crear_empresa(estado: State<'_, Estado>, datos: DatosEmpresa) -> Resultado<DatosEmpresa> {
    let app = estado.empresas.crear(datos)?;
    let datos = app.empresa.obtener()?;
    estado.abrir(app, &datos.codigo);
    Ok(datos)
}

#[tauri::command]
pub fn abrir_empresa(estado: State<'_, Estado>, codigo: String) -> Resultado<DatosEmpresa> {
    let app = estado.empresas.abrir(&codigo)?;
    let datos = app.empresa.obtener()?;
    estado.abrir(app, &codigo);
    Ok(datos)
}

#[tauri::command]
pub fn cerrar_empresa(estado: State<'_, Estado>) {
    estado.cerrar();
}

/// Empresa abierta, o `None` si hay que elegir una.
#[tauri::command]
pub fn empresa_actual(estado: State<'_, Estado>) -> Resultado<Option<DatosEmpresa>> {
    match estado.app() {
        Ok(app) => app.empresa.obtener().map(Some),
        Err(_) => Ok(None),
    }
}

#[tauri::command]
pub fn actualizar_empresa(estado: State<'_, Estado>, datos: DatosEmpresa) -> Resultado<DatosEmpresa> {
    estado.app()?.empresa.actualizar(datos)
}
