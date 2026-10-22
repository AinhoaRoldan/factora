//! Almacén de certificados electrónicos (común a todas las empresas).

use factora_app::{ErrorApp, ResumenCertificado};
use tauri::State;

use super::Resultado;
use crate::estado::Estado;

#[tauri::command]
pub fn listar_certificados(estado: State<'_, Estado>) -> Resultado<Vec<ResumenCertificado>> {
    estado.certificados.listar()
}

/// Certificados cuyo titular (persona o entidad representada) es la empresa abierta.
#[tauri::command]
pub fn certificados_empresa(estado: State<'_, Estado>) -> Resultado<Vec<ResumenCertificado>> {
    let nif = estado.app()?.empresa.obtener()?.nif;
    estado.certificados.para_nif(&nif)
}

#[tauri::command]
pub fn llavero_disponible(estado: State<'_, Estado>) -> bool {
    estado.certificados.llavero_disponible()
}

/// Importa un fichero .p12/.pfx comprobando su contraseña.
#[tauri::command]
pub async fn importar_certificado(
    estado: State<'_, Estado>,
    ruta: String,
    clave: String,
    recordar: bool,
) -> Resultado<ResumenCertificado> {
    let pkcs12 = std::fs::read(&ruta).map_err(|e| ErrorApp::NoPermitido { mensaje: format!("no se puede leer {ruta}: {e}") })?;
    let certificados = estado.certificados.clone();
    tauri::async_runtime::spawn_blocking(move || certificados.importar(&pkcs12, &clave, recordar))
        .await
        .map_err(|e| ErrorApp::Almacenamiento { mensaje: e.to_string() })?
}

#[tauri::command]
pub fn eliminar_certificado(estado: State<'_, Estado>, huella: String) -> Resultado<()> {
    estado.certificados.eliminar(&huella)
}

/// Recuerda la contraseña en el llavero del sistema (`clave`) o la olvida (`None`).
#[tauri::command]
pub fn recordar_clave_certificado(
    estado: State<'_, Estado>,
    huella: String,
    clave: Option<String>,
) -> Resultado<ResumenCertificado> {
    estado.certificados.recordar_clave(&huella, clave.as_deref())
}

/// Comprueba que el certificado se puede usar hoy (contraseña dada o recordada, vigencia).
#[tauri::command]
pub fn comprobar_certificado(
    estado: State<'_, Estado>,
    huella: String,
    clave: Option<String>,
) -> Resultado<ResumenCertificado> {
    estado.certificados.identidad(&huella, clave.as_deref())?;
    estado.certificados.obtener(&huella)
}
