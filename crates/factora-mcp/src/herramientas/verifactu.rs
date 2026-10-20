use chrono::NaiveDate;
use factora_core::verifactu::RegistroFacturacion;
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

#[tool_router(router = r_verifactu, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Registros de facturación Veri*factu (altas y anulaciones encadenadas) por fecha de expedición.")]
    fn verifactu_registros(&self, Parameters(p): Parameters<Periodo>) -> Resultado<Listado<RegistroFacturacion>> {
        self.app()?.verifactu.registros(p.desde, p.hasta).map(|r| Json(r.into())).map_err(error)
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
}
