use chrono::NaiveDate;
use factora_app::{CorreccionRegistro, EstadoEnvioAutomatico, InformePaso, ResumenEnvioEmpresa, RegistroConProblema, ResultadoEnvioAeat, VistaPreviaEnvio};
use factora_core::verifactu_xml::{IdPersona, Persona};
use factora_core::declaracion::Declaracion;
use factora_core::envio_aeat::{EntornoAeat, EnvioAeat, FiltroEnvios, PaginaEnvios, SituacionRegistro};
use factora_core::verifactu::{FiltroRegistros, PaginaRegistros, RegistroFacturacion};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::{Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct Periodo {
    #[serde(default)]
    pub desde: Option<NaiveDate>,
    #[serde(default)]
    pub hasta: Option<NaiveDate>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Verificacion {
    pub integra: bool,
    /// Registros cuya huella o encadenamiento no cuadran.
    pub erroneos: Vec<i64>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Qr {
    pub url: Option<String>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct ParametrosEnvio {
    /// `pruebas` (por omisión) o `produccion` (bloqueado en esta versión).
    #[serde(default)]
    pub entorno: EntornoAeat,
    /// Máximo de registros (1 a 1.000; por omisión 1.000).
    #[serde(default)]
    pub limite: Option<usize>,
    /// Contraseña del certificado; sin ella se usa la recordada en el llavero.
    #[serde(default)]
    pub clave: Option<String>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct SoloEntorno {
    #[serde(default)]
    pub entorno: EntornoAeat,
    #[serde(default)]
    pub limite: Option<usize>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct DeclaracionConTexto {
    #[serde(flatten)]
    pub declaracion: Declaracion,
    /// Se puede firmar y publicar (completa y sin requisitos pendientes).
    pub lista_para_firmar: bool,
    /// Texto plano, en el orden y con los rótulos de la norma.
    pub texto: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SubsanarRegistro {
    /// Id del registro rechazado o aceptado con errores (de `verifactu_registros_con_problemas`).
    pub registro_id: i64,
    /// Nueva descripción de la operación (solo altas).
    #[serde(default)]
    pub descripcion: Option<String>,
    /// Nuevo nombre o razón social del destinatario (solo altas; va con `destinatario_nif`).
    #[serde(default)]
    pub destinatario_nombre: Option<String>,
    /// Nuevo NIF del destinatario.
    #[serde(default)]
    pub destinatario_nif: Option<String>,
}

#[tool_router(router = r_verifactu, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Registros de facturación Veri*factu (altas y anulaciones encadenadas) por fecha de expedición.")]
    fn verifactu_registros(&self, Parameters(p): Parameters<Periodo>) -> Resultado<Listado<RegistroFacturacion>> {
        self.app()?.verifactu.registros(p.desde, p.hasta).map(|r| Json(r.into())).map_err(error)
    }

    #[tool(description = "Busca registros Veri*factu con filtro y paginación en la base de datos: fechas de expedición, texto (en el \
        número de factura o el importe), estado ante la AEAT (pendiente, aceptado, con_errores, rechazado) y entorno (pruebas por \
        omisión). Devuelve una página (200 por omisión, máximo 1.000; `desplazamiento` para la siguiente), los más recientes primero, \
        y el total que cumple el filtro.")]
    fn verifactu_registros_buscar(&self, Parameters(p): Parameters<FiltroRegistros>) -> Resultado<PaginaRegistros> {
        self.app()?.verifactu.buscar(&p).map(Json).map_err(error)
    }

    #[tool(description = "Comprueba que la cadena de huellas de los registros de facturación está íntegra.")]
    fn verifactu_verificar(&self) -> Resultado<Verificacion> {
        let erroneos = self.app()?.verifactu.verificar().map_err(error)?;
        Ok(Json(Verificacion { integra: erroneos.is_empty(), erroneos }))
    }

    #[tool(description = "URL del código QR tributario de una factura o tique registrado.")]
    fn verifactu_qr(&self, Parameters(p): Parameters<PorId>) -> Resultado<Qr> {
        self.app()?.verifactu.url_qr(p.id).map(|url| Json(Qr { url })).map_err(error)
    }

    #[tool(description = "Muestra qué registros se enviarían a la AEAT y el XML completo, sin enviar nada ni usar el certificado.")]
    fn verifactu_envio_previa(&self, Parameters(p): Parameters<SoloEntorno>) -> Resultado<VistaPreviaEnvio> {
        self.app()?.envio_aeat.vista_previa(p.entorno, p.limite.unwrap_or(1000)).map(Json).map_err(error)
    }

    #[tool(description = "ENVÍA a la AEAT los registros pendientes con el certificado de la empresa (TLS mutuo). \
        Solo al entorno de pruebas (preproducción, sin efectos fiscales): producción está bloqueada. Respeta la \
        espera entre envíos que pide la AEAT y no reenvía lo ya aceptado.")]
    fn verifactu_enviar(&self, Parameters(p): Parameters<ParametrosEnvio>) -> Resultado<ResultadoEnvioAeat> {
        self.app()?.envio_aeat.enviar_pendientes(p.entorno, p.limite.unwrap_or(1000), p.clave.as_deref()).map(Json).map_err(error)
    }

    #[tool(description = "Envíos hechos a la AEAT en un entorno (el más reciente primero): estado, CSV, espera y errores.")]
    fn verifactu_envios(&self, Parameters(p): Parameters<SoloEntorno>) -> Resultado<Listado<EnvioAeat>> {
        self.app()?.envio_aeat.envios(p.entorno, p.limite.unwrap_or(50)).map(|e| Json(e.into())).map_err(error)
    }

    #[tool(description = "Envíos hechos a la AEAT con filtro por estado (correcto, parcial, rechazado, sin_respuesta) y paginación \
        (50 por omisión, máximo 500; `desplazamiento` para la siguiente), el más reciente primero, con el total que cumple el filtro.")]
    fn verifactu_envios_buscar(&self, Parameters(p): Parameters<FiltroEnvios>) -> Resultado<PaginaEnvios> {
        self.app()?.envio_aeat.buscar_envios(&p).map(Json).map_err(error)
    }

    #[tool(description = "Lo que dijo la AEAT de cada registro enviado en un entorno (correcto, aceptado con errores o incorrecto).")]
    fn verifactu_situaciones(&self, Parameters(p): Parameters<SoloEntorno>) -> Resultado<Listado<SituacionRegistro>> {
        self.app()?.envio_aeat.situaciones(p.entorno).map(|s| Json(s.into())).map_err(error)
    }

    #[tool(description = "Declaración responsable del sistema informático de facturación (art. 13 del RD 1007/2023 y art. 15 de la \
        Orden HAC/1177/2024) de esta versión de Factora, con los datos del productor que faltan por completar y los requisitos \
        que el programa aún no cumple (mientras haya alguno es un borrador que no se debe firmar).")]
    fn verifactu_declaracion_responsable(&self) -> Resultado<DeclaracionConTexto> {
        let declaracion = factora_app::declaracion_responsable();
        Ok(Json(DeclaracionConTexto { lista_para_firmar: declaracion.lista_para_firmar(), texto: declaracion.a_texto(), declaracion }))
    }

    #[tool(description = "Cómo va el envío automático a la AEAT (pruebas): si está activado, cuántos registros esperan, qué toca \
        hacer (enviar, esperar, bloqueado por el certificado…) y si hay una incidencia. No envía nada.")]
    fn verifactu_envio_automatico_estado(&self) -> Resultado<EstadoEnvioAutomatico> {
        self.app()?.envio_aeat.estado_automatico(EntornoAeat::Pruebas).map(Json).map_err(error)
    }

    #[tool(description = "Da UN paso del envío automático: si está activado en la configuración de la empresa y toca (espera de la \
        AEAT y reintentos), ENVÍA los pendientes al entorno de pruebas con la contraseña recordada del certificado. En la aplicación \
        de escritorio lo hace solo un temporizador; esto es para probarlo.")]
    fn verifactu_envio_automatico_paso(&self) -> Resultado<EstadoEnvioAutomatico> {
        self.app()?.envio_aeat.automatico(EntornoAeat::Pruebas).map(Json).map_err(error)
    }

    #[tool(description = "Registros que la AEAT rechazó o aceptó con errores y siguen sin corregir (entorno de pruebas), con el \
        código y la descripción del error y el destinatario y la descripción que llevan.")]
    fn verifactu_registros_con_problemas(&self) -> Resultado<Listado<RegistroConProblema>> {
        self.app()?.envio_aeat.registros_con_problemas(EntornoAeat::Pruebas).map(|p| Json(p.into())).map_err(error)
    }

    #[tool(description = "Subsana un registro rechazado o aceptado con errores: genera un registro NUEVO (el original no se toca) con la \
        misma clave de factura, encadenado al último, con el destinatario o la descripción corregidos, y queda pendiente de enviar \
        (no envía nada). Un alta rechazada va como «alta por rechazo»; una anulación rechazada se repite tal cual.")]
    fn verifactu_subsanar(&self, Parameters(p): Parameters<SubsanarRegistro>) -> Resultado<RegistroFacturacion> {
        let destinatario = match (p.destinatario_nombre, p.destinatario_nif) {
            (Some(nombre), Some(nif)) => Some(Persona { nombre, id: IdPersona::Nif(nif) }),
            (None, None) => None,
            _ => return Err(error(factora_app::ErrorApp::NoPermitido { mensaje: "indica el nombre y el NIF del destinatario juntos".into() })),
        };
        let correccion = CorreccionRegistro { descripcion: p.descripcion, destinatario };
        self.app()?.envio_aeat.subsanar(EntornoAeat::Pruebas, p.registro_id, correccion).map(Json).map_err(error)
    }

    #[tool(description = "TODAS las empresas: una fila por empresa con cómo va su envío a la AEAT (pruebas): registros pendientes, rechazados \
        por subsanar, incidencia, qué toca hacer, estado del certificado (el suyo o el de su representante), representante, última respuesta \
        de la AEAT y si necesita atención (`con_problemas`). No envía nada; abre la base de cada empresa. No cambia la empresa abierta.")]
    fn verifactu_todas_empresas(&self) -> Resultado<Listado<ResumenEnvioEmpresa>> {
        self.envio_empresas.resumen().map(|r| Json(r.into())).map_err(error)
    }

    #[tool(description = "Da UN paso del envío en segundo plano de TODAS las empresas: recorre las que tienen el envío automático encendido y \
        les toca (espera de la AEAT por empresa, reintentos), ENVÍA sus pendientes al entorno de pruebas con el certificado de cada una \
        (o el de su representante) y la contraseña recordada. Atiende como mucho 25 empresas por paso; el resto queda para el siguiente. \
        En la aplicación de escritorio lo hace solo un temporizador; esto es para probarlo.")]
    fn verifactu_envio_todas_paso(&self) -> Resultado<InformePaso> {
        let abierta = self.app().ok().and_then(|a| a.empresa.obtener().ok()).map(|e| e.codigo);
        self.envio_empresas.paso(abierta.as_deref()).map(Json).map_err(error)
    }
}
