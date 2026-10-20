use chrono::NaiveDate;
use factora_core::calculo::{Condiciones, LineaCalculo, Totales};
use factora_core::plazos::{FormaPago, Plazo};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use rust_decimal::Decimal;
use serde::Deserialize;

use super::Listado;
use crate::servidor::{Resultado, ServidorFactora};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Documento {
    pub lineas: Vec<LineaCalculo>,
    #[serde(default)]
    pub condiciones: Condiciones,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SolicitudPlazos {
    /// Importe a repartir (normalmente el total del documento).
    pub importe: Decimal,
    /// Fecha del documento, desde la que cuentan los vencimientos.
    pub fecha: NaiveDate,
    pub forma_pago: FormaPago,
}

#[tool_router(router = r_calculo, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Calcula los totales de un documento: importe de cada línea, bases y cuotas por tipo \
        de IVA, recargo de equivalencia, retención y total. No guarda nada.")]
    fn documento_calcular(&self, Parameters(p): Parameters<Documento>) -> Resultado<Totales> {
        Ok(Json(self.app()?.calculo.totales(&p.lineas, &p.condiciones)))
    }

    #[tool(description = "Reparte un importe en los plazos de una forma de pago. Cada vencimiento es \
        {\"unidad\":\"meses\"|\"dias\",\"cantidad\":N} contado desde la fecha del documento.")]
    fn plazos_generar(&self, Parameters(p): Parameters<SolicitudPlazos>) -> Resultado<Listado<Plazo>> {
        Ok(Json(self.app()?.calculo.plazos(p.importe, p.fecha, &p.forma_pago).into()))
    }
}
