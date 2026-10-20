use factora_app::{OpcionesConversion, PropuestaTercero};
use factora_core::calculo::{Condiciones, LineaCalculo, Totales};
use factora_core::documento::{Acciones, DatosDocumento, Documento, FiltroDocumentos, Linea, ResumenDocumento, TipoDocumento};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_documentos(estado: State<'_, Estado>, filtro: FiltroDocumentos) -> Resultado<Vec<ResumenDocumento>> {
    estado.app()?.documentos.listar(&filtro)
}

#[tauri::command]
pub fn obtener_documento(estado: State<'_, Estado>, id: i64) -> Resultado<Documento> {
    estado.app()?.documentos.obtener(id)
}

#[tauri::command]
pub fn crear_documento(estado: State<'_, Estado>, datos: DatosDocumento, emitir: bool) -> Resultado<Documento> {
    estado.app()?.documentos.crear(datos, emitir)
}

#[tauri::command]
pub fn actualizar_documento(estado: State<'_, Estado>, id: i64, datos: DatosDocumento) -> Resultado<Documento> {
    estado.app()?.documentos.actualizar(id, datos)
}

#[tauri::command]
pub fn emitir_documento(estado: State<'_, Estado>, id: i64) -> Resultado<Documento> {
    estado.app()?.documentos.emitir(id)
}

#[tauri::command]
pub fn borrar_documento(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.documentos.borrar(id)
}

#[tauri::command]
pub fn anular_documento(estado: State<'_, Estado>, id: i64, motivo: String) -> Resultado<Documento> {
    estado.app()?.documentos.anular(id, &motivo)
}

#[tauri::command]
pub fn convertir_documentos(
    estado: State<'_, Estado>,
    ids: Vec<i64>,
    destino: TipoDocumento,
    opciones: OpcionesConversion,
) -> Resultado<Documento> {
    estado.app()?.documentos.convertir(&ids, destino, opciones)
}

#[tauri::command]
pub fn rectificar_documento(estado: State<'_, Estado>, id: i64, motivo: String, lineas: Option<Vec<Linea>>) -> Resultado<Documento> {
    estado.app()?.documentos.rectificar(id, &motivo, lineas)
}

#[tauri::command]
pub fn marcar_plazo(estado: State<'_, Estado>, id: i64, numero: u32, pagado: bool) -> Resultado<Documento> {
    estado.app()?.documentos.marcar_plazo(id, numero, pagado)
}

#[tauri::command]
pub fn recibir_pedido(estado: State<'_, Estado>, id: i64, recibido: bool) -> Resultado<Documento> {
    estado.app()?.documentos.recibir_pedido(id, recibido)
}

#[tauri::command]
pub fn series_documento(estado: State<'_, Estado>, tipo: TipoDocumento) -> Resultado<Vec<String>> {
    estado.app()?.documentos.series(tipo)
}

#[tauri::command]
pub fn propuesta_cliente(estado: State<'_, Estado>, cliente_id: i64) -> Resultado<PropuestaTercero> {
    estado.app()?.documentos.propuesta_cliente(cliente_id)
}

/// Totales en vivo mientras se edita un documento (sin guardar).
#[tauri::command]
pub fn calcular_totales(estado: State<'_, Estado>, lineas: Vec<LineaCalculo>, condiciones: Condiciones) -> Resultado<Totales> {
    Ok(estado.app()?.calculo.totales(&lineas, &condiciones))
}

#[tauri::command]
pub fn siguiente_numero_documento(estado: State<'_, Estado>, tipo: TipoDocumento, serie: String, ejercicio: i32) -> Resultado<u32> {
    estado.app()?.documentos.siguiente_numero(tipo, &serie, ejercicio)
}

#[tauri::command]
pub fn acciones_documento(estado: State<'_, Estado>, id: i64) -> Resultado<Acciones> {
    estado.app()?.documentos.acciones(id)
}

#[tauri::command]
pub fn facturar_documentos(
    estado: State<'_, Estado>,
    ids: Vec<i64>,
    destino: TipoDocumento,
    opciones: OpcionesConversion,
) -> Resultado<Vec<Documento>> {
    estado.app()?.documentos.facturar(&ids, destino, opciones)
}
