use chrono::NaiveDate;
use factora_app::{CobroPlazo, CuentaConSaldo, ResultadoCobro, Saldo};
use factora_core::banco::{Apunte, Cuenta, DatosApunte, DatosCuenta, Extracto};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_cuentas_bancarias(estado: State<'_, Estado>, texto: Option<String>) -> Resultado<Vec<CuentaConSaldo>> {
    estado.app()?.bancos.buscar_cuentas(texto.as_deref())
}

#[tauri::command]
pub fn obtener_cuenta_bancaria(estado: State<'_, Estado>, id: i64) -> Resultado<Cuenta> {
    estado.app()?.bancos.obtener_cuenta(id)
}

#[tauri::command]
pub fn crear_cuenta_bancaria(estado: State<'_, Estado>, datos: DatosCuenta) -> Resultado<Cuenta> {
    estado.app()?.bancos.crear_cuenta(datos)
}

#[tauri::command]
pub fn actualizar_cuenta_bancaria(estado: State<'_, Estado>, id: i64, datos: DatosCuenta) -> Resultado<Cuenta> {
    estado.app()?.bancos.actualizar_cuenta(id, datos)
}

#[tauri::command]
pub fn borrar_cuenta_bancaria(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.bancos.borrar_cuenta(id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn listar_apuntes(
    estado: State<'_, Estado>,
    cuenta_id: i64,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
) -> Resultado<Vec<Apunte>> {
    estado.app()?.bancos.apuntes(cuenta_id, desde, hasta)
}

#[tauri::command(rename_all = "snake_case")]
pub fn crear_apunte(estado: State<'_, Estado>, cuenta_id: i64, datos: DatosApunte) -> Resultado<Apunte> {
    estado.app()?.bancos.crear_apunte(cuenta_id, datos)
}

#[tauri::command]
pub fn actualizar_apunte(estado: State<'_, Estado>, id: i64, datos: DatosApunte) -> Resultado<Apunte> {
    estado.app()?.bancos.actualizar_apunte(id, datos)
}

#[tauri::command]
pub fn borrar_apunte(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.bancos.borrar_apunte(id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn saldo_cuenta(estado: State<'_, Estado>, cuenta_id: i64, fecha: Option<NaiveDate>) -> Resultado<Saldo> {
    estado.app()?.bancos.saldo(cuenta_id, fecha)
}

#[tauri::command(rename_all = "snake_case")]
pub fn extracto_cuenta(
    estado: State<'_, Estado>,
    cuenta_id: i64,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    texto: Option<String>,
) -> Resultado<Extracto> {
    estado.app()?.bancos.extracto_buscando(cuenta_id, desde, hasta, texto.as_deref())
}

#[tauri::command]
pub fn conceptos_bancarios(estado: State<'_, Estado>) -> Resultado<Vec<String>> {
    estado.app()?.bancos.conceptos()
}

#[tauri::command]
pub fn cobrar_plazo_en_cuenta(estado: State<'_, Estado>, cobro: CobroPlazo) -> Resultado<ResultadoCobro> {
    estado.app()?.cobros.cobrar_plazo(cobro)
}
