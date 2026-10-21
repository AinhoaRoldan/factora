use factora_app::{AvisoAlbaranes, CodigoBarras, ServicioCodigosBarras};
use factora_core::codigo_barras::{OpcionesSvg, Simbologia};
use factora_core::configuracion::Configuracion;
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn obtener_configuracion(estado: State<'_, Estado>) -> Resultado<Configuracion> {
    estado.app()?.configuracion.obtener()
}

#[tauri::command]
pub fn actualizar_configuracion(estado: State<'_, Estado>, configuracion: Configuracion) -> Resultado<Configuracion> {
    estado.app()?.configuracion.actualizar(configuracion)
}

#[tauri::command]
pub fn restablecer_configuracion(estado: State<'_, Estado>) -> Resultado<Configuracion> {
    estado.app()?.configuracion.restablecer()
}

/// Aviso al abrir la empresa: albaranes sin facturar próximos al plazo legal (vacío si la opción
/// está desactivada).
#[tauri::command]
pub fn aviso_albaranes(estado: State<'_, Estado>) -> Resultado<AvisoAlbaranes> {
    estado.app()?.avisos.albaranes_al_abrir()
}

#[tauri::command]
pub fn normalizar_codigo_barras(simbologia: Simbologia, codigo: String) -> Resultado<CodigoBarras> {
    ServicioCodigosBarras.normalizar(simbologia, &codigo)
}

#[tauri::command]
pub fn svg_codigo_barras(simbologia: Simbologia, codigo: String, opciones: Option<OpcionesSvg>) -> Resultado<String> {
    ServicioCodigosBarras.svg(simbologia, &codigo, &opciones.unwrap_or_default())
}
