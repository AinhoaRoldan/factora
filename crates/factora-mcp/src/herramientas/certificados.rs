use factora_app::{AccionEnBloque, ErrorApp, InformeCarpeta, ResultadoEnBloque, ResumenCertificado, UsoCertificado};
use factora_core::certificado::ResumenCaducidades;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::Listado;
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportarCertificado {
    /// Ruta del fichero .p12 o .pfx.
    pub ruta: String,
    /// Contraseña del fichero.
    pub clave: String,
    /// Guardar la contraseña en el llavero del sistema para no pedirla al usarlo.
    #[serde(default)]
    pub recordar: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportarCarpeta {
    /// Carpeta con los ficheros .p12/.pfx (no entra en subcarpetas).
    pub carpeta: String,
    /// Contraseña que se prueba con todos los ficheros. Los que no abra salen como `clave_incorrecta`
    /// en el informe; se importan después con `certificados_importar` y su contraseña.
    pub clave: String,
    /// Guardar la contraseña en el llavero para los certificados nuevos.
    #[serde(default)]
    pub recordar: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct UsosCertificados {
    /// Volver a construir el índice abriendo todas las empresas (si no, se usa el guardado).
    #[serde(default)]
    pub reconstruir: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EnBloque {
    /// `eliminar`, `olvidar_claves` o `comprobar`.
    pub accion: AccionEnBloque,
    /// Huellas de los certificados (las de `certificados_listar`).
    pub huellas: Vec<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorHuella {
    /// Huella SHA-256 del certificado (la de `certificados_listar`).
    pub huella: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct HuellaYClave {
    pub huella: String,
    /// Contraseña; sin ella se usa la recordada (en `certificados_recordar_clave`, sin ella se olvida).
    pub clave: Option<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Llavero {
    /// Hay un llavero del sistema donde recordar contraseñas.
    pub disponible: bool,
}

#[tool_router(router = r_certificados, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Certificados electrónicos del almacén de Factora (común a todas las empresas): \
        titular, NIF, entidad representada, vigencia, estado y si la contraseña está recordada.")]
    fn certificados_listar(&self) -> Resultado<Listado<ResumenCertificado>> {
        self.certificados.listar().map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Certificados cuyo titular (persona o entidad representada) es la empresa abierta.")]
    fn certificados_empresa(&self) -> Resultado<Listado<ResumenCertificado>> {
        let nif = self.app()?.empresa.obtener().map_err(error)?.nif;
        self.certificados.para_nif(&nif).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Cuántos certificados del almacén han caducado y cuántos caducan en los próximos 30 días \
        (el aviso permanente de la aplicación). No usa el llavero.")]
    fn certificados_avisos(&self) -> Resultado<ResumenCaducidades> {
        self.certificados.resumen_caducidades().map(Json).map_err(error)
    }

    #[tool(description = "Qué empresas usan cada certificado (por la huella elegida en su configuración). \
        La primera vez, o con `reconstruir`, abre todas las empresas para construir el índice; después \
        se mantiene solo al guardar la configuración de cada empresa.")]
    fn certificados_usos(&self, Parameters(p): Parameters<UsosCertificados>) -> Resultado<Listado<UsoCertificado>> {
        self.empresas.usos_certificados(&self.certificados, p.reconstruir).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Importa todos los .p12/.pfx de una carpeta probando una contraseña común. Devuelve el \
        informe: importados, ya estaban, contraseña incorrecta (hay que importarlos con la suya) e ilegibles.")]
    fn certificados_importar_carpeta(&self, Parameters(p): Parameters<ImportarCarpeta>) -> Resultado<InformeCarpeta> {
        let ficheros = factora_certificados::leer_carpeta(std::path::Path::new(&p.carpeta))
            .map_err(|e| error(ErrorApp::from(e)))?;
        self.certificados.importar_varios(&ficheros, &p.clave, p.recordar).map(Json).map_err(error)
    }

    #[tool(description = "Acción sobre varios certificados a la vez: `eliminar` (los quita del almacén), \
        `olvidar_claves` (quita sus contraseñas del llavero) o `comprobar` (los abre con la contraseña recordada \
        y mira que valgan hoy). Informa de cuántos salieron bien, cuántos no tenían nada que hacer y los que fallaron.")]
    fn certificados_en_bloque(&self, Parameters(p): Parameters<EnBloque>) -> Resultado<ResultadoEnBloque> {
        self.certificados.en_bloque(p.accion, &p.huellas).map(Json).map_err(error)
    }

    #[tool(description = "Si hay llavero del sistema para recordar contraseñas de certificados.")]
    fn certificados_llavero(&self) -> Resultado<Llavero> {
        Ok(Json(Llavero { disponible: self.certificados.llavero_disponible() }))
    }

    #[tool(description = "Importa un certificado .p12/.pfx al almacén comprobando su contraseña. Lee \
        también los exportados por Windows o la FNMT con cifrados antiguos (RC2, 3DES).")]
    fn certificados_importar(&self, Parameters(p): Parameters<ImportarCertificado>) -> Resultado<ResumenCertificado> {
        let pkcs12 = std::fs::read(&p.ruta)
            .map_err(|e| error(ErrorApp::NoPermitido { mensaje: format!("no se puede leer {}: {e}", p.ruta) }))?;
        self.certificados.importar(&pkcs12, &p.clave, p.recordar).map(Json).map_err(error)
    }

    #[tool(description = "Quita un certificado del almacén y olvida su contraseña.")]
    fn certificados_eliminar(&self, Parameters(p): Parameters<PorHuella>) -> Resultado<CertificadoEliminado> {
        self.certificados.eliminar(&p.huella).map(|_| Json(CertificadoEliminado { eliminado: true })).map_err(error)
    }

    #[tool(description = "Recuerda (con `clave`) u olvida (sin ella) la contraseña de un certificado.")]
    fn certificados_recordar_clave(&self, Parameters(p): Parameters<HuellaYClave>) -> Resultado<ResumenCertificado> {
        self.certificados.recordar_clave(&p.huella, p.clave.as_deref()).map(Json).map_err(error)
    }

    #[tool(description = "Comprueba que un certificado se puede usar hoy: abre la clave privada con la \
        contraseña dada o la recordada y mira la vigencia.")]
    fn certificados_comprobar(&self, Parameters(p): Parameters<HuellaYClave>) -> Resultado<ResumenCertificado> {
        self.certificados.identidad(&p.huella, p.clave.as_deref()).map_err(error)?;
        self.certificados.obtener(&p.huella).map(Json).map_err(error)
    }
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct CertificadoEliminado {
    pub eliminado: bool,
}
