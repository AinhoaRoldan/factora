use chrono::NaiveDate;
use factora_core::verifactu::RegistroFacturacion;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn registros_verifactu(estado: State<'_, Estado>, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Resultado<Vec<RegistroFacturacion>> {
    estado.app()?.verifactu.registros(desde, hasta)
}

/// Ids de registros alterados (vacío = cadena íntegra).
#[tauri::command]
pub fn verificar_verifactu(estado: State<'_, Estado>) -> Resultado<Vec<i64>> {
    estado.app()?.verifactu.verificar()
}
