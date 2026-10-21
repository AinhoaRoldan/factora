use chrono::NaiveDate;
use factora_app::{ErrorApp, Exportacion, Impreso, ModeloFichero};
use factora_core::fiscal::bienes::{Bien, CuadroAmortizacion, DatosBien, LibroBienes};
use factora_core::fiscal::irpf::{Modelo130, OpcionesIrpf};
use factora_core::fiscal::iva::{Modelo303, Modelo390, OpcionesIva};
use factora_core::fiscal::libros::LibroRegistro;
use factora_core::fiscal::liquidacion::{Liquidacion, ModeloLiquidacion};
use factora_core::fiscal::periodo::PeriodoFiscal;
use factora_core::fiscal::presentacion::{FicheroAeat, OpcionesPresentacion};
use factora_core::fiscal::registro::Libro;
use factora_core::fiscal::reordenar::CambioNumero;
use factora_core::fiscal::retenciones::{Modelo111, Modelo115, ResumenAnualRetenciones};
use factora_core::fiscal::terceros::{Modelo347, OperacionesTercero};
use rust_decimal::Decimal;
use tauri::{AppHandle, Manager, State};

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn libro_fiscal(estado: State<'_, Estado>, libro: Libro, periodo: PeriodoFiscal) -> Resultado<LibroRegistro> {
    estado.app()?.fiscal.libro(libro, periodo)
}

#[tauri::command]
pub fn modelo_303(estado: State<'_, Estado>, periodo: PeriodoFiscal, opciones: OpcionesIva) -> Resultado<Modelo303> {
    estado.app()?.fiscal.modelo_303(periodo, &opciones)
}

#[tauri::command]
pub fn guardar_303(estado: State<'_, Estado>, periodo: PeriodoFiscal, opciones: OpcionesIva) -> Resultado<Liquidacion> {
    estado.app()?.fiscal.guardar_303(periodo, &opciones)
}

#[tauri::command]
pub fn modelo_130(estado: State<'_, Estado>, periodo: PeriodoFiscal, opciones: OpcionesIrpf) -> Resultado<Modelo130> {
    estado.app()?.fiscal.modelo_130(periodo, &opciones)
}

#[tauri::command]
pub fn guardar_130(estado: State<'_, Estado>, periodo: PeriodoFiscal, opciones: OpcionesIrpf) -> Resultado<Liquidacion> {
    estado.app()?.fiscal.guardar_130(periodo, &opciones)
}

#[tauri::command]
pub fn liquidaciones_fiscales(estado: State<'_, Estado>, ejercicio: i32) -> Resultado<Vec<Liquidacion>> {
    estado.app()?.fiscal.liquidaciones(Some(ejercicio))
}

#[tauri::command]
pub fn borrar_liquidacion(estado: State<'_, Estado>, modelo: ModeloLiquidacion, periodo: PeriodoFiscal) -> Resultado<()> {
    estado.app()?.fiscal.borrar_liquidacion(modelo, periodo)
}

#[tauri::command]
pub fn modelo_111(estado: State<'_, Estado>, periodo: PeriodoFiscal) -> Resultado<Modelo111> {
    estado.app()?.fiscal.modelo_111(periodo)
}

#[tauri::command]
pub fn modelo_115(estado: State<'_, Estado>, periodo: PeriodoFiscal) -> Resultado<Modelo115> {
    estado.app()?.fiscal.modelo_115(periodo)
}

#[tauri::command]
pub fn modelo_347(estado: State<'_, Estado>, ejercicio: i32) -> Resultado<Modelo347> {
    estado.app()?.fiscal.modelo_347(ejercicio)
}

#[tauri::command]
pub fn terceros_superan(estado: State<'_, Estado>, desde: NaiveDate, hasta: NaiveDate, umbral: Decimal) -> Resultado<Vec<OperacionesTercero>> {
    estado.app()?.fiscal.terceros_superan(desde, hasta, umbral)
}

#[tauri::command]
pub fn modelo_390(estado: State<'_, Estado>, ejercicio: i32) -> Resultado<Modelo390> {
    estado.app()?.fiscal.modelo_390(ejercicio)
}

#[tauri::command]
pub fn modelo_180(estado: State<'_, Estado>, ejercicio: i32) -> Resultado<ResumenAnualRetenciones> {
    estado.app()?.fiscal.modelo_180(ejercicio)
}

#[tauri::command]
pub fn modelo_190(estado: State<'_, Estado>, ejercicio: i32) -> Resultado<ResumenAnualRetenciones> {
    estado.app()?.fiscal.modelo_190(ejercicio)
}

#[tauri::command]
pub fn reordenar_gastos(
    estado: State<'_, Estado>,
    ejercicio: i32,
    serie: String,
    numero_inicial: u32,
    simular: bool,
) -> Resultado<Vec<CambioNumero>> {
    estado.app()?.fiscal.reordenar_gastos(ejercicio, &serie, numero_inicial, simular)
}

/// Ruta propuesta para exportar un libro: la carpeta de documentos del usuario y el nombre del fichero.
#[tauri::command]
pub fn ruta_exportacion(app: AppHandle, exportacion: Exportacion, periodo: PeriodoFiscal) -> Resultado<String> {
    let carpeta = app.path().document_dir().or_else(|_| app.path().home_dir()).map_err(|e| ErrorApp::Almacenamiento { mensaje: e.to_string() })?;
    Ok(carpeta.join(exportacion.nombre_fichero(periodo)).display().to_string())
}

/// Escribe el CSV en la ruta elegida y devuelve el número de filas.
#[tauri::command]
pub fn exportar_libro_fiscal(estado: State<'_, Estado>, exportacion: Exportacion, periodo: PeriodoFiscal, ruta: String) -> Resultado<usize> {
    let fichero = estado.app()?.fiscal.exportar(exportacion, periodo)?;
    std::fs::write(&ruta, &fichero.contenido).map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("no se puede escribir {ruta}: {e}") })?;
    Ok(fichero.filas)
}

/// Carpeta de documentos del usuario (o su carpeta personal) para proponer dónde guardar.
fn carpeta_documentos(app: &AppHandle) -> Resultado<std::path::PathBuf> {
    app.path().document_dir().or_else(|_| app.path().home_dir()).map_err(|e| ErrorApp::Almacenamiento { mensaje: e.to_string() })
}

fn escribir(ruta: &str, contenido: &[u8]) -> Resultado<()> {
    std::fs::write(ruta, contenido).map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("no se puede escribir {ruta}: {e}") })
}

/// Ruta propuesta para el fichero de presentación de un modelo (los anuales usan el ejercicio del periodo).
#[tauri::command]
pub fn ruta_fichero_modelo(app: AppHandle, modelo: ModeloFichero, periodo: PeriodoFiscal) -> Resultado<String> {
    Ok(carpeta_documentos(&app)?.join(modelo.nombre_fichero(periodo)).display().to_string())
}

/// Escribe el fichero de presentación (ISO-8859-1) en la ruta elegida; devuelve registros y avisos.
#[tauri::command]
pub fn exportar_fichero_modelo(
    estado: State<'_, Estado>,
    modelo: ModeloFichero,
    periodo: PeriodoFiscal,
    opciones: OpcionesPresentacion,
    ruta: String,
) -> Resultado<FicheroAeat> {
    let fichero = estado.app()?.fiscal.fichero_modelo(modelo, periodo, &opciones)?;
    escribir(&ruta, &fichero.bytes())?;
    Ok(fichero)
}

/// Ruta propuesta para el PDF de un libro o modelo.
#[tauri::command]
pub fn ruta_impreso_fiscal(app: AppHandle, impreso: Impreso, periodo: PeriodoFiscal) -> Resultado<String> {
    Ok(carpeta_documentos(&app)?.join(impreso.nombre_fichero(periodo)).display().to_string())
}

/// Escribe el PDF de un libro o del resumen de un modelo en la ruta elegida.
#[tauri::command]
pub fn exportar_impreso_fiscal(estado: State<'_, Estado>, impreso: Impreso, periodo: PeriodoFiscal, ruta: String) -> Resultado<()> {
    let app = estado.app()?;
    let pdf = app.impresion.informe_pdf(&app.fiscal.impreso(impreso, periodo)?)?;
    escribir(&ruta, &pdf)
}

#[tauri::command]
pub fn listar_bienes(estado: State<'_, Estado>) -> Resultado<Vec<Bien>> {
    estado.app()?.bienes.listar()
}

#[tauri::command]
pub fn crear_bien(estado: State<'_, Estado>, datos: DatosBien) -> Resultado<Bien> {
    estado.app()?.bienes.crear(datos)
}

#[tauri::command]
pub fn actualizar_bien(estado: State<'_, Estado>, id: i64, datos: DatosBien) -> Resultado<Bien> {
    estado.app()?.bienes.actualizar(id, datos)
}

#[tauri::command]
pub fn borrar_bien(estado: State<'_, Estado>, id: i64) -> Resultado<()> {
    estado.app()?.bienes.borrar(id)
}

#[tauri::command]
pub fn cuadro_bien(estado: State<'_, Estado>, id: i64) -> Resultado<CuadroAmortizacion> {
    estado.app()?.bienes.cuadro(id)
}

#[tauri::command]
pub fn libro_bienes(estado: State<'_, Estado>, ejercicio: i32, solo_amortizaciones: bool) -> Resultado<LibroBienes> {
    estado.app()?.bienes.libro(ejercicio, solo_amortizaciones)
}
