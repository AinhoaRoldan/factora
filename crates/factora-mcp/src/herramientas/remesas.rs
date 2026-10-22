use std::path::PathBuf;

use factora_app::{
    Devolucion, DevolucionDetallada, ReciboManualDetallado, ReciboPendiente, RecibosImprimibles,
    ResultadoFicheroDevoluciones, ResultadoRemesa, ResumenRemesa, SolicitudDevolucion, SolicitudRemesa,
};
use factora_core::recibos::{DatosReciboManual, FiltroRecibos, ReciboManual, RefRecibo};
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
    /// Recibos elegidos: plazos [{"documento_id": 1, "numero": 1}, …] y recibos manuales
    /// [{"recibo_manual": 3}].
    pub plazos: Vec<RefRecibo>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PlazosPdf {
    /// Plazos {"documento_id", "numero"} y recibos manuales {"recibo_manual"}.
    pub plazos: Vec<RefRecibo>,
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

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoReciboManual {
    /// cliente_id, vencimiento, importe y concepto; fecha (por omisión hoy) e iban/bic/mandato
    /// propios opcionales (vacíos = los de la ficha del cliente).
    pub datos: DatosReciboManual,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioReciboManual {
    pub id: i64,
    pub datos: DatosReciboManual,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevaDevolucion {
    pub solicitud: SolicitudDevolucion,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FicheroDevoluciones {
    /// Fichero del banco (pain.002 o camt.054). Se puede pasar `ruta` o el `xml` directamente.
    #[serde(default)]
    pub ruta: Option<PathBuf>,
    #[serde(default)]
    pub xml: Option<String>,
    /// false (por omisión) = solo analizar y decir qué se haría; true = registrar las devoluciones.
    #[serde(default)]
    pub registrar: bool,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Motivo {
    pub codigo: String,
    pub descripcion: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Hecho {
    pub ok: bool,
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

    #[tool(description = "Imprime en PDF los recibos elegidos (plazos y recibos manuales (tres por hoja, con el importe en \
        letra). No los marca como cobrados.")]
    fn remesas_recibos_pdf(&self, Parameters(p): Parameters<PlazosPdf>) -> Resultado<FicheroEscrito> {
        let pdf = self.app()?.recibos.pdf(&p.plazos).map_err(error)?;
        escribir(&p.ruta, &pdf).map(Json)
    }

    #[tool(description = "Datos que recibe la plantilla de recibos (para revisar o depurar la impresión).")]
    fn remesas_recibos_datos(&self, Parameters(p): Parameters<Plazos>) -> Resultado<RecibosImprimibles> {
        self.app()?.recibos.imprimibles(&p.plazos).map(Json).map_err(error)
    }

    #[tool(description = "Genera la remesa de adeudos directos SEPA CORE (XML pain.008.001.02) de los recibos \
        elegidos (plazos y recibos manuales), la guarda y los marca como cobrados. Requiere IBAN e identificador \
        SEPA en la empresa e IBAN y mandato en cada cliente (o en el recibo manual); con omitir_no_domiciliables \
        se dejan fuera los que no los tienen. fecha_cobro: por omisión el vencimiento de cada recibo (como pronto, \
        mañana). cuenta_id: cuenta bancaria donde apuntar el abono del total (opcional).")]
    fn remesas_generar(&self, Parameters(p): Parameters<Generar>) -> Resultado<ResultadoRemesa> {
        let resultado = self.app()?.recibos.generar_remesa(&p.solicitud).map_err(error)?;
        if let Some(ruta) = &p.ruta {
            escribir(ruta, resultado.xml.as_bytes())?;
        }
        Ok(Json(resultado))
    }

    #[tool(description = "Remesas generadas, de la más reciente a la más antigua, con sus recibos devueltos.")]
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

    #[tool(description = "Deshace una remesa: sus recibos vuelven a quedar pendientes de cobro y se borra el \
        apunte del abono. No se puede si tiene devoluciones registradas.")]
    fn remesas_deshacer(&self, Parameters(p): Parameters<PorId>) -> Resultado<ResumenRemesa> {
        self.app()?.recibos.deshacer_remesa(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Recibos manuales (cobros que no salen de ningún documento), pendientes y cobrados.")]
    fn remesas_recibos_manuales_listar(&self) -> Resultado<Listado<ReciboManualDetallado>> {
        self.app()?.recibos.recibos_manuales().map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Crea un recibo manual: un cobro a un cliente sin documento (cuota, servicio…). \
        Su número es «RM» y cinco cifras; sale entre los recibos pendientes, se imprime y se remesa como los \
        demás ({\"recibo_manual\": id}).")]
    fn remesas_recibo_manual_crear(&self, Parameters(p): Parameters<NuevoReciboManual>) -> Resultado<ReciboManual> {
        self.app()?.recibos.crear_recibo_manual(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Cambia un recibo manual mientras no esté en una remesa.")]
    fn remesas_recibo_manual_actualizar(&self, Parameters(p): Parameters<CambioReciboManual>) -> Resultado<ReciboManual> {
        self.app()?.recibos.actualizar_recibo_manual(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra un recibo manual mientras no esté en una remesa.")]
    fn remesas_recibo_manual_borrar(&self, Parameters(p): Parameters<PorId>) -> Resultado<Hecho> {
        self.app()?.recibos.borrar_recibo_manual(p.id).map(|()| Json(Hecho { ok: true })).map_err(error)
    }

    #[tool(description = "Códigos de motivo de devolución y rechazo SEPA (AC04 cuenta cancelada, AM04 saldo \
        insuficiente, MD06 el deudor pide la devolución, MS02…).")]
    fn remesas_motivos_devolucion(&self) -> Resultado<Listado<Motivo>> {
        let motivos = factora_core::devoluciones::MOTIVOS
            .iter()
            .map(|(c, d)| Motivo { codigo: (*c).into(), descripcion: (*d).into() })
            .collect::<Vec<_>>();
        Ok(Json(motivos.into()))
    }

    #[tool(description = "Devoluciones y rechazos registrados, del más reciente al más antiguo.")]
    fn remesas_devoluciones_listar(&self) -> Resultado<Listado<DevolucionDetallada>> {
        self.app()?.devoluciones.devoluciones().map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Registra a mano la devolución de un recibo de una remesa (remesa_id, numero del \
        recibo, motivo SEPA, fecha). El recibo vuelve a quedar pendiente y, si la remesa apuntó su abono en una \
        cuenta, se apunta en ella el cargo.")]
    fn remesas_devolucion_registrar(&self, Parameters(p): Parameters<NuevaDevolucion>) -> Resultado<Devolucion> {
        self.app()?.devoluciones.registrar(p.solicitud).map(Json).map_err(error)
    }

    #[tool(description = "Lee el fichero de rechazos o devoluciones del banco (pain.002.001.03 o \
        camt.054.001.02) y localiza cada recibo en las remesas. Con registrar=false (por omisión) solo dice qué \
        haría; con true registra las devoluciones. Leer otra vez el mismo fichero no duplica nada.")]
    fn remesas_devoluciones_importar(&self, Parameters(p): Parameters<FicheroDevoluciones>) -> Resultado<ResultadoFicheroDevoluciones> {
        let xml = match (p.xml, &p.ruta) {
            (Some(xml), _) => xml,
            (None, Some(ruta)) => std::fs::read_to_string(ruta).map_err(|e| format!("no se pudo leer {}: {e}", ruta.display()))?,
            (None, None) => return Err("indica la ruta del fichero o su xml".into()),
        };
        self.app()?.devoluciones.importar(&xml, p.registrar).map(Json).map_err(error)
    }

    #[tool(description = "Anula una devolución mientras el recibo siga pendiente: vuelve a quedar cobrado y se \
        borra el apunte del cargo.")]
    fn remesas_devolucion_anular(&self, Parameters(p): Parameters<PorId>) -> Resultado<Hecho> {
        self.app()?.devoluciones.anular(p.id).map(|()| Json(Hecho { ok: true })).map_err(error)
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
