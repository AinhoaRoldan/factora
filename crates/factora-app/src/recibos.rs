//! Impresión de recibos y remesas de adeudos directos SEPA (Listados → Impresión de recibos).
//!
//! Los recibos son los plazos pendientes de facturas y de albaranes sin facturar y los recibos
//! manuales (cobros que no salen de ningún documento; la pestaña «Nuevos» de FactuCont).
//! Imprimirlos no los marca como cobrados; generar la remesa sí (como el «A disco» de FactuCont)
//! y se puede deshacer. **Diferencia intencionada**: FactuCont solo permite deshacer la última
//! remesa antes de salir del programa; Factora guarda cada remesa (con su XML) y deshace
//! cualquiera que no se haya deshecho ya (y que no tenga devoluciones).
//!
//! Si se indica una cuenta bancaria, la remesa apunta en ella el abono de su total (y las
//! devoluciones, en [`crate::devoluciones`], el cargo de cada recibo devuelto).

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{Days, NaiveDate};
use factora_core::banco::{DatosApunte, LONGITUD_CONCEPTO as LONGITUD_CONCEPTO_APUNTE};
use factora_core::cliente::Cliente;
use factora_core::dinero::{euros, redondear};
use factora_core::documento::FiltroDocumentos;
use factora_core::empresa::DatosEmpresa;
use factora_core::recibos::{self, DatosReciboManual, FiltroRecibos, Recibo, ReciboManual, RefRecibo};
use factora_core::sepa::{self, Acreedor, Adeudo, RemesaSepa, Secuencia};
use factora_core::validacion::ErrorCampo;
use factora_core::{iban, letras};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::devoluciones::RepositorioDevoluciones;
use crate::error::{ErrorApp, ErrorRepositorio};
use crate::impresion::{EmpresaImprimible, Maquetador, TerceroImprimible};
use crate::reloj::Reloj;
use crate::{
    RepositorioClientes, RepositorioConfiguracion, RepositorioDocumentos, RepositorioEmpresa, ServicioBancos,
    ServicioDocumentos,
};

const ENTIDAD: &str = "remesa";
const ENTIDAD_MANUAL: &str = "recibo manual";

/// Recibo incluido en una remesa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ReciboRemesado {
    /// Plazo del documento o recibo manual.
    pub plazo: RefRecibo,
    /// Número del recibo («2600007-1», «RM00003»): la referencia del adeudo.
    pub numero: String,
    pub cliente_id: i64,
    pub cliente: String,
    pub vencimiento: NaiveDate,
    pub fecha_cobro: NaiveDate,
    pub importe: Decimal,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosRemesa {
    /// Identificador del mensaje SEPA (MsgId).
    pub identificador: String,
    pub fecha: NaiveDate,
    pub recibos: Vec<ReciboRemesado>,
    pub total: Decimal,
    /// Fichero pain.008 generado.
    pub xml: String,
    /// Cuenta bancaria donde se apuntó el abono de la remesa, si se pidió.
    #[serde(default)]
    pub cuenta_id: Option<i64>,
    /// Apunte del abono en esa cuenta.
    #[serde(default)]
    pub apunte_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Remesa {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosRemesa,
    /// Sus recibos han vuelto a quedar pendientes.
    pub deshecha: bool,
}

/// Remesa sin el XML, para listas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenRemesa {
    pub id: i64,
    pub identificador: String,
    pub fecha: NaiveDate,
    pub recibos: usize,
    pub total: Decimal,
    pub deshecha: bool,
    /// Cuenta bancaria con el apunte del abono, si lo tiene.
    pub cuenta_id: Option<i64>,
    /// Recibos devueltos o rechazados.
    pub devueltos: usize,
    pub importe_devuelto: Decimal,
}

impl Remesa {
    /// Resumen sin devoluciones (véase [`ServicioRecibos::remesas`]).
    pub fn resumen(&self) -> ResumenRemesa {
        ResumenRemesa {
            id: self.id,
            identificador: self.datos.identificador.clone(),
            fecha: self.datos.fecha,
            recibos: self.datos.recibos.len(),
            total: self.datos.total,
            deshecha: self.deshecha,
            cuenta_id: self.datos.cuenta_id,
            devueltos: 0,
            importe_devuelto: Decimal::ZERO,
        }
    }
}

/// Puerto de persistencia de las remesas generadas.
pub trait RepositorioRemesas: Send + Sync {
    /// Todas las remesas, de la más reciente a la más antigua.
    fn listar_remesas(&self) -> Result<Vec<Remesa>, ErrorRepositorio>;
    fn obtener_remesa(&self, id: i64) -> Result<Option<Remesa>, ErrorRepositorio>;
    fn insertar_remesa(&self, datos: &DatosRemesa) -> Result<Remesa, ErrorRepositorio>;
    fn marcar_remesa_deshecha(&self, id: i64) -> Result<(), ErrorRepositorio>;
}

/// Puerto de persistencia de los recibos manuales.
pub trait RepositorioRecibosManuales: Send + Sync {
    /// Todos, por identificador.
    fn listar_recibos_manuales(&self) -> Result<Vec<ReciboManual>, ErrorRepositorio>;
    fn obtener_recibo_manual(&self, id: i64) -> Result<Option<ReciboManual>, ErrorRepositorio>;
    fn insertar_recibo_manual(&self, datos: &DatosReciboManual) -> Result<ReciboManual, ErrorRepositorio>;
    /// Guarda los datos y la marca de cobrado.
    fn actualizar_recibo_manual(&self, recibo: &ReciboManual) -> Result<(), ErrorRepositorio>;
    /// Devuelve `false` si no existía.
    fn borrar_recibo_manual(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Todo lo que guarda el módulo de recibos (remesas, recibos manuales y devoluciones).
pub trait RepositorioSepa: RepositorioRemesas + RepositorioRecibosManuales + RepositorioDevoluciones {}

impl<T: RepositorioRemesas + RepositorioRecibosManuales + RepositorioDevoluciones> RepositorioSepa for T {}

/// Recibo pendiente con lo necesario para domiciliarlo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ReciboPendiente {
    #[serde(flatten)]
    pub recibo: Recibo,
    /// «2600007-1» o «RM00003».
    pub numero: String,
    pub concepto: String,
    /// El cliente (o el recibo manual) tiene IBAN y mandato SEPA.
    pub domiciliable: bool,
    /// Por qué no se puede domiciliar.
    pub motivo: Option<String>,
}

/// Recibo manual con su número y el nombre del cliente, para listas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ReciboManualDetallado {
    #[serde(flatten)]
    pub recibo: ReciboManual,
    /// «RM00003».
    pub numero: String,
    pub cliente: String,
}

/// Petición de remesa.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SolicitudRemesa {
    /// Recibos elegidos: plazos `{"documento_id", "numero"}` y recibos manuales `{"recibo_manual"}`.
    pub plazos: Vec<RefRecibo>,
    /// Fecha de cobro para todos los recibos; por omisión, su vencimiento (y como pronto, mañana).
    pub fecha_cobro: Option<NaiveDate>,
    /// Deja fuera los recibos de clientes sin IBAN o sin mandato en vez de rechazar la remesa
    /// (la casilla «Ignorar sin IBAN/BIC» de FactuCont).
    pub omitir_no_domiciliables: bool,
    /// Cuenta bancaria (módulo Bancos) donde apuntar el abono de la remesa; vacía = ninguna.
    pub cuenta_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ReciboOmitido {
    pub numero: String,
    pub cliente: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoRemesa {
    pub remesa: ResumenRemesa,
    pub xml: String,
    /// Recibos que no se incluyeron (con `omitir_no_domiciliables`).
    pub omitidos: Vec<ReciboOmitido>,
}

/// Datos de un recibo para la plantilla (todo ya formateado en español).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ReciboImprimible {
    pub numero: String,
    pub documento: String,
    pub fecha_documento: String,
    pub vencimiento: String,
    pub importe: String,
    pub importe_letra: String,
    pub concepto: String,
    pub cliente: TerceroImprimible,
    /// Cuenta de domiciliación del cliente (agrupada), si la tiene.
    pub iban: String,
}

/// Datos que recibe la plantilla de recibos.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RecibosImprimibles {
    pub empresa: EmpresaImprimible,
    /// Lugar y fecha de expedición («Aroche, 20/10/2026»).
    pub expedicion: String,
    pub recibos: Vec<ReciboImprimible>,
}

fn fecha(f: NaiveDate) -> String {
    f.format("%d/%m/%Y").to_string()
}

fn poblacion(cp: &str, poblacion: &str, provincia: &str) -> String {
    let mut texto = [cp, poblacion].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ");
    if !provincia.is_empty() && provincia != poblacion {
        texto = format!("{texto} ({provincia})");
    }
    texto
}

fn empresa_imprimible(e: &DatosEmpresa) -> EmpresaImprimible {
    EmpresaImprimible {
        nombre: e.nombre_facturacion().into(),
        nif: e.nif.clone(),
        direccion: e.direccion.clone(),
        poblacion: poblacion(&e.codigo_postal, &e.poblacion, &e.provincia),
        telefono: e.telefono.clone(),
        email: e.email.clone(),
        web: e.web.clone(),
        iban: if e.iban.is_empty() { String::new() } else { iban::agrupado(&e.iban) },
    }
}

/// Cuenta y mandato con los que se domicilia un recibo: los del recibo manual si los tiene y, si
/// no, los de la ficha del cliente.
#[derive(Debug, Clone, PartialEq)]
struct Domiciliacion {
    iban: String,
    bic: String,
    mandato: String,
    fecha_firma: Option<NaiveDate>,
}

impl Domiciliacion {
    fn de(cliente: &Cliente, manual: Option<&ReciboManual>) -> Self {
        let c = &cliente.datos;
        let mut d = Self { iban: c.iban.clone(), bic: c.bic.clone(), mandato: c.mandato_referencia.clone(), fecha_firma: c.mandato_fecha };
        if let Some(m) = manual.map(|m| &m.datos) {
            if !m.iban.is_empty() {
                d.iban = m.iban.clone();
                d.bic = m.bic.clone();
            }
            if !m.mandato_referencia.is_empty() {
                d.mandato = m.mandato_referencia.clone();
                d.fecha_firma = m.mandato_fecha;
            }
        }
        d
    }

    fn comprobar(&self) -> Result<(), String> {
        if self.iban.is_empty() {
            Err("el cliente no tiene IBAN".into())
        } else if self.mandato.is_empty() || self.fecha_firma.is_none() {
            Err("el cliente no tiene mandato SEPA".into())
        } else {
            Ok(())
        }
    }
}

/// Recibo listo para la plantilla; con la ficha del cliente se usan sus datos y su cuenta (o la
/// del recibo manual).
fn imprimible(recibo: &Recibo, cliente: Option<&Cliente>, manual: Option<&ReciboManual>) -> ReciboImprimible {
    let (tercero, cuenta) = match cliente {
        Some(c) => {
            let cuenta = Domiciliacion::de(c, manual).iban;
            (
                TerceroImprimible {
                    nombre: c.datos.nombre_facturacion().into(),
                    nif: c.datos.nif.clone(),
                    direccion: c.datos.direccion.clone(),
                    poblacion: poblacion(&c.datos.codigo_postal, &c.datos.poblacion, &c.datos.provincia),
                },
                if cuenta.is_empty() { String::new() } else { iban::agrupado(&cuenta) },
            )
        }
        None => (
            TerceroImprimible { nombre: recibo.cliente.clone(), nif: recibo.nif.clone(), direccion: String::new(), poblacion: String::new() },
            String::new(),
        ),
    };
    ReciboImprimible {
        numero: recibo.numero(),
        documento: if recibo.plazo.manual().is_some() { "Recibo manual".into() } else { recibo.documento.clone() },
        fecha_documento: fecha(recibo.fecha_documento),
        vencimiento: fecha(recibo.vencimiento),
        importe: euros(recibo.importe),
        importe_letra: letras::importe(recibo.importe),
        concepto: recibo.concepto(),
        cliente: tercero,
        iban: cuenta,
    }
}

fn validacion(campo: &'static str, mensaje: impl Into<String>) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![ErrorCampo { campo, mensaje: mensaje.into() }] }
}

/// Texto de un recibo para mensajes: «2600001-2» o «RM00003».
fn describir(r: RefRecibo) -> String {
    match r {
        RefRecibo::Plazo(p) => format!("el plazo {} del documento {}", p.numero, p.documento_id),
        RefRecibo::Manual { recibo_manual } => format!("el recibo {}", recibos::numero_manual(recibo_manual)),
    }
}

/// Casos de uso de recibos y remesas.
#[derive(Clone)]
pub struct ServicioRecibos {
    documentos: ServicioDocumentos,
    repositorio_documentos: Arc<dyn RepositorioDocumentos>,
    clientes: Arc<dyn RepositorioClientes>,
    empresa: Arc<dyn RepositorioEmpresa>,
    sepa: Arc<dyn RepositorioSepa>,
    configuracion: Arc<dyn RepositorioConfiguracion>,
    maquetador: Option<Arc<dyn Maquetador>>,
    bancos: Option<ServicioBancos>,
    reloj: Arc<dyn Reloj>,
}

impl ServicioRecibos {
    pub fn new(
        documentos: ServicioDocumentos,
        repositorio_documentos: Arc<dyn RepositorioDocumentos>,
        clientes: Arc<dyn RepositorioClientes>,
        empresa: Arc<dyn RepositorioEmpresa>,
        sepa: Arc<dyn RepositorioSepa>,
        configuracion: Arc<dyn RepositorioConfiguracion>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { documentos, repositorio_documentos, clientes, empresa, sepa, configuracion, maquetador: None, bancos: None, reloj }
    }

    pub fn con_maquetador(self, maquetador: Arc<dyn Maquetador>) -> Self {
        Self { maquetador: Some(maquetador), ..self }
    }

    /// Módulo de bancos, para apuntar el abono de las remesas.
    pub fn con_bancos(self, bancos: ServicioBancos) -> Self {
        Self { bancos: Some(bancos), ..self }
    }

    pub(crate) fn bancos(&self) -> Result<&ServicioBancos, ErrorApp> {
        self.bancos.as_ref().ok_or_else(|| ErrorApp::NoPermitido { mensaje: "el módulo de bancos no está disponible".into() })
    }

    pub(crate) fn hoy(&self) -> NaiveDate {
        self.reloj.hoy()
    }

    /// Sufijo del identificador de acreedor (Configuración → Sufijo de recibos bancarios).
    fn sufijo(&self) -> Result<String, ErrorApp> {
        Ok(self.configuracion.obtener_configuracion()?.unwrap_or_default().sufijo_recibos)
    }

    /// Identificador de acreedor SEPA de un NIF con el `sufijo` indicado o, si va vacío, con el
    /// de la configuración de la empresa.
    pub fn identificador_acreedor(&self, nif: &str, sufijo: &str) -> Result<String, ErrorApp> {
        let sufijo = if sufijo.trim().is_empty() { self.sufijo()? } else { sufijo.to_string() };
        Ok(sepa::identificador_acreedor(nif, &sufijo))
    }

    fn manuales(&self) -> Result<HashMap<i64, ReciboManual>, ErrorApp> {
        Ok(self.sepa.listar_recibos_manuales()?.into_iter().map(|m| (m.id, m)).collect())
    }

    /// Recibos pendientes de documentos y manuales (sin filtrar).
    fn todos(&self, filtro: &FiltroRecibos) -> Result<(Vec<Recibo>, HashMap<i64, ReciboManual>), ErrorApp> {
        let docs = self.repositorio_documentos.documentos(&FiltroDocumentos::default())?;
        let manuales = self.manuales()?;
        let mut fichas = HashMap::new();
        let mut convertidos = Vec::new();
        for m in manuales.values().filter(|m| !m.cobrado) {
            let ficha = self.ficha(&mut fichas, m.datos.cliente_id)?;
            let (nombre, nif) = ficha.map(|c| (c.datos.nombre.clone(), c.datos.nif.clone())).unwrap_or_default();
            convertidos.push(m.recibo(&nombre, &nif));
        }
        Ok((recibos::pendientes(&docs, convertidos, filtro), manuales))
    }

    fn ficha<'a>(&self, fichas: &'a mut HashMap<i64, Option<Cliente>>, id: i64) -> Result<Option<&'a Cliente>, ErrorApp> {
        let ficha = match fichas.entry(id) {
            std::collections::hash_map::Entry::Occupied(hueco) => hueco.into_mut(),
            std::collections::hash_map::Entry::Vacant(hueco) => hueco.insert(self.clientes.obtener(id)?),
        };
        Ok(ficha.as_ref())
    }

    fn fichas(&self, recibos: &[Recibo]) -> Result<HashMap<i64, Cliente>, ErrorApp> {
        let mut fichas = HashMap::new();
        for id in recibos.iter().filter_map(|r| r.cliente_id) {
            if let std::collections::hash_map::Entry::Vacant(hueco) = fichas.entry(id)
                && let Some(c) = self.clientes.obtener(id)?
            {
                hueco.insert(c);
            }
        }
        Ok(fichas)
    }

    fn empresa(&self) -> Result<DatosEmpresa, ErrorApp> {
        self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })
    }

    /// Por qué no se puede domiciliar un recibo (o `None` si se puede).
    fn motivo_no_domiciliable(r: &Recibo, cliente: Option<&Cliente>, manuales: &HashMap<i64, ReciboManual>) -> Option<String> {
        let Some(c) = cliente else {
            return Some(match r.plazo {
                RefRecibo::Plazo(_) => "el documento no tiene un cliente del fichero".to_string(),
                RefRecibo::Manual { .. } => "el cliente del recibo ya no existe".to_string(),
            });
        };
        if !sepa::importe_admitido(r.importe) {
            return Some("el importe debe ser positivo para domiciliarlo".into());
        }
        let manual = r.plazo.manual().and_then(|id| manuales.get(&id));
        Domiciliacion::de(c, manual).comprobar().err()
    }

    /// Recibos pendientes de un cliente y/o con vencimiento en un periodo.
    pub fn pendientes(&self, filtro: &FiltroRecibos) -> Result<Vec<ReciboPendiente>, ErrorApp> {
        let (lista, manuales) = self.todos(filtro)?;
        let fichas = self.fichas(&lista)?;
        Ok(lista
            .into_iter()
            .map(|recibo| {
                let motivo = Self::motivo_no_domiciliable(&recibo, recibo.cliente_id.and_then(|id| fichas.get(&id)), &manuales);
                ReciboPendiente { numero: recibo.numero(), concepto: recibo.concepto(), domiciliable: motivo.is_none(), motivo, recibo }
            })
            .collect())
    }

    /// Recibos pedidos, en el orden pedido; error si alguno no existe o ya está cobrado.
    fn elegidos(&self, plazos: &[RefRecibo]) -> Result<(Vec<Recibo>, HashMap<i64, ReciboManual>), ErrorApp> {
        if plazos.is_empty() {
            return Err(validacion("plazos", "elige al menos un recibo"));
        }
        let (todos, manuales) = self.todos(&FiltroRecibos::default())?;
        let mut vistos = Vec::new();
        let elegidos = plazos
            .iter()
            .filter(|p| {
                let nuevo = !vistos.contains(*p);
                vistos.push(**p);
                nuevo
            })
            .map(|p| {
                todos.iter().find(|r| r.plazo == *p).cloned().ok_or_else(|| ErrorApp::NoPermitido {
                    mensaje: format!("{} no está pendiente de cobro", describir(*p)),
                })
            })
            .collect::<Result<_, _>>()?;
        Ok((elegidos, manuales))
    }

    /// Datos que se enviarían a la plantilla de recibos.
    pub fn imprimibles(&self, plazos: &[RefRecibo]) -> Result<RecibosImprimibles, ErrorApp> {
        let (elegidos, manuales) = self.elegidos(plazos)?;
        let fichas = self.fichas(&elegidos)?;
        let empresa = self.empresa()?;
        let lugar = if empresa.poblacion.is_empty() { String::new() } else { format!("{}, ", empresa.poblacion) };
        Ok(RecibosImprimibles {
            empresa: empresa_imprimible(&empresa),
            expedicion: format!("{lugar}{}", fecha(self.reloj.hoy())),
            recibos: elegidos
                .iter()
                .map(|r| imprimible(r, r.cliente_id.and_then(|id| fichas.get(&id)), r.plazo.manual().and_then(|id| manuales.get(&id))))
                .collect(),
        })
    }

    /// PDF con los recibos (tres por hoja). No los marca como cobrados.
    pub fn pdf(&self, plazos: &[RefRecibo]) -> Result<Vec<u8>, ErrorApp> {
        let datos = self.imprimibles(plazos)?;
        let maquetador = self.maquetador.as_ref().ok_or_else(|| ErrorApp::NoPermitido { mensaje: "la impresión no está disponible en este programa".into() })?;
        maquetador.recibos(&datos).map_err(|e| ErrorApp::NoPermitido { mensaje: format!("no se pudo generar el PDF: {e}") })
    }

    // --- Recibos manuales ---

    /// Recibos manuales (pendientes y cobrados), con su número y el nombre del cliente.
    pub fn recibos_manuales(&self) -> Result<Vec<ReciboManualDetallado>, ErrorApp> {
        let mut fichas = HashMap::new();
        self.sepa
            .listar_recibos_manuales()?
            .into_iter()
            .map(|recibo| {
                let cliente = self.ficha(&mut fichas, recibo.datos.cliente_id)?.map(|c| c.datos.nombre.clone()).unwrap_or_default();
                Ok(ReciboManualDetallado { numero: recibo.numero(), cliente, recibo })
            })
            .collect()
    }

    pub fn recibo_manual(&self, id: i64) -> Result<ReciboManual, ErrorApp> {
        self.sepa.obtener_recibo_manual(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD_MANUAL, id })
    }

    fn validar_manual(&self, datos: DatosReciboManual) -> Result<DatosReciboManual, ErrorApp> {
        let datos = datos.validar(self.reloj.hoy())?;
        if self.clientes.obtener(datos.cliente_id)?.is_none() {
            return Err(validacion("cliente_id", "el cliente no existe"));
        }
        Ok(datos)
    }

    pub fn crear_recibo_manual(&self, datos: DatosReciboManual) -> Result<ReciboManual, ErrorApp> {
        let datos = self.validar_manual(datos)?;
        Ok(self.sepa.insertar_recibo_manual(&datos)?)
    }

    fn comprobar_editable(&self, id: i64) -> Result<ReciboManual, ErrorApp> {
        let recibo = self.recibo_manual(id)?;
        if recibo.cobrado {
            return Err(ErrorApp::NoPermitido {
                mensaje: format!("el recibo {} está en una remesa: deshazla o registra su devolución antes de cambiarlo", recibo.numero()),
            });
        }
        Ok(recibo)
    }

    /// Cambia un recibo manual mientras no esté remesado.
    pub fn actualizar_recibo_manual(&self, id: i64, datos: DatosReciboManual) -> Result<ReciboManual, ErrorApp> {
        self.comprobar_editable(id)?;
        let recibo = ReciboManual { id, datos: self.validar_manual(datos)?, cobrado: false };
        self.sepa.actualizar_recibo_manual(&recibo)?;
        Ok(recibo)
    }

    /// Borra un recibo manual mientras no esté remesado.
    pub fn borrar_recibo_manual(&self, id: i64) -> Result<(), ErrorApp> {
        self.comprobar_editable(id)?;
        self.sepa.borrar_recibo_manual(id)?;
        Ok(())
    }

    // --- Remesas ---

    /// Marca un recibo como cobrado o pendiente (sin borrar plazos pagados).
    pub(crate) fn marcar(&self, recibo: RefRecibo, cobrado: bool) -> Result<(), ErrorApp> {
        match recibo {
            RefRecibo::Plazo(p) => self.documentos.marcar_plazo_conservando(p.documento_id, p.numero, cobrado).map(|_| ()),
            RefRecibo::Manual { recibo_manual } => {
                let mut m = self.recibo_manual(recibo_manual)?;
                m.cobrado = cobrado;
                Ok(self.sepa.actualizar_recibo_manual(&m)?)
            }
        }
    }

    /// El recibo está cobrado (plazo pagado o recibo manual cobrado); `None` si ya no existe.
    pub(crate) fn cobrado(&self, recibo: RefRecibo) -> Result<Option<bool>, ErrorApp> {
        Ok(match recibo {
            RefRecibo::Plazo(p) => self
                .repositorio_documentos
                .obtener_documento(p.documento_id)?
                .and_then(|d| d.datos.plazos.iter().find(|q| q.numero == p.numero).map(|q| q.pagado)),
            RefRecibo::Manual { recibo_manual } => self.sepa.obtener_recibo_manual(recibo_manual)?.map(|m| m.cobrado),
        })
    }

    /// Genera el fichero SEPA de los recibos elegidos, guarda la remesa y marca los recibos como
    /// cobrados; con `cuenta_id`, apunta el abono del total en esa cuenta.
    pub fn generar_remesa(&self, solicitud: &SolicitudRemesa) -> Result<ResultadoRemesa, ErrorApp> {
        let empresa = self.empresa()?;
        let sufijo = self.sufijo()?;
        let mut errores = Vec::new();
        if empresa.iban.is_empty() {
            errores.push(ErrorCampo { campo: "iban", mensaje: "la empresa no tiene IBAN: indícalo en los datos de la empresa".into() });
        }
        if empresa.identificador_sepa.is_empty() {
            errores.push(ErrorCampo {
                campo: "identificador_sepa",
                mensaje: format!(
                    "la empresa no tiene identificador de acreedor SEPA (con su NIF y el sufijo {sufijo} sería {})",
                    sepa::identificador_acreedor(&empresa.nif, &sufijo)
                ),
            });
        }
        if !errores.is_empty() {
            return Err(ErrorApp::Validacion { errores });
        }
        let manana = self.reloj.hoy() + Days::new(1);
        if solicitud.fecha_cobro.is_some_and(|f| f < manana) {
            return Err(validacion("fecha_cobro", "la fecha de cobro debe ser posterior a hoy"));
        }
        if let Some(cuenta) = solicitud.cuenta_id {
            let cuenta = self.bancos()?.obtener_cuenta(cuenta)?;
            if !cuenta.datos.activa {
                return Err(validacion("cuenta_id", format!("la cuenta «{}» está desactivada", cuenta.datos.nombre)));
            }
        }

        let (elegidos, manuales) = self.elegidos(&solicitud.plazos)?;
        let fichas = self.fichas(&elegidos)?;
        let mut adeudos = Vec::new();
        let mut incluidos = Vec::new();
        let mut omitidos = Vec::new();
        for r in &elegidos {
            let cliente = r.cliente_id.and_then(|id| fichas.get(&id));
            if let Some(motivo) = Self::motivo_no_domiciliable(r, cliente, &manuales) {
                omitidos.push(ReciboOmitido { numero: r.numero(), cliente: r.cliente.clone(), motivo });
                continue;
            }
            let Some(c) = cliente else { continue };
            let cuenta = Domiciliacion::de(c, r.plazo.manual().and_then(|id| manuales.get(&id)));
            let fecha_cobro = solicitud.fecha_cobro.unwrap_or(r.vencimiento.max(manana));
            adeudos.push(Adeudo {
                referencia: r.numero(),
                importe: r.importe,
                fecha_cobro,
                secuencia: Secuencia::Recurrente,
                mandato: cuenta.mandato,
                fecha_firma: cuenta.fecha_firma.unwrap_or(fecha_cobro),
                deudor: c.datos.nombre_facturacion().into(),
                iban: cuenta.iban,
                bic: cuenta.bic,
                concepto: r.concepto(),
            });
            incluidos.push(ReciboRemesado {
                plazo: r.plazo,
                numero: r.numero(),
                cliente_id: c.id,
                cliente: c.datos.nombre.clone(),
                vencimiento: r.vencimiento,
                fecha_cobro,
                importe: r.importe,
            });
        }
        if !omitidos.is_empty() && !solicitud.omitir_no_domiciliables {
            let detalle = omitidos.iter().map(|o| format!("{} ({}): {}", o.numero, o.cliente, o.motivo)).collect::<Vec<_>>().join("; ");
            return Err(validacion("plazos", format!("hay recibos que no se pueden domiciliar: {detalle}")));
        }
        if adeudos.is_empty() {
            return Err(ErrorApp::NoPermitido { mensaje: "ninguno de los recibos elegidos se puede domiciliar".into() });
        }

        let hoy = self.reloj.hoy();
        let numero = self.sepa.listar_remesas()?.len() + 1;
        let remesa = RemesaSepa {
            identificador: format!("FACTORA-{}-{}-{numero}", empresa.codigo, hoy.format("%Y%m%d")),
            creacion: self.reloj.ahora().naive_local(),
            acreedor: Acreedor {
                nombre: empresa.nombre_facturacion().into(),
                iban: empresa.iban.clone(),
                bic: empresa.bic.clone(),
                // El sufijo (código de actividad) sale de la configuración de la empresa.
                identificador: sepa::con_sufijo(&empresa.identificador_sepa, &sufijo),
            },
            adeudos,
        };
        let xml = sepa::pain008(&remesa);
        let total: Decimal = incluidos.iter().map(|r| redondear(r.importe)).sum();

        let mut marcados: Vec<RefRecibo> = Vec::new();
        for r in &incluidos {
            if let Err(e) = self.marcar(r.plazo, true) {
                self.desmarcar(&marcados);
                return Err(e);
            }
            marcados.push(r.plazo);
        }
        let apunte_id = match solicitud.cuenta_id {
            Some(cuenta) => {
                let concepto: String = format!("Remesa SEPA {}", remesa.identificador).chars().take(LONGITUD_CONCEPTO_APUNTE).collect();
                let datos = DatosApunte {
                    fecha: incluidos.iter().map(|r| r.fecha_cobro).min().unwrap_or(manana),
                    concepto,
                    importe: total,
                    documento_id: None,
                    notas: format!("{} recibos domiciliados", incluidos.len()),
                };
                match self.bancos().and_then(|b| b.crear_apunte(cuenta, datos)) {
                    Ok(a) => Some(a.id),
                    Err(e) => {
                        self.desmarcar(&marcados);
                        return Err(e);
                    }
                }
            }
            None => None,
        };
        let datos = DatosRemesa {
            identificador: remesa.identificador,
            fecha: hoy,
            total,
            recibos: incluidos,
            xml: xml.clone(),
            cuenta_id: solicitud.cuenta_id.filter(|_| apunte_id.is_some()),
            apunte_id,
        };
        let guardada = match self.sepa.insertar_remesa(&datos) {
            Ok(r) => r,
            Err(e) => {
                self.desmarcar(&marcados);
                if let (Some(id), Ok(b)) = (apunte_id, self.bancos()) {
                    let _ = b.borrar_apunte(id);
                }
                return Err(e.into());
            }
        };
        // Con la opción `borrar_plazos_pagados`, los documentos cobrados enteros pierden sus plazos
        // (y esos recibos ya no se reabren al deshacer la remesa).
        let mut documentos: Vec<i64> = marcados.iter().filter_map(|p| p.plazo()).map(|p| p.documento_id).collect();
        documentos.sort_unstable();
        documentos.dedup();
        for id in documentos {
            self.documentos.borrar_plazos_pagados(self.documentos.obtener(id)?)?;
        }
        Ok(ResultadoRemesa { remesa: guardada.resumen(), xml, omitidos })
    }

    /// Vuelve a dejar pendientes los recibos (se usa para deshacer y si algo falla a medias).
    fn desmarcar(&self, recibos: &[RefRecibo]) -> Vec<String> {
        recibos.iter().filter_map(|r| self.marcar(*r, false).err().map(|e| format!("{}: {e}", describir(*r)))).collect()
    }

    /// Remesas con sus devoluciones contadas.
    pub fn remesas(&self) -> Result<Vec<ResumenRemesa>, ErrorApp> {
        let devoluciones = self.sepa.listar_devoluciones()?;
        Ok(self
            .sepa
            .listar_remesas()?
            .iter()
            .map(|r| {
                let suyas: Vec<_> = devoluciones.iter().filter(|d| d.datos.remesa_id == r.id).collect();
                ResumenRemesa {
                    devueltos: suyas.len(),
                    importe_devuelto: suyas.iter().map(|d| d.datos.recibo.importe).sum(),
                    ..r.resumen()
                }
            })
            .collect())
    }

    pub fn remesa(&self, id: i64) -> Result<Remesa, ErrorApp> {
        self.sepa.obtener_remesa(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    /// Deshace una remesa: sus recibos vuelven a quedar pendientes de cobro y se borra el apunte
    /// del abono. Los recibos que ya no existen (documento borrado o plazos recalculados) se
    /// ignoran. No se puede deshacer una remesa con devoluciones registradas.
    pub fn deshacer_remesa(&self, id: i64) -> Result<ResumenRemesa, ErrorApp> {
        let remesa = self.remesa(id)?;
        if remesa.deshecha {
            return Err(ErrorApp::NoPermitido { mensaje: format!("la remesa {} ya está deshecha", remesa.datos.identificador) });
        }
        if self.sepa.listar_devoluciones()?.iter().any(|d| d.datos.remesa_id == id) {
            return Err(ErrorApp::NoPermitido {
                mensaje: format!("la remesa {} tiene devoluciones registradas: anúlalas antes de deshacerla", remesa.datos.identificador),
            });
        }
        let mut vigentes = Vec::new();
        for r in &remesa.datos.recibos {
            if self.cobrado(r.plazo)? == Some(true) {
                vigentes.push(r.plazo);
            }
        }
        let fallos = self.desmarcar(&vigentes);
        if !fallos.is_empty() {
            return Err(ErrorApp::NoPermitido { mensaje: format!("no se pudieron reabrir algunos recibos: {}", fallos.join("; ")) });
        }
        if let Some(apunte) = remesa.datos.apunte_id {
            // Si el usuario ya lo borró a mano, no hay nada que hacer.
            match self.bancos().and_then(|b| b.borrar_apunte(apunte)) {
                Ok(()) | Err(ErrorApp::NoEncontrado { .. }) => {}
                Err(e) => return Err(e),
            }
        }
        self.sepa.marcar_remesa_deshecha(id)?;
        Ok(Remesa { deshecha: true, ..remesa }.resumen())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use factora_core::banco::DatosCuenta;
    use factora_core::cliente::DatosCliente;
    use factora_core::documento::{DatosDocumento, Linea, Tercero, TipoDocumento};
    use factora_core::plazos::FormaPago;
    use factora_core::recibos::RefPlazo;
    use rust_decimal_macros::dec;

    use super::*;
    use factora_core::configuracion::Configuracion;
    use crate::impresion::tests::MaquetadorFalso;
    use crate::pruebas::{app_y_repositorios, fecha};
    use crate::{Aplicacion, RepositorioEmpresa};

    /// Empresa con IBAN, Ana (domiciliable) y Luis (sin cuenta), cada uno con una factura de
    /// 121 € en dos plazos (30/60 días).
    pub(crate) fn preparar() -> (Aplicacion, i64, i64) {
        let (app, repos) = app_y_repositorios();
        let mut empresa = repos.obtener_empresa().unwrap().unwrap();
        empresa.iban = "ES3615638328247883653330".into();
        empresa.poblacion = "Aroche".into();
        repos.guardar_empresa(&empresa).unwrap();
        let app = app.con_maquetador(Arc::new(MaquetadorFalso));
        let ana = app
            .clientes
            .crear(DatosCliente {
                nombre: "Ana".into(),
                nif: "75546719E".into(),
                iban: "ES9121000418450200051332".into(),
                mandato_referencia: "M-1".into(),
                mandato_fecha: Some(fecha(1, 1)),
                ..Default::default()
            })
            .unwrap();
        let luis = app.clientes.crear(DatosCliente { nombre: "Luis".into(), nif: "00000000T".into(), ..Default::default() }).unwrap();
        let mut ids = Vec::new();
        for cliente in [ana.id, luis.id] {
            let mut d = DatosDocumento::nuevo(TipoDocumento::Factura, fecha(20, 10));
            d.tercero = Tercero { id: Some(cliente), ..Default::default() };
            d.lineas = vec![Linea { descripcion: "Servicio".into(), cantidad: dec!(1), precio: dec!(100), iva: dec!(21), ..Default::default() }];
            d.forma_pago = Some(FormaPago::a_meses("30/60", &[1, 2]));
            ids.push(app.documentos.crear(d, true).unwrap().id);
        }
        (app, ids[0], ids[1])
    }

    pub(crate) fn con_identificador(app: &Aplicacion) {
        let mut e = app.empresa.obtener().unwrap();
        e.identificador_sepa = "ES98ZZZ12345671F".into();
        app.empresa.actualizar(e).unwrap();
    }

    pub(crate) fn plazo(documento_id: i64, numero: u32) -> RefRecibo {
        RefRecibo::Plazo(RefPlazo { documento_id, numero })
    }

    pub(crate) fn manual(cliente_id: i64, importe: Decimal) -> DatosReciboManual {
        DatosReciboManual {
            cliente_id,
            vencimiento: Some(fecha(5, 11)),
            importe,
            concepto: "Cuota de noviembre".into(),
            ..Default::default()
        }
    }

    fn ana(app: &Aplicacion) -> i64 {
        app.clientes.listar("Ana").unwrap()[0].id
    }

    #[test]
    fn lista_pendientes_con_su_situacion_sepa() {
        let (app, f1, _) = preparar();
        let todos = app.recibos.pendientes(&FiltroRecibos::default()).unwrap();
        assert_eq!(todos.len(), 4);
        let de_ana: Vec<_> = todos.iter().filter(|r| r.recibo.plazo.plazo().unwrap().documento_id == f1).collect();
        assert!(de_ana.iter().all(|r| r.domiciliable));
        let de_luis = todos.iter().find(|r| r.recibo.plazo.plazo().unwrap().documento_id != f1).unwrap();
        assert_eq!(de_luis.motivo.as_deref(), Some("el cliente no tiene IBAN"));
        assert_eq!(todos[0].numero, "2600001-1");
    }

    #[test]
    fn imprime_recibos_sin_cobrarlos() {
        let (app, f1, _) = preparar();
        let plazos = [plazo(f1, 2)];
        let datos = app.recibos.imprimibles(&plazos).unwrap();
        let r = &datos.recibos[0];
        assert_eq!((r.numero.as_str(), r.vencimiento.as_str(), r.importe.as_str()), ("2600001-2", "20/12/2026", "60,50 €"));
        assert_eq!(r.importe_letra, "sesenta euros con cincuenta céntimos");
        assert_eq!((r.cliente.nombre.as_str(), r.iban.as_str()), ("Ana", "ES91 2100 0418 4502 0005 1332"));
        assert_eq!(datos.expedicion, "Aroche, 20/10/2026");
        assert_eq!(app.recibos.pdf(&plazos).unwrap(), b"recibos:1");
        assert_eq!(app.recibos.pendientes(&FiltroRecibos::default()).unwrap().len(), 4, "imprimir no cobra");
        assert!(app.recibos.pdf(&[]).is_err());
    }

    #[test]
    fn remesa_marca_cobrados_y_se_deshace() {
        let (app, f1, f2) = preparar();
        let plazos = vec![plazo(f1, 1), plazo(f1, 2), plazo(f2, 1)];
        let solicitud = SolicitudRemesa { plazos: plazos.clone(), ..Default::default() };
        let error = app.recibos.generar_remesa(&solicitud).unwrap_err();
        assert!(matches!(&error, ErrorApp::Validacion { errores } if errores[0].campo == "identificador_sepa" && errores[0].mensaje.contains("sufijo 000 sería ES9800012345671F")));
        con_identificador(&app);
        assert!(matches!(app.recibos.generar_remesa(&solicitud), Err(ErrorApp::Validacion { .. })), "Luis no tiene mandato");
        let pasada = SolicitudRemesa { fecha_cobro: Some(fecha(20, 10)), omitir_no_domiciliables: true, ..solicitud.clone() };
        assert!(matches!(app.recibos.generar_remesa(&pasada), Err(ErrorApp::Validacion { .. })), "fecha de cobro de hoy");

        let r = app.recibos.generar_remesa(&SolicitudRemesa { omitir_no_domiciliables: true, ..solicitud }).unwrap();
        assert_eq!((r.remesa.recibos, r.remesa.total), (2, dec!(121.00)));
        assert_eq!(r.omitidos.len(), 1);
        assert_eq!(r.remesa.identificador, "FACTORA-00001-20261020-1");
        assert!(r.xml.contains("<NbOfTxs>2</NbOfTxs>") && r.xml.contains("<ReqdColltnDt>2026-11-20</ReqdColltnDt>"));
        assert!(r.xml.contains("<MndtId>M-1</MndtId>") && r.xml.contains("<EndToEndId>2600001-2</EndToEndId>"));
        assert!(r.xml.contains("<Id>ES9800012345671F</Id>") && !r.xml.contains("ZZZ"), "el sufijo sale de la configuración");
        assert_eq!(app.documentos.obtener(f1).unwrap().pendiente, dec!(0), "los plazos remesados quedan cobrados");
        assert!(matches!(app.recibos.generar_remesa(&SolicitudRemesa { plazos: plazos[..1].to_vec(), ..Default::default() }), Err(ErrorApp::NoPermitido { .. })));

        assert_eq!(app.recibos.remesas().unwrap().len(), 1);
        assert_eq!(app.recibos.remesa(r.remesa.id).unwrap().datos.xml, r.xml);
        let deshecha = app.recibos.deshacer_remesa(r.remesa.id).unwrap();
        assert!(deshecha.deshecha);
        assert_eq!(app.documentos.obtener(f1).unwrap().pendiente, dec!(121.00));
        assert!(matches!(app.recibos.deshacer_remesa(r.remesa.id), Err(ErrorApp::NoPermitido { .. })));
        assert!(matches!(app.recibos.remesa(99), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn sufijo_y_borrado_de_plazos_de_la_configuracion() {
        let (app, f1, _) = preparar();
        con_identificador(&app);
        let c = Configuracion { sufijo_recibos: "A01".into(), borrar_plazos_pagados: true, ..Default::default() };
        app.configuracion.actualizar(c).unwrap();
        assert_eq!(app.recibos.identificador_acreedor("12345671F", "").unwrap(), "ES98A0112345671F");
        assert_eq!(app.recibos.identificador_acreedor("12345671F", "zzz").unwrap(), "ES98ZZZ12345671F");

        let solo_uno = SolicitudRemesa { plazos: vec![plazo(f1, 1)], ..Default::default() };
        let r = app.recibos.generar_remesa(&solo_uno).unwrap();
        assert!(r.xml.contains("<Id>ES98A0112345671F</Id>"));
        assert_eq!(app.documentos.obtener(f1).unwrap().datos.plazos.len(), 2, "queda un plazo pendiente: no se borra nada");

        let resto = SolicitudRemesa { plazos: vec![plazo(f1, 2)], ..Default::default() };
        let r = app.recibos.generar_remesa(&resto).unwrap();
        let f = app.documentos.obtener(f1).unwrap();
        assert!(f.datos.plazos.is_empty() && f.pendiente.is_zero(), "cobrado entero: plazos borrados");
        assert!(app.recibos.pendientes(&FiltroRecibos::default()).unwrap().iter().all(|p| p.recibo.plazo.plazo().unwrap().documento_id != f1));
        app.recibos.deshacer_remesa(r.remesa.id).unwrap();
        assert!(app.documentos.obtener(f1).unwrap().pendiente.is_zero(), "sin plazos no hay nada que reabrir");
    }

    #[test]
    fn recibos_manuales_se_crean_imprimen_y_remesan() {
        let (app, f1, _) = preparar();
        con_identificador(&app);
        let ana = ana(&app);
        assert!(matches!(app.recibos.crear_recibo_manual(manual(99, dec!(25))), Err(ErrorApp::Validacion { .. })), "cliente inexistente");
        assert!(matches!(app.recibos.crear_recibo_manual(manual(ana, dec!(0))), Err(ErrorApp::Validacion { .. })));
        let m = app.recibos.crear_recibo_manual(manual(ana, dec!(25))).unwrap();
        assert_eq!((m.numero(), m.datos.fecha), ("RM00001".to_string(), Some(fecha(20, 10))));
        let cambiado = app.recibos.actualizar_recibo_manual(m.id, manual(ana, dec!(30))).unwrap();
        assert_eq!(cambiado.datos.importe, dec!(30));
        let lista = app.recibos.recibos_manuales().unwrap();
        assert_eq!((lista[0].numero.as_str(), lista[0].cliente.as_str()), ("RM00001", "Ana"));

        let pendientes = app.recibos.pendientes(&FiltroRecibos::default()).unwrap();
        let p = pendientes.iter().find(|p| p.numero == "RM00001").unwrap();
        assert!(p.domiciliable && p.concepto == "Cuota de noviembre");
        let refm = RefRecibo::Manual { recibo_manual: m.id };
        let datos = app.recibos.imprimibles(&[refm]).unwrap();
        assert_eq!((datos.recibos[0].documento.as_str(), datos.recibos[0].importe.as_str()), ("Recibo manual", "30,00 €"));

        let r = app.recibos.generar_remesa(&SolicitudRemesa { plazos: vec![refm, plazo(f1, 1)], ..Default::default() }).unwrap();
        assert_eq!(r.remesa.total, dec!(90.50));
        assert!(r.xml.contains("<EndToEndId>RM00001</EndToEndId>") && r.xml.contains("<Ustrd>Cuota de noviembre</Ustrd>"));
        assert!(app.recibos.recibo_manual(m.id).unwrap().cobrado);
        assert!(matches!(app.recibos.actualizar_recibo_manual(m.id, manual(ana, dec!(1))), Err(ErrorApp::NoPermitido { .. })));
        assert!(matches!(app.recibos.borrar_recibo_manual(m.id), Err(ErrorApp::NoPermitido { .. })));
        assert!(app.recibos.pendientes(&FiltroRecibos::default()).unwrap().iter().all(|p| p.numero != "RM00001"));

        app.recibos.deshacer_remesa(r.remesa.id).unwrap();
        assert!(!app.recibos.recibo_manual(m.id).unwrap().cobrado);
        app.recibos.borrar_recibo_manual(m.id).unwrap();
        assert!(matches!(app.recibos.recibo_manual(m.id), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn recibo_manual_con_su_propia_cuenta_y_mandato() {
        let (app, _, _) = preparar();
        con_identificador(&app);
        let luis = app.clientes.listar("Luis").unwrap()[0].id;
        let sin_cuenta = app.recibos.crear_recibo_manual(manual(luis, dec!(10))).unwrap();
        let propio = DatosReciboManual {
            iban: "ES7921000813610123456789".into(),
            mandato_referencia: "M-LUIS".into(),
            mandato_fecha: Some(fecha(1, 10)),
            ..manual(luis, dec!(12))
        };
        let con_cuenta = app.recibos.crear_recibo_manual(propio).unwrap();
        let pendientes = app.recibos.pendientes(&FiltroRecibos { cliente_id: Some(luis), ..Default::default() }).unwrap();
        let estado = |n: &str| pendientes.iter().find(|p| p.numero == n).unwrap().domiciliable;
        assert!(!estado(&sin_cuenta.numero()) && estado(&con_cuenta.numero()));
        let r = app
            .recibos
            .generar_remesa(&SolicitudRemesa { plazos: vec![RefRecibo::Manual { recibo_manual: con_cuenta.id }], ..Default::default() })
            .unwrap();
        assert!(r.xml.contains("<MndtId>M-LUIS</MndtId>") && r.xml.contains("<IBAN>ES7921000813610123456789</IBAN>"));
    }

    #[test]
    fn remesa_con_apunte_en_el_banco() {
        let (app, f1, _) = preparar();
        con_identificador(&app);
        let cuenta = app.bancos.crear_cuenta(DatosCuenta { nombre: "Banco".into(), ..Default::default() }).unwrap();
        let solicitud = SolicitudRemesa { plazos: vec![plazo(f1, 1), plazo(f1, 2)], cuenta_id: Some(cuenta.id), ..Default::default() };
        assert!(matches!(
            app.recibos.generar_remesa(&SolicitudRemesa { cuenta_id: Some(99), ..solicitud.clone() }),
            Err(ErrorApp::NoEncontrado { .. })
        ));
        let r = app.recibos.generar_remesa(&solicitud).unwrap();
        assert_eq!(r.remesa.cuenta_id, Some(cuenta.id));
        let apuntes = app.bancos.apuntes(cuenta.id, None, None).unwrap();
        assert_eq!(apuntes.len(), 1);
        assert_eq!((apuntes[0].datos.importe, apuntes[0].datos.fecha), (dec!(121.00), fecha(20, 11)));
        assert_eq!(apuntes[0].datos.concepto, "Remesa SEPA FACTORA-00001-20261020-1");
        app.recibos.deshacer_remesa(r.remesa.id).unwrap();
        assert!(app.bancos.apuntes(cuenta.id, None, None).unwrap().is_empty(), "deshacer borra el abono");
    }
}
