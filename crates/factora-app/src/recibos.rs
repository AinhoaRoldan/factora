//! Impresión de recibos y remesas de adeudos directos SEPA (Listados → Impresión de recibos).
//!
//! Los recibos son los plazos pendientes de facturas y de albaranes sin facturar. Imprimirlos no
//! los marca como cobrados; generar la remesa sí (como el «A disco» de FactuCont) y se puede
//! deshacer. **Diferencia intencionada**: FactuCont solo permite deshacer la última remesa antes
//! de salir del programa; Factora guarda cada remesa (con su XML) y deshace cualquiera que no se
//! haya deshecho ya.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{Days, NaiveDate};
use factora_core::cliente::Cliente;
use factora_core::dinero::{euros, redondear};
use factora_core::documento::FiltroDocumentos;
use factora_core::empresa::DatosEmpresa;
use factora_core::recibos::{self, FiltroRecibos, Recibo, RefPlazo};
use factora_core::sepa::{self, Acreedor, Adeudo, RemesaSepa, Secuencia};
use factora_core::validacion::ErrorCampo;
use factora_core::{iban, letras};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::impresion::{EmpresaImprimible, Maquetador, TerceroImprimible};
use crate::reloj::Reloj;
use crate::{RepositorioClientes, RepositorioConfiguracion, RepositorioDocumentos, RepositorioEmpresa, ServicioDocumentos};

const ENTIDAD: &str = "remesa";

/// Recibo incluido en una remesa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ReciboRemesado {
    pub plazo: RefPlazo,
    /// Número del recibo («2600007-1»).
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
}

impl Remesa {
    pub fn resumen(&self) -> ResumenRemesa {
        ResumenRemesa {
            id: self.id,
            identificador: self.datos.identificador.clone(),
            fecha: self.datos.fecha,
            recibos: self.datos.recibos.len(),
            total: self.datos.total,
            deshecha: self.deshecha,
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

/// Recibo pendiente con lo necesario para domiciliarlo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ReciboPendiente {
    #[serde(flatten)]
    pub recibo: Recibo,
    /// «2600007-1».
    pub numero: String,
    pub concepto: String,
    /// El cliente tiene IBAN y mandato SEPA.
    pub domiciliable: bool,
    /// Por qué no se puede domiciliar.
    pub motivo: Option<String>,
}

/// Petición de remesa.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SolicitudRemesa {
    pub plazos: Vec<RefPlazo>,
    /// Fecha de cobro para todos los recibos; por omisión, su vencimiento (y como pronto, mañana).
    pub fecha_cobro: Option<NaiveDate>,
    /// Deja fuera los recibos de clientes sin IBAN o sin mandato en vez de rechazar la remesa
    /// (la casilla «Ignorar sin IBAN/BIC» de FactuCont).
    pub omitir_no_domiciliables: bool,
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

/// Recibo listo para la plantilla; con la ficha del cliente se usan sus datos y su cuenta.
pub fn imprimible(recibo: &Recibo, cliente: Option<&Cliente>) -> ReciboImprimible {
    let (tercero, cuenta) = match cliente {
        Some(c) => (
            TerceroImprimible {
                nombre: c.datos.nombre_facturacion().into(),
                nif: c.datos.nif.clone(),
                direccion: c.datos.direccion.clone(),
                poblacion: poblacion(&c.datos.codigo_postal, &c.datos.poblacion, &c.datos.provincia),
            },
            if c.datos.iban.is_empty() { String::new() } else { iban::agrupado(&c.datos.iban) },
        ),
        None => (
            TerceroImprimible { nombre: recibo.cliente.clone(), nif: recibo.nif.clone(), direccion: String::new(), poblacion: String::new() },
            String::new(),
        ),
    };
    ReciboImprimible {
        numero: recibo.numero(),
        documento: recibo.documento.clone(),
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

/// Casos de uso de recibos y remesas.
#[derive(Clone)]
pub struct ServicioRecibos {
    documentos: ServicioDocumentos,
    repositorio_documentos: Arc<dyn RepositorioDocumentos>,
    clientes: Arc<dyn RepositorioClientes>,
    empresa: Arc<dyn RepositorioEmpresa>,
    remesas: Arc<dyn RepositorioRemesas>,
    configuracion: Arc<dyn RepositorioConfiguracion>,
    maquetador: Option<Arc<dyn Maquetador>>,
    reloj: Arc<dyn Reloj>,
}

impl ServicioRecibos {
    pub fn new(
        documentos: ServicioDocumentos,
        repositorio_documentos: Arc<dyn RepositorioDocumentos>,
        clientes: Arc<dyn RepositorioClientes>,
        empresa: Arc<dyn RepositorioEmpresa>,
        remesas: Arc<dyn RepositorioRemesas>,
        configuracion: Arc<dyn RepositorioConfiguracion>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { documentos, repositorio_documentos, clientes, empresa, remesas, configuracion, maquetador: None, reloj }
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

    pub fn con_maquetador(self, maquetador: Arc<dyn Maquetador>) -> Self {
        Self { maquetador: Some(maquetador), ..self }
    }

    fn todos(&self) -> Result<Vec<Recibo>, ErrorApp> {
        let docs = self.repositorio_documentos.documentos(&FiltroDocumentos::default())?;
        Ok(recibos::pendientes(&docs, &FiltroRecibos::default()))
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

    /// Recibos pendientes de un cliente y/o con vencimiento en un periodo.
    pub fn pendientes(&self, filtro: &FiltroRecibos) -> Result<Vec<ReciboPendiente>, ErrorApp> {
        let docs = self.repositorio_documentos.documentos(&FiltroDocumentos::default())?;
        let lista = recibos::pendientes(&docs, filtro);
        let fichas = self.fichas(&lista)?;
        Ok(lista
            .into_iter()
            .map(|recibo| {
                let motivo = match recibo.cliente_id.and_then(|id| fichas.get(&id)) {
                    Some(c) => c.datos.domiciliable().err(),
                    None => Some("el documento no tiene un cliente del fichero".to_string()),
                };
                ReciboPendiente { numero: recibo.numero(), concepto: recibo.concepto(), domiciliable: motivo.is_none(), motivo, recibo }
            })
            .collect())
    }

    /// Recibos pedidos, en el orden pedido; error si alguno no existe o ya está cobrado.
    fn elegidos(&self, plazos: &[RefPlazo]) -> Result<Vec<Recibo>, ErrorApp> {
        if plazos.is_empty() {
            return Err(validacion("plazos", "elige al menos un recibo"));
        }
        let todos = self.todos()?;
        let mut vistos = Vec::new();
        plazos
            .iter()
            .filter(|p| {
                let nuevo = !vistos.contains(*p);
                vistos.push(**p);
                nuevo
            })
            .map(|p| {
                todos.iter().find(|r| r.plazo == *p).cloned().ok_or_else(|| ErrorApp::NoPermitido {
                    mensaje: format!("el plazo {} del documento {} no está pendiente de cobro", p.numero, p.documento_id),
                })
            })
            .collect()
    }

    /// Datos que se enviarían a la plantilla de recibos.
    pub fn imprimibles(&self, plazos: &[RefPlazo]) -> Result<RecibosImprimibles, ErrorApp> {
        let elegidos = self.elegidos(plazos)?;
        let fichas = self.fichas(&elegidos)?;
        let empresa = self.empresa()?;
        let lugar = if empresa.poblacion.is_empty() { String::new() } else { format!("{}, ", empresa.poblacion) };
        Ok(RecibosImprimibles {
            empresa: empresa_imprimible(&empresa),
            expedicion: format!("{lugar}{}", fecha(self.reloj.hoy())),
            recibos: elegidos.iter().map(|r| imprimible(r, r.cliente_id.and_then(|id| fichas.get(&id)))).collect(),
        })
    }

    /// PDF con los recibos (tres por hoja). No los marca como cobrados.
    pub fn pdf(&self, plazos: &[RefPlazo]) -> Result<Vec<u8>, ErrorApp> {
        let datos = self.imprimibles(plazos)?;
        let maquetador = self.maquetador.as_ref().ok_or_else(|| ErrorApp::NoPermitido { mensaje: "la impresión no está disponible en este programa".into() })?;
        maquetador.recibos(&datos).map_err(|e| ErrorApp::NoPermitido { mensaje: format!("no se pudo generar el PDF: {e}") })
    }

    /// Genera el fichero SEPA de los recibos elegidos, guarda la remesa y marca los plazos como cobrados.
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

        let elegidos = self.elegidos(&solicitud.plazos)?;
        let fichas = self.fichas(&elegidos)?;
        let mut adeudos = Vec::new();
        let mut incluidos = Vec::new();
        let mut omitidos = Vec::new();
        for r in &elegidos {
            let cliente = r.cliente_id.and_then(|id| fichas.get(&id));
            let comprobado = cliente
                .ok_or_else(|| "el documento no tiene un cliente del fichero".to_string())
                .and_then(|c| c.datos.domiciliable().map(|()| c));
            let c = match comprobado {
                Ok(c) => c,
                Err(motivo) => {
                    omitidos.push(ReciboOmitido { numero: r.numero(), cliente: r.cliente.clone(), motivo });
                    continue;
                }
            };
            let fecha_cobro = solicitud.fecha_cobro.unwrap_or(r.vencimiento.max(manana));
            adeudos.push(Adeudo {
                referencia: r.numero(),
                importe: r.importe,
                fecha_cobro,
                secuencia: Secuencia::Recurrente,
                mandato: c.datos.mandato_referencia.clone(),
                fecha_firma: c.datos.mandato_fecha.unwrap_or(fecha_cobro),
                deudor: c.datos.nombre_facturacion().into(),
                iban: c.datos.iban.clone(),
                bic: c.datos.bic.clone(),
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
        let numero = self.remesas.listar_remesas()?.len() + 1;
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

        let mut marcados: Vec<RefPlazo> = Vec::new();
        for r in &incluidos {
            if let Err(e) = self.documentos.marcar_plazo_conservando(r.plazo.documento_id, r.plazo.numero, true) {
                self.desmarcar(&marcados);
                return Err(e);
            }
            marcados.push(r.plazo);
        }
        let datos = DatosRemesa {
            identificador: remesa.identificador,
            fecha: hoy,
            total: incluidos.iter().map(|r| redondear(r.importe)).sum(),
            recibos: incluidos,
            xml: xml.clone(),
        };
        let guardada = match self.remesas.insertar_remesa(&datos) {
            Ok(r) => r,
            Err(e) => {
                self.desmarcar(&marcados);
                return Err(e.into());
            }
        };
        // Con la opción `borrar_plazos_pagados`, los documentos cobrados enteros pierden sus plazos
        // (y esos recibos ya no se reabren al deshacer la remesa).
        let mut documentos: Vec<i64> = marcados.iter().map(|p| p.documento_id).collect();
        documentos.sort_unstable();
        documentos.dedup();
        for id in documentos {
            self.documentos.borrar_plazos_pagados(self.documentos.obtener(id)?)?;
        }
        Ok(ResultadoRemesa { remesa: guardada.resumen(), xml, omitidos })
    }

    /// Vuelve a dejar pendientes los plazos (se usa para deshacer y si algo falla a medias).
    fn desmarcar(&self, plazos: &[RefPlazo]) -> Vec<String> {
        plazos
            .iter()
            .filter_map(|p| self.documentos.marcar_plazo_conservando(p.documento_id, p.numero, false).err().map(|e| format!("{}-{}: {e}", p.documento_id, p.numero)))
            .collect()
    }

    pub fn remesas(&self) -> Result<Vec<ResumenRemesa>, ErrorApp> {
        Ok(self.remesas.listar_remesas()?.iter().map(Remesa::resumen).collect())
    }

    pub fn remesa(&self, id: i64) -> Result<Remesa, ErrorApp> {
        self.remesas.obtener_remesa(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    /// Deshace una remesa: sus recibos vuelven a quedar pendientes de cobro. Los plazos que ya no
    /// existen (documento borrado o plazos recalculados) se ignoran.
    pub fn deshacer_remesa(&self, id: i64) -> Result<ResumenRemesa, ErrorApp> {
        let remesa = self.remesa(id)?;
        if remesa.deshecha {
            return Err(ErrorApp::NoPermitido { mensaje: format!("la remesa {} ya está deshecha", remesa.datos.identificador) });
        }
        let vigentes: Vec<RefPlazo> = remesa
            .datos
            .recibos
            .iter()
            .map(|r| r.plazo)
            .filter(|p| {
                self.repositorio_documentos
                    .obtener_documento(p.documento_id)
                    .ok()
                    .flatten()
                    .is_some_and(|d| d.datos.plazos.iter().any(|q| q.numero == p.numero && q.pagado))
            })
            .collect();
        let fallos = self.desmarcar(&vigentes);
        if !fallos.is_empty() {
            return Err(ErrorApp::NoPermitido { mensaje: format!("no se pudieron reabrir algunos plazos: {}", fallos.join("; ")) });
        }
        self.remesas.marcar_remesa_deshecha(id)?;
        Ok(Remesa { deshecha: true, ..remesa }.resumen())
    }
}

#[cfg(test)]
mod tests {
    use factora_core::cliente::DatosCliente;
    use factora_core::documento::{DatosDocumento, Linea, Tercero, TipoDocumento};
    use factora_core::plazos::FormaPago;
    use rust_decimal_macros::dec;

    use super::*;
    use factora_core::configuracion::Configuracion;
    use crate::impresion::tests::MaquetadorFalso;
    use crate::pruebas::{app_y_repositorios, fecha};
    use crate::{Aplicacion, RepositorioEmpresa};

    fn preparar() -> (Aplicacion, i64, i64) {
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

    fn con_identificador(app: &Aplicacion) {
        let mut e = app.empresa.obtener().unwrap();
        e.identificador_sepa = "ES98ZZZ12345671F".into();
        app.empresa.actualizar(e).unwrap();
    }

    #[test]
    fn lista_pendientes_con_su_situacion_sepa() {
        let (app, f1, _) = preparar();
        let todos = app.recibos.pendientes(&FiltroRecibos::default()).unwrap();
        assert_eq!(todos.len(), 4);
        let de_ana: Vec<_> = todos.iter().filter(|r| r.recibo.plazo.documento_id == f1).collect();
        assert!(de_ana.iter().all(|r| r.domiciliable));
        let de_luis = todos.iter().find(|r| r.recibo.plazo.documento_id != f1).unwrap();
        assert_eq!(de_luis.motivo.as_deref(), Some("el cliente no tiene IBAN"));
        assert_eq!(todos[0].numero, "2600001-1");
    }

    #[test]
    fn imprime_recibos_sin_cobrarlos() {
        let (app, f1, _) = preparar();
        let plazos = [RefPlazo { documento_id: f1, numero: 2 }];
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
        let plazos = vec![RefPlazo { documento_id: f1, numero: 1 }, RefPlazo { documento_id: f1, numero: 2 }, RefPlazo { documento_id: f2, numero: 1 }];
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

        let solo_uno = SolicitudRemesa { plazos: vec![RefPlazo { documento_id: f1, numero: 1 }], ..Default::default() };
        let r = app.recibos.generar_remesa(&solo_uno).unwrap();
        assert!(r.xml.contains("<Id>ES98A0112345671F</Id>"));
        assert_eq!(app.documentos.obtener(f1).unwrap().datos.plazos.len(), 2, "queda un plazo pendiente: no se borra nada");

        let resto = SolicitudRemesa { plazos: vec![RefPlazo { documento_id: f1, numero: 2 }], ..Default::default() };
        let r = app.recibos.generar_remesa(&resto).unwrap();
        let f = app.documentos.obtener(f1).unwrap();
        assert!(f.datos.plazos.is_empty() && f.pendiente.is_zero(), "cobrado entero: plazos borrados");
        assert!(app.recibos.pendientes(&FiltroRecibos::default()).unwrap().iter().all(|p| p.recibo.plazo.documento_id != f1));
        app.recibos.deshacer_remesa(r.remesa.id).unwrap();
        assert!(app.documentos.obtener(f1).unwrap().pendiente.is_zero(), "sin plazos no hay nada que reabrir");
    }
}
