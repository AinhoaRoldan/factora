use std::path::PathBuf;

use factora_app::{ReciboPendiente, RecibosImprimibles, ResultadoRemesa, ResumenRemesa, SolicitudRemesa};
use factora_core::recibos::{FiltroRecibos, RefPlazo};
use factora_core::sepa;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::{Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Busqueda {
    /// Cliente y/o vencimiento desde-hasta; vacío = todos los pendientes.
    #[serde(default)]
    pub filtro: FiltroRecibos,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Plazos {
    /// Plazos elegidos: [{"documento_id": 1, "numero": 1}, …].
    pub plazos: Vec<RefPlazo>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PlazosPdf {
    pub plazos: Vec<RefPlazo>,
    /// Fichero PDF de salida.
    pub ruta: PathBuf,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Generar {
    pub solicitud: SolicitudRemesa,
    /// Si se indica, se escribe ahí el fichero XML (pain.008).
    #[serde(default)]
    pub ruta: Option<PathBuf>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Xml {
    pub id: i64,
    #[serde(default)]
    pub ruta: Option<PathBuf>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Identificador {
    pub nif: String,
    /// Código de actividad de 3 caracteres; por omisión, el sufijo de recibos de la configuración
    /// de la empresa abierta (o «ZZZ» si no hay ninguna abierta).
    #[serde(default)]
    pub sufijo: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct FicheroEscrito {
    pub ruta: String,
    pub bytes: usize,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct TextoXml {
    pub identificador: String,
    pub xml: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct IdentificadorAcreedor {
    pub identificador: String,
}

fn escribir(ruta: &PathBuf, contenido: &[u8]) -> Result<FicheroEscrito, String> {
    std::fs::write(ruta, contenido).map_err(|e| format!("no se pudo escribir {}: {e}", ruta.display()))?;
    Ok(FicheroEscrito { ruta: ruta.display().to_string(), bytes: contenido.len() })
}

#[tool_router(router = r_remesas, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Recibos pendientes de cobro (plazos de facturas y de albaranes sin facturar), por \
        vencimiento, con su número («2600007-1»), concepto y si el cliente tiene IBAN y mandato SEPA (domiciliable).")]
    fn remesas_recibos_pendientes(&self, Parameters(p): Parameters<Busqueda>) -> Resultado<Listado<ReciboPendiente>> {
        self.app()?.recibos.pendientes(&p.filtro).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Imprime en PDF los recibos de los plazos elegidos (tres por hoja, con el importe en \
        letra). No los marca como cobrados.")]
    fn remesas_recibos_pdf(&self, Parameters(p): Parameters<PlazosPdf>) -> Resultado<FicheroEscrito> {
        let pdf = self.app()?.recibos.pdf(&p.plazos).map_err(error)?;
        escribir(&p.ruta, &pdf).map(Json)
    }

    #[tool(description = "Datos que recibe la plantilla de recibos (para revisar o depurar la impresión).")]
    fn remesas_recibos_datos(&self, Parameters(p): Parameters<Plazos>) -> Resultado<RecibosImprimibles> {
        self.app()?.recibos.imprimibles(&p.plazos).map(Json).map_err(error)
    }

    #[tool(description = "Genera la remesa de adeudos directos SEPA CORE (XML pain.008.001.02) de los plazos \
        elegidos, la guarda y marca esos plazos como cobrados. Requiere IBAN e identificador SEPA en la empresa e \
        IBAN y mandato en cada cliente; con omitir_no_domiciliables se dejan fuera los que no los tienen. \
        fecha_cobro: por omisión el vencimiento de cada recibo (como pronto, mañana).")]
    fn remesas_generar(&self, Parameters(p): Parameters<Generar>) -> Resultado<ResultadoRemesa> {
        let resultado = self.app()?.recibos.generar_remesa(&p.solicitud).map_err(error)?;
        if let Some(ruta) = &p.ruta {
            escribir(ruta, resultado.xml.as_bytes())?;
        }
        Ok(Json(resultado))
    }

    #[tool(description = "Remesas generadas, de la más reciente a la más antigua.")]
    fn remesas_listar(&self) -> Resultado<Listado<ResumenRemesa>> {
        self.app()?.recibos.remesas().map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "XML de una remesa ya generada (y opcionalmente lo escribe en `ruta`).")]
    fn remesas_xml(&self, Parameters(p): Parameters<Xml>) -> Resultado<TextoXml> {
        let remesa = self.app()?.recibos.remesa(p.id).map_err(error)?;
        if let Some(ruta) = &p.ruta {
            escribir(ruta, remesa.datos.xml.as_bytes())?;
        }
        Ok(Json(TextoXml { identificador: remesa.datos.identificador, xml: remesa.datos.xml }))
    }

    #[tool(description = "Deshace una remesa: sus recibos vuelven a quedar pendientes de cobro.")]
    fn remesas_deshacer(&self, Parameters(p): Parameters<PorId>) -> Resultado<ResumenRemesa> {
        self.app()?.recibos.deshacer_remesa(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Calcula el identificador de acreedor SEPA (AT-02) a partir del NIF y el sufijo \
        (p. ej. 12345671F y ZZZ → ES98ZZZ12345671F). Sin sufijo usa el de la configuración de la empresa \
        abierta, que es también el que llevan las remesas.")]
    fn remesas_identificador_acreedor(&self, Parameters(p): Parameters<Identificador>) -> Resultado<IdentificadorAcreedor> {
        let identificador = match self.app() {
            Ok(app) => app.recibos.identificador_acreedor(&p.nif, &p.sufijo).map_err(error)?,
            Err(_) => sepa::identificador_acreedor(&p.nif, &p.sufijo),
        };
        Ok(Json(IdentificadorAcreedor { identificador }))
    }
}
