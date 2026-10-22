//! Devoluciones y rechazos de recibos remesados: a mano desde la pantalla o leyendo el fichero
//! que da el banco (pain.002 o camt.054, véase [`factora_core::devoluciones`]).
//!
//! Una devolución deja el recibo (plazo del documento o recibo manual) otra vez pendiente de cobro
//! con su motivo y, si la remesa apuntó su abono en una cuenta bancaria, apunta en esa cuenta el
//! cargo del recibo devuelto. Se puede anular mientras el recibo siga pendiente.
//!
//! **Diferencia intencionada**: FactuCont no registra devoluciones de recibos.

use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::banco::{DatosApunte, LONGITUD_CONCEPTO as LONGITUD_CONCEPTO_APUNTE};
use factora_core::devoluciones::{self as nucleo, ClaseDevolucion};
use factora_core::sepa;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::recibos::{ReciboRemesado, Remesa, RepositorioSepa, ServicioRecibos};

const ENTIDAD: &str = "devolución";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosDevolucion {
    pub remesa_id: i64,
    /// El recibo tal como se remesó.
    pub recibo: ReciboRemesado,
    /// Fecha del cargo de la devolución.
    pub fecha: NaiveDate,
    /// Código de motivo SEPA (AT-R3), p. ej. «AM04».
    pub motivo: String,
    pub clase: ClaseDevolucion,
    /// Identificador del fichero del banco del que sale; vacío si se registró a mano.
    pub fichero: String,
    /// Apunte del cargo en la cuenta de la remesa, si se hizo.
    pub apunte_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Devolucion {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosDevolucion,
}

/// Puerto de persistencia de las devoluciones.
pub trait RepositorioDevoluciones: Send + Sync {
    /// Todas, de la más reciente a la más antigua.
    fn listar_devoluciones(&self) -> Result<Vec<Devolucion>, ErrorRepositorio>;
    fn insertar_devolucion(&self, datos: &DatosDevolucion) -> Result<Devolucion, ErrorRepositorio>;
    /// Devuelve `false` si no existía.
    fn borrar_devolucion(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Devolución con el identificador de su remesa y la descripción del motivo, para listas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DevolucionDetallada {
    #[serde(flatten)]
    pub devolucion: Devolucion,
    pub remesa: String,
    pub descripcion: String,
}

/// Devolución registrada a mano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SolicitudDevolucion {
    pub remesa_id: i64,
    /// Número del recibo en la remesa («2600007-1», «RM00003»).
    pub numero: String,
    /// Código de motivo SEPA (AC04, AM04, MD06, MS02…).
    pub motivo: String,
    /// Fecha del cargo; por omisión, hoy.
    #[serde(default)]
    pub fecha: Option<NaiveDate>,
    /// Rechazo (antes del cargo al cliente) o devolución (después); por omisión, devolución.
    #[serde(default)]
    pub clase: Option<ClaseDevolucion>,
}

/// Lo que se ha hecho (o se haría) con cada adeudo de un fichero del banco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LineaDevolucion {
    pub referencia: String,
    pub importe: Option<Decimal>,
    pub motivo: String,
    pub descripcion: String,
    pub clase: ClaseDevolucion,
    /// Remesa en la que se ha encontrado el recibo.
    pub remesa: Option<String>,
    pub cliente: Option<String>,
    /// Se puede registrar (o se ha registrado).
    pub aplicable: bool,
    /// Por qué no se registra.
    pub aviso: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoFicheroDevoluciones {
    /// «pain.002.001.03», «camt.054.001.02»…
    pub formato: String,
    pub identificador: String,
    pub fecha: NaiveDate,
    pub lineas: Vec<LineaDevolucion>,
    /// Devoluciones registradas (vacío si solo se ha analizado).
    pub registradas: Vec<Devolucion>,
}

/// Recibo de una remesa localizado para una devolución.
struct Localizado {
    remesa: Remesa,
    recibo: ReciboRemesado,
}

/// Casos de uso de las devoluciones.
#[derive(Clone)]
pub struct ServicioDevoluciones {
    recibos: ServicioRecibos,
    sepa: Arc<dyn RepositorioSepa>,
}

fn no_permitido(mensaje: impl Into<String>) -> ErrorApp {
    ErrorApp::NoPermitido { mensaje: mensaje.into() }
}

impl ServicioDevoluciones {
    pub fn new(recibos: ServicioRecibos, sepa: Arc<dyn RepositorioSepa>) -> Self {
        Self { recibos, sepa }
    }

    /// Códigos de motivo SEPA conocidos con su descripción.
    pub fn motivos(&self) -> Vec<(String, String)> {
        nucleo::MOTIVOS.iter().map(|(c, d)| ((*c).to_string(), (*d).to_string())).collect()
    }

    pub fn devoluciones(&self) -> Result<Vec<DevolucionDetallada>, ErrorApp> {
        let remesas = self.sepa.listar_remesas()?;
        Ok(self
            .sepa
            .listar_devoluciones()?
            .into_iter()
            .map(|d| DevolucionDetallada {
                remesa: remesas.iter().find(|r| r.id == d.datos.remesa_id).map(|r| r.datos.identificador.clone()).unwrap_or_default(),
                descripcion: nucleo::descripcion_motivo(&d.datos.motivo),
                devolucion: d,
            })
            .collect())
    }

    fn ya_devuelto(devoluciones: &[Devolucion], remesa_id: i64, numero: &str) -> bool {
        devoluciones.iter().any(|d| d.datos.remesa_id == remesa_id && d.datos.recibo.numero == numero)
    }

    /// Registra a mano la devolución de un recibo de una remesa.
    pub fn registrar(&self, solicitud: SolicitudDevolucion) -> Result<Devolucion, ErrorApp> {
        let motivo = nucleo::validar_motivo(&solicitud.motivo).ok_or_else(|| ErrorApp::Validacion {
            errores: vec![factora_core::validacion::ErrorCampo {
                campo: "motivo",
                mensaje: "indica el código de motivo SEPA (4 letras o cifras, p. ej. AM04)".into(),
            }],
        })?;
        let remesa = self.recibos.remesa(solicitud.remesa_id)?;
        let numero = solicitud.numero.trim();
        let recibo = remesa
            .datos
            .recibos
            .iter()
            .find(|r| r.numero == numero)
            .cloned()
            .ok_or_else(|| no_permitido(format!("la remesa {} no tiene el recibo {numero}", remesa.datos.identificador)))?;
        let localizado = Localizado { remesa, recibo };
        self.comprobar(&localizado, &self.sepa.listar_devoluciones()?)?;
        let fecha = solicitud.fecha.unwrap_or_else(|| self.recibos.hoy());
        self.aplicar(&localizado, fecha, &motivo, solicitud.clase.unwrap_or(ClaseDevolucion::Devolucion), "")
    }

    /// Se puede registrar la devolución: la remesa está vigente y el recibo sigue cobrado.
    fn comprobar(&self, l: &Localizado, devoluciones: &[Devolucion]) -> Result<(), ErrorApp> {
        let (remesa, numero) = (&l.remesa.datos.identificador, &l.recibo.numero);
        if l.remesa.deshecha {
            return Err(no_permitido(format!("la remesa {remesa} está deshecha")));
        }
        if Self::ya_devuelto(devoluciones, l.remesa.id, numero) {
            return Err(no_permitido(format!("la devolución del recibo {numero} de la remesa {remesa} ya está registrada")));
        }
        match self.recibos.cobrado(l.recibo.plazo)? {
            Some(true) => Ok(()),
            Some(false) => Err(no_permitido(format!("el recibo {numero} ya está pendiente de cobro"))),
            None => Err(no_permitido(format!(
                "el recibo {numero} ya no existe (documento borrado o plazos borrados al cobrarse): reabre el cobro a mano"
            ))),
        }
    }

    /// Reabre el recibo, apunta el cargo (si la remesa tiene apunte) y guarda la devolución;
    /// si algo falla, deshace lo hecho.
    fn aplicar(&self, l: &Localizado, fecha: NaiveDate, motivo: &str, clase: ClaseDevolucion, fichero: &str) -> Result<Devolucion, ErrorApp> {
        let r = &l.recibo;
        self.recibos.marcar(r.plazo, false)?;
        let apunte_id = match l.remesa.datos.cuenta_id {
            Some(cuenta) => {
                let datos = DatosApunte {
                    fecha,
                    concepto: format!("Devolución recibo {}", r.numero).chars().take(LONGITUD_CONCEPTO_APUNTE).collect(),
                    importe: -r.importe,
                    documento_id: r.plazo.plazo().map(|p| p.documento_id),
                    notas: format!("{} · {motivo} {}", r.cliente, nucleo::descripcion_motivo(motivo)),
                };
                match self.recibos.bancos().and_then(|b| b.crear_apunte(cuenta, datos)) {
                    Ok(a) => Some(a.id),
                    Err(e) => {
                        let _ = self.recibos.marcar(r.plazo, true);
                        return Err(e);
                    }
                }
            }
            None => None,
        };
        let datos = DatosDevolucion {
            remesa_id: l.remesa.id,
            recibo: r.clone(),
            fecha,
            motivo: motivo.into(),
            clase,
            fichero: fichero.into(),
            apunte_id,
        };
        self.sepa.insertar_devolucion(&datos).map_err(|e| {
            let _ = self.recibos.marcar(r.plazo, true);
            if let (Some(id), Ok(b)) = (apunte_id, self.recibos.bancos()) {
                let _ = b.borrar_apunte(id);
            }
            ErrorApp::from(e)
        })
    }

    /// Anula una devolución mientras el recibo siga pendiente: vuelve a quedar cobrado y se borra
    /// el apunte del cargo.
    pub fn anular(&self, id: i64) -> Result<(), ErrorApp> {
        let d = self.sepa.listar_devoluciones()?.into_iter().find(|d| d.id == id).ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })?;
        let numero = &d.datos.recibo.numero;
        match self.recibos.cobrado(d.datos.recibo.plazo)? {
            Some(false) => {}
            Some(true) => return Err(no_permitido(format!("el recibo {numero} ya está cobrado otra vez (¿en otra remesa?)"))),
            None => return Err(no_permitido(format!("el recibo {numero} ya no existe"))),
        }
        self.recibos.marcar(d.datos.recibo.plazo, true)?;
        if let Some(apunte) = d.datos.apunte_id {
            match self.recibos.bancos().and_then(|b| b.borrar_apunte(apunte)) {
                Ok(()) | Err(ErrorApp::NoEncontrado { .. }) => {}
                Err(e) => {
                    let _ = self.recibos.marcar(d.datos.recibo.plazo, false);
                    return Err(e);
                }
            }
        }
        self.sepa.borrar_devolucion(id)?;
        Ok(())
    }

    /// Lee un fichero de rechazos o devoluciones del banco (pain.002 o camt.054). Con
    /// `registrar = false` solo dice qué haría; con `true`, registra las devoluciones aplicables.
    /// Volver a leer el mismo fichero no duplica nada.
    pub fn importar(&self, xml: &str, registrar: bool) -> Result<ResultadoFicheroDevoluciones, ErrorApp> {
        let fichero = nucleo::leer(xml).map_err(|e| no_permitido(e.to_string()))?;
        let fecha = fichero.fecha.unwrap_or_else(|| self.recibos.hoy());
        let remesas = self.sepa.listar_remesas()?;
        let mut devoluciones = self.sepa.listar_devoluciones()?;

        // Los rechazos de un bloque (o de la remesa entera) se expanden con el XML de la remesa.
        let mut avisos = fichero.avisos.clone();
        for b in &fichero.bloques {
            let Some(remesa) = remesas.iter().find(|r| sepa::identificador(&r.datos.identificador) == b.remesa) else {
                avisos.push(nucleo::AvisoDevolucion {
                    referencia: String::new(),
                    importe: None,
                    motivo: b.motivo.clone(),
                    clase: ClaseDevolucion::Rechazo,
                    remesa: Some(b.remesa.clone()),
                });
                continue;
            };
            let bloques = nucleo::referencias_pain008(&remesa.datos.xml).map_err(|e| no_permitido(e.to_string()))?;
            for (bloque, referencias) in bloques {
                if b.bloque.as_ref().is_none_or(|id| *id == bloque) {
                    avisos.extend(referencias.into_iter().map(|referencia| nucleo::AvisoDevolucion {
                        referencia,
                        importe: None,
                        motivo: b.motivo.clone(),
                        clase: ClaseDevolucion::Rechazo,
                        remesa: Some(b.remesa.clone()),
                    }));
                }
            }
        }

        let mut lineas = Vec::new();
        let mut registradas = Vec::new();
        for aviso in avisos {
            let mut linea = LineaDevolucion {
                referencia: aviso.referencia.clone(),
                importe: aviso.importe,
                descripcion: nucleo::descripcion_motivo(&aviso.motivo),
                motivo: aviso.motivo.clone(),
                clase: aviso.clase,
                remesa: None,
                cliente: None,
                aplicable: false,
                aviso: None,
            };
            match self.localizar(&aviso, &remesas, &devoluciones, &fichero.identificador) {
                Err(motivo) => linea.aviso = Some(motivo),
                Ok(l) => {
                    linea.remesa = Some(l.remesa.datos.identificador.clone());
                    linea.cliente = Some(l.recibo.cliente.clone());
                    match self.comprobar(&l, &devoluciones) {
                        Err(e) => linea.aviso = Some(e.to_string()),
                        Ok(()) if !registrar => linea.aplicable = true,
                        Ok(()) => match self.aplicar(&l, fecha, &aviso.motivo, aviso.clase, &fichero.identificador) {
                            Ok(d) => {
                                linea.aplicable = true;
                                devoluciones.push(d.clone());
                                registradas.push(d);
                            }
                            Err(e) => linea.aviso = Some(e.to_string()),
                        },
                    }
                }
            }
            lineas.push(linea);
        }
        Ok(ResultadoFicheroDevoluciones { formato: fichero.formato, identificador: fichero.identificador, fecha, lineas, registradas })
    }

    /// Busca el recibo de un aviso: en la remesa que indique el fichero o, si no indica ninguna,
    /// en la remesa vigente más reciente que lo incluya y no lo tenga ya devuelto.
    fn localizar(&self, aviso: &nucleo::AvisoDevolucion, remesas: &[Remesa], devoluciones: &[Devolucion], fichero: &str) -> Result<Localizado, String> {
        if aviso.referencia.is_empty() {
            return Err(match &aviso.remesa {
                Some(r) => format!("rechazo de la remesa {r}, que no está en este programa"),
                None => "el adeudo no trae su referencia (EndToEndId)".into(),
            });
        }
        let coincide = |r: &ReciboRemesado| sepa::identificador(&r.numero) == aviso.referencia || r.numero == aviso.referencia;
        if devoluciones.iter().any(|d| !fichero.is_empty() && d.datos.fichero == fichero && coincide(&d.datos.recibo)) {
            return Err("ya registrada con este mismo fichero".into());
        }
        let candidatas: Vec<(&Remesa, &ReciboRemesado)> = remesas
            .iter()
            .filter(|r| aviso.remesa.as_ref().is_none_or(|id| sepa::identificador(&r.datos.identificador) == *id))
            .filter_map(|r| r.datos.recibos.iter().find(|x| coincide(x)).map(|x| (r, x)))
            .collect();
        if candidatas.is_empty() {
            return Err(format!("no hay ninguna remesa con el recibo {}", aviso.referencia));
        }
        let (remesa, recibo) = *candidatas
            .iter()
            .find(|(r, x)| !r.deshecha && !Self::ya_devuelto(devoluciones, r.id, &x.numero))
            .unwrap_or(&candidatas[0]);
        if let Some(importe) = aviso.importe
            && importe != recibo.importe
        {
            return Err(format!("el importe del fichero ({importe}) no coincide con el del recibo ({})", recibo.importe));
        }
        Ok(Localizado { remesa: remesa.clone(), recibo: recibo.clone() })
    }
}

#[cfg(test)]
mod tests {
    use factora_core::banco::DatosCuenta;
    use factora_core::recibos::{FiltroRecibos, RefRecibo};
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::fecha;
    use crate::recibos::SolicitudRemesa;
    use crate::recibos::tests::{con_identificador, manual, plazo, preparar};
    use crate::Aplicacion;

    const DEVOLUCIONES: &str = include_str!("../../factora-core/datos_prueba/devoluciones.pain.002.xml");
    const RECHAZOS: &str = include_str!("../../factora-core/datos_prueba/rechazos.pain.002.xml");
    const RECHAZO_TOTAL: &str = include_str!("../../factora-core/datos_prueba/rechazo_total.pain.002.xml");
    const CAMT: &str = include_str!("../../factora-core/datos_prueba/devoluciones.camt.054.xml");

    /// Remesa con los dos plazos de la factura de Ana y un recibo manual de 25 € (RM00001), con
    /// el abono apuntado en una cuenta si `con_banco`.
    fn remesada(con_banco: bool) -> (Aplicacion, i64, i64, Option<i64>) {
        let (app, f1, _) = preparar();
        con_identificador(&app);
        let ana = app.clientes.listar("Ana").unwrap()[0].id;
        let m = app.recibos.crear_recibo_manual(manual(ana, dec!(25))).unwrap();
        let cuenta = con_banco.then(|| app.bancos.crear_cuenta(DatosCuenta { nombre: "Banco".into(), ..Default::default() }).unwrap().id);
        let solicitud = SolicitudRemesa {
            plazos: vec![plazo(f1, 1), plazo(f1, 2), RefRecibo::Manual { recibo_manual: m.id }],
            cuenta_id: cuenta,
            ..Default::default()
        };
        let r = app.recibos.generar_remesa(&solicitud).unwrap();
        (app, f1, r.remesa.id, cuenta)
    }

    fn pendientes(app: &Aplicacion) -> Vec<String> {
        app.recibos.pendientes(&FiltroRecibos::default()).unwrap().into_iter().map(|p| p.numero).collect()
    }

    #[test]
    fn devolucion_manual_reabre_el_recibo_y_apunta_el_cargo() {
        let (app, f1, remesa, cuenta) = remesada(true);
        let cuenta = cuenta.unwrap();
        let solicitud = |numero: &str, motivo: &str| SolicitudDevolucion { remesa_id: remesa, numero: numero.into(), motivo: motivo.into(), fecha: Some(fecha(24, 11)), clase: None };
        assert!(matches!(app.devoluciones.registrar(solicitud("2600001-1", "AM-4")), Err(ErrorApp::Validacion { .. })));
        assert!(matches!(app.devoluciones.registrar(solicitud("9999", "AM04")), Err(ErrorApp::NoPermitido { .. })));

        let d = app.devoluciones.registrar(solicitud("2600001-1", "am04")).unwrap();
        assert_eq!((d.datos.motivo.as_str(), d.datos.clase), ("AM04", ClaseDevolucion::Devolucion));
        assert_eq!(app.documentos.obtener(f1).unwrap().pendiente, dec!(60.50), "el plazo vuelve a estar pendiente");
        assert!(pendientes(&app).contains(&"2600001-1".to_string()));
        let apuntes = app.bancos.apuntes(cuenta, None, None).unwrap();
        assert_eq!(apuntes.len(), 2);
        let cargo = apuntes.iter().find(|a| a.datos.importe < Decimal::ZERO).unwrap();
        assert_eq!((cargo.datos.importe, cargo.datos.fecha, cargo.datos.documento_id), (dec!(-60.50), fecha(24, 11), Some(f1)));
        assert_eq!(cargo.datos.concepto, "Devolución recibo 2600001-1");
        assert_eq!(app.bancos.saldo(cuenta, Some(fecha(30, 11))).unwrap().saldo, dec!(85.50));
        assert!(matches!(app.devoluciones.registrar(solicitud("2600001-1", "AM04")), Err(ErrorApp::NoPermitido { .. })), "ya registrada");

        let resumen = app.recibos.remesas().unwrap();
        assert_eq!((resumen[0].devueltos, resumen[0].importe_devuelto), (1, dec!(60.50)));
        assert!(matches!(app.recibos.deshacer_remesa(remesa), Err(ErrorApp::NoPermitido { .. })), "con devoluciones no se deshace");
        let lista = app.devoluciones.devoluciones().unwrap();
        assert_eq!((lista[0].remesa.as_str(), lista[0].descripcion.as_str()), ("FACTORA-00001-20261020-1", "Saldo insuficiente"));

        app.devoluciones.anular(d.id).unwrap();
        assert_eq!(app.documentos.obtener(f1).unwrap().pendiente, dec!(0));
        assert_eq!(app.bancos.apuntes(cuenta, None, None).unwrap().len(), 1, "se borra el cargo");
        assert!(app.devoluciones.devoluciones().unwrap().is_empty());
        assert!(matches!(app.devoluciones.anular(d.id), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn sin_apunte_de_remesa_no_hay_cargo() {
        let (app, _, remesa, _) = remesada(false);
        let s = SolicitudDevolucion { remesa_id: remesa, numero: "RM00001".into(), motivo: "MD06".into(), fecha: None, clase: None };
        let d = app.devoluciones.registrar(s).unwrap();
        assert_eq!((d.datos.apunte_id, d.datos.fecha), (None, fecha(20, 10)));
        assert!(!app.recibos.recibo_manual(1).unwrap().cobrado, "el recibo manual vuelve a estar pendiente");
        assert!(pendientes(&app).contains(&"RM00001".to_string()));
    }

    #[test]
    fn fichero_pain002_de_devoluciones() {
        let (app, f1, _, cuenta) = remesada(true);
        let analisis = app.devoluciones.importar(DEVOLUCIONES, false).unwrap();
        assert_eq!((analisis.formato.as_str(), analisis.fecha), ("pain.002.001.03", fecha(24, 11)));
        assert!(analisis.lineas.iter().all(|l| l.aplicable) && analisis.registradas.is_empty());
        assert_eq!(analisis.lineas[0].cliente.as_deref(), Some("Ana"));
        assert_eq!(app.documentos.obtener(f1).unwrap().pendiente, dec!(0), "analizar no cambia nada");

        let r = app.devoluciones.importar(DEVOLUCIONES, true).unwrap();
        assert_eq!(r.registradas.len(), 2);
        assert_eq!(r.registradas[1].datos.motivo, "MD06");
        assert_eq!(r.registradas[0].datos.fichero, "DA2026112500001");
        assert_eq!(app.documentos.obtener(f1).unwrap().pendiente, dec!(60.50));
        assert!(!app.recibos.recibo_manual(1).unwrap().cobrado);
        assert_eq!(app.bancos.saldo(cuenta.unwrap(), Some(fecha(30, 11))).unwrap().saldo, dec!(60.50));

        let otra_vez = app.devoluciones.importar(DEVOLUCIONES, true).unwrap();
        assert!(otra_vez.registradas.is_empty());
        assert!(otra_vez.lineas.iter().all(|l| l.aviso.as_deref() == Some("ya registrada con este mismo fichero")));
    }

    #[test]
    fn fichero_camt054_y_avisos() {
        let (app, f1, _, _) = remesada(false);
        let r = app.devoluciones.importar(CAMT, true).unwrap();
        assert_eq!(r.lineas.len(), 2);
        assert_eq!((r.lineas[0].referencia.as_str(), r.lineas[0].aplicable), ("2600001-2", true));
        // RM00002 no existe en ninguna remesa.
        assert_eq!(r.lineas[1].aviso.as_deref(), Some("no hay ninguna remesa con el recibo RM00002"));
        assert_eq!(app.documentos.obtener(f1).unwrap().pendiente, dec!(60.50));
        assert_eq!(r.registradas[0].datos.fecha, fecha(26, 11));
        assert!(matches!(app.devoluciones.importar("<x/>", true), Err(ErrorApp::NoPermitido { .. })));
    }

    #[test]
    fn rechazos_por_operacion_por_bloque_y_de_toda_la_remesa() {
        // Remesa FACTORA-00001-20261020-1 en tres bloques por fecha de cobro: RM00001 (5/11),
        // 2600001-1 (20/11) y 2600001-2 (20/12).
        let (app, f1, remesa, _) = remesada(false);
        let r = app.devoluciones.importar(RECHAZOS, true).unwrap();
        // 2600002-1 no está en la remesa; el bloque 2 se rechaza entero.
        assert_eq!(r.lineas[0].aviso.as_deref(), Some("no hay ninguna remesa con el recibo 2600002-1"));
        assert_eq!(r.registradas.iter().map(|d| d.datos.recibo.numero.as_str()).collect::<Vec<_>>(), ["2600001-1"]);
        assert_eq!(r.registradas[0].datos.clase, ClaseDevolucion::Rechazo);
        assert_eq!(app.documentos.obtener(f1).unwrap().pendiente, dec!(60.50));

        let total = app.devoluciones.importar(RECHAZO_TOTAL, true).unwrap();
        let numeros: Vec<_> = total.registradas.iter().map(|d| d.datos.recibo.numero.as_str()).collect();
        assert_eq!(numeros, ["RM00001", "2600001-2"], "el 2600001-1 ya estaba rechazado");
        assert_eq!(app.recibos.remesas().unwrap()[0].devueltos, 3);
        assert_eq!(app.devoluciones.devoluciones().unwrap().iter().filter(|d| d.devolucion.datos.remesa_id == remesa).count(), 3);
    }

    #[test]
    fn importe_distinto_no_se_aplica() {
        let (app, _, _, _) = remesada(false);
        let xml = DEVOLUCIONES.replace("60.50", "60.00");
        let r = app.devoluciones.importar(&xml, true).unwrap();
        assert!(r.lineas[0].aviso.as_deref().unwrap().contains("no coincide"));
        assert_eq!(r.registradas.len(), 1);
    }
}
