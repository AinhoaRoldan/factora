use chrono::NaiveDate;
use factora_app::{CobroPlazo, CuentaConSaldo, ResultadoCobro, Saldo};
use factora_core::banco::{Apunte, Cuenta, DatosApunte, DatosCuenta, Extracto};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::Deserialize;

use super::{Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevaCuenta {
    /// Nombre (único), IBAN opcional, saldo inicial y su fecha.
    pub datos: DatosCuenta,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioCuenta {
    pub id: i64,
    pub datos: DatosCuenta,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ApuntesCuenta {
    pub cuenta_id: i64,
    #[serde(default)]
    pub desde: Option<NaiveDate>,
    #[serde(default)]
    pub hasta: Option<NaiveDate>,
    /// Solo el extracto: texto a buscar en el concepto, las notas o el importe.
    #[serde(default)]
    pub texto: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoApunte {
    pub cuenta_id: i64,
    /// Fecha, concepto, importe (positivo = ingreso, negativo = cargo) y documento opcional.
    pub datos: DatosApunte,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioApunte {
    pub id: i64,
    pub datos: DatosApunte,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct BuscarCuentas {
    /// Texto a buscar en el nombre, el IBAN, el BIC o las notas.
    #[serde(default)]
    pub texto: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SaldoCuenta {
    pub cuenta_id: i64,
    /// Por omisión, hoy.
    #[serde(default)]
    pub fecha: Option<NaiveDate>,
}

#[tool_router(router = r_bancos, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Lista las cuentas bancarias con su saldo actual y número de apuntes. Con `texto` solo las que lo \
        contienen en el nombre, el IBAN, el BIC o las notas.")]
    fn bancos_cuentas_listar(&self, Parameters(p): Parameters<BuscarCuentas>) -> Resultado<Listado<CuentaConSaldo>> {
        self.app()?.bancos.buscar_cuentas(p.texto.as_deref()).map(|c| Json(c.into())).map_err(error)
    }

    #[tool(description = "Datos de una cuenta bancaria.")]
    fn bancos_cuenta_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<Cuenta> {
        self.app()?.bancos.obtener_cuenta(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Crea una cuenta bancaria o de caja (nombre único; IBAN validado).")]
    fn bancos_cuenta_crear(&self, Parameters(p): Parameters<NuevaCuenta>) -> Resultado<Cuenta> {
        self.app()?.bancos.crear_cuenta(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Modifica (o renombra) una cuenta bancaria; `activa: false` la desactiva.")]
    fn bancos_cuenta_actualizar(&self, Parameters(p): Parameters<CambioCuenta>) -> Resultado<Cuenta> {
        self.app()?.bancos.actualizar_cuenta(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra una cuenta sin apuntes (las que tienen apuntes se desactivan).")]
    fn bancos_cuenta_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.bancos.borrar_cuenta(p.id).map_err(error)?;
        Ok(format!("cuenta {} borrada", p.id))
    }

    #[tool(description = "Apuntes de una cuenta entre fechas, por fecha y orden de introducción.")]
    fn bancos_apuntes_listar(&self, Parameters(p): Parameters<ApuntesCuenta>) -> Resultado<Listado<Apunte>> {
        self.app()?.bancos.apuntes(p.cuenta_id, p.desde, p.hasta).map(|a| Json(a.into())).map_err(error)
    }

    #[tool(description = "Registra un apunte (movimiento) en una cuenta.")]
    fn bancos_apunte_crear(&self, Parameters(p): Parameters<NuevoApunte>) -> Resultado<Apunte> {
        self.app()?.bancos.crear_apunte(p.cuenta_id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Modifica un apunte.")]
    fn bancos_apunte_actualizar(&self, Parameters(p): Parameters<CambioApunte>) -> Resultado<Apunte> {
        self.app()?.bancos.actualizar_apunte(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra un apunte.")]
    fn bancos_apunte_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.bancos.borrar_apunte(p.id).map_err(error)?;
        Ok(format!("apunte {} borrado", p.id))
    }

    #[tool(description = "Saldo de una cuenta a una fecha (incluye los apuntes de ese día).")]
    fn bancos_saldo(&self, Parameters(p): Parameters<SaldoCuenta>) -> Resultado<Saldo> {
        self.app()?.bancos.saldo(p.cuenta_id, p.fecha).map(Json).map_err(error)
    }

    #[tool(description = "Extracto entre fechas: saldo anterior, apuntes con saldo acumulado, ingresos, cargos y saldo final. \
        Con `texto` solo los apuntes que lo contienen en el concepto, las notas o el importe (los saldos siguen siendo los de la cuenta).")]
    fn bancos_extracto(&self, Parameters(p): Parameters<ApuntesCuenta>) -> Resultado<Extracto> {
        self.app()?.bancos.extracto_buscando(p.cuenta_id, p.desde, p.hasta, p.texto.as_deref()).map(Json).map_err(error)
    }

    #[tool(description = "Conceptos bancarios sugeridos (configurables en configuracion_actualizar).")]
    fn bancos_conceptos(&self) -> Resultado<Listado<String>> {
        self.app()?.bancos.conceptos().map(|c| Json(c.into())).map_err(error)
    }

    #[tool(description = "Cobra (ventas) o paga (compras) un plazo de un documento y lo apunta en una cuenta.")]
    fn bancos_cobrar_plazo(&self, Parameters(p): Parameters<CobroPlazo>) -> Resultado<ResultadoCobro> {
        self.app()?.cobros.cobrar_plazo(p).map(Json).map_err(error)
    }
}
