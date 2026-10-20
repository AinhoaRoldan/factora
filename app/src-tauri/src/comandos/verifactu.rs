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

/// QR tributario de una factura o tique registrado: la URL y su dibujo en SVG.
#[derive(serde::Serialize)]
pub struct QrVerifactu {
    pub url: String,
    pub svg: String,
}

#[tauri::command]
pub fn qr_verifactu(estado: State<'_, Estado>, id: i64) -> Resultado<Option<QrVerifactu>> {
    let Some(url) = estado.app()?.verifactu.url_qr(id)? else { return Ok(None) };
    let svg = factora_print::qr_svg(&url).map_err(|mensaje| factora_app::ErrorApp::NoPermitido { mensaje })?;
    Ok(Some(QrVerifactu { url, svg }))
}
