//! Recibos: plazos de cobro pendientes de facturas y de albaranes sin facturar (Listados →
//! Impresión de recibos) y recibos manuales, que no salen de ningún documento (la pestaña
//! «Nuevos» de FactuCont). Los tiques se cobran en el mostrador y no generan recibos.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::documento::{Documento, TipoDocumento};
use crate::validacion::{ErroresValidacion, Validador, recortar};
use crate::{iban, sepa};

/// Un plazo concreto de un documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RefPlazo {
    pub documento_id: i64,
    /// Número del plazo (1, 2…).
    pub numero: u32,
}

/// Recibo concreto: un plazo de un documento o un recibo manual. En JSON, un plazo es
/// `{"documento_id": 1, "numero": 2}` y un recibo manual `{"recibo_manual": 3}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum RefRecibo {
    Plazo(RefPlazo),
    Manual {
        /// Identificador del recibo manual.
        recibo_manual: i64,
    },
}

impl From<RefPlazo> for RefRecibo {
    fn from(plazo: RefPlazo) -> Self {
        Self::Plazo(plazo)
    }
}

impl RefRecibo {
    pub fn plazo(self) -> Option<RefPlazo> {
        match self {
            Self::Plazo(p) => Some(p),
            Self::Manual { .. } => None,
        }
    }

    pub fn manual(self) -> Option<i64> {
        match self {
            Self::Manual { recibo_manual } => Some(recibo_manual),
            Self::Plazo(_) => None,
        }
    }
}

/// Búsqueda de recibos pendientes: de un cliente y/o con vencimiento en un periodo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FiltroRecibos {
    pub cliente_id: Option<i64>,
    /// Vencimiento desde (incluido).
    pub desde: Option<NaiveDate>,
    /// Vencimiento hasta (incluido).
    pub hasta: Option<NaiveDate>,
}

/// Plazo pendiente de cobro (o recibo manual) listo para imprimirse como recibo o domiciliarse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Recibo {
    pub plazo: RefRecibo,
    /// Tipo del documento; vacío en los recibos manuales.
    pub tipo: Option<TipoDocumento>,
    /// Número visible del documento («2600007») o, en un recibo manual, el del recibo («RM00003»).
    pub documento: String,
    /// Fecha del documento o de expedición del recibo manual.
    pub fecha_documento: NaiveDate,
    /// Número de plazos del documento (1 en los recibos manuales).
    pub plazos: u32,
    pub cliente_id: Option<i64>,
    pub cliente: String,
    pub nif: String,
    pub vencimiento: NaiveDate,
    pub importe: Decimal,
    /// Concepto escrito a mano (solo en los recibos manuales).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub concepto_manual: String,
}

impl Recibo {
    /// Número del recibo: documento y plazo («2600007-1»), o el del recibo manual («RM00003»). Es
    /// también la referencia del adeudo SEPA, la que vuelve en las devoluciones.
    pub fn numero(&self) -> String {
        match self.plazo {
            RefRecibo::Plazo(p) => format!("{}-{}", self.documento, p.numero),
            RefRecibo::Manual { .. } => self.documento.clone(),
        }
    }

    /// Concepto: «Factura 2600007, plazo 1 de 3» o el escrito en el recibo manual.
    pub fn concepto(&self) -> String {
        let RefRecibo::Plazo(plazo) = self.plazo else {
            return self.concepto_manual.clone();
        };
        let nombre = match self.tipo {
            Some(TipoDocumento::Albaran) => "Albarán",
            _ => "Factura",
        };
        if self.plazos > 1 {
            format!("{nombre} {}, plazo {} de {}", self.documento, plazo.numero, self.plazos)
        } else {
            format!("{nombre} {}", self.documento)
        }
    }
}

/// Longitud máxima del concepto de un recibo manual (la del concepto de un adeudo SEPA).
pub const LONGITUD_CONCEPTO_MANUAL: usize = sepa::LONGITUD_CONCEPTO;

/// Datos editables de un recibo manual: un cobro a un cliente que no sale de ningún documento.
/// La cuenta y el mandato son opcionales: vacíos, se usan los de la ficha del cliente.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosReciboManual {
    pub cliente_id: i64,
    /// Fecha de expedición; por omisión, hoy.
    pub fecha: Option<NaiveDate>,
    pub vencimiento: Option<NaiveDate>,
    pub importe: Decimal,
    pub concepto: String,
    /// Cuenta de domiciliación propia del recibo (IBAN); vacía = la del cliente.
    pub iban: String,
    pub bic: String,
    /// Mandato propio del recibo; vacío = el del cliente.
    pub mandato_referencia: String,
    pub mandato_fecha: Option<NaiveDate>,
}

impl DatosReciboManual {
    /// Normaliza (IBAN, BIC, textos) y comprueba los datos; `hoy` rellena la fecha de expedición.
    pub fn validar(mut self, hoy: NaiveDate) -> Result<Self, ErroresValidacion> {
        recortar(&mut [&mut self.concepto, &mut self.bic, &mut self.mandato_referencia]);
        let mut v = Validador::default();
        v.exigir(self.cliente_id > 0, "cliente_id", "elige el cliente");
        let fecha = *self.fecha.get_or_insert(hoy);
        match self.vencimiento {
            None => v.error("vencimiento", "indica el vencimiento"),
            Some(f) if f < fecha => v.error("vencimiento", "no puede ser anterior a la fecha del recibo"),
            Some(_) => {}
        }
        v.exigir(sepa::importe_admitido(self.importe), "importe", "debe estar entre 0,01 y 999.999.999,99 €");
        self.importe = crate::dinero::redondear(self.importe);
        v.obligatorio(&self.concepto, "concepto");
        v.exigir(
            self.concepto.chars().count() <= LONGITUD_CONCEPTO_MANUAL,
            "concepto",
            &format!("como máximo {LONGITUD_CONCEPTO_MANUAL} caracteres"),
        );
        if self.iban.trim().is_empty() {
            self.iban.clear();
        } else {
            match iban::validar(&self.iban) {
                Ok(normalizado) => self.iban = normalizado,
                Err(e) => v.error("iban", e.to_string()),
            }
        }
        if !self.bic.is_empty() {
            match sepa::validar_bic(&self.bic) {
                Ok(normalizado) => self.bic = normalizado,
                Err(e) => v.error("bic", e.to_string()),
            }
        }
        if self.mandato_referencia.is_empty() {
            v.exigir(self.mandato_fecha.is_none(), "mandato_referencia", "indica la referencia del mandato");
        } else {
            if let Err(e) = sepa::validar_mandato(&self.mandato_referencia) {
                v.error("mandato_referencia", e.to_string());
            }
            v.exigir(self.mandato_fecha.is_some(), "mandato_fecha", "indica la fecha de firma del mandato");
        }
        v.resultado(self)
    }
}

/// Recibo manual guardado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ReciboManual {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosReciboManual,
    /// Cobrado (está en una remesa vigente); entonces ya no se puede cambiar ni borrar.
    pub cobrado: bool,
}

impl ReciboManual {
    /// Número visible y referencia del adeudo: «RM» y el identificador con cinco cifras.
    pub fn numero(&self) -> String {
        numero_manual(self.id)
    }

    /// El recibo con el nombre y el NIF del cliente.
    pub fn recibo(&self, cliente: &str, nif: &str) -> Recibo {
        let fecha = self.datos.fecha.or(self.datos.vencimiento).unwrap_or_default();
        Recibo {
            plazo: RefRecibo::Manual { recibo_manual: self.id },
            tipo: None,
            documento: self.numero(),
            fecha_documento: fecha,
            plazos: 1,
            cliente_id: Some(self.datos.cliente_id),
            cliente: cliente.into(),
            nif: nif.into(),
            vencimiento: self.datos.vencimiento.unwrap_or(fecha),
            importe: self.datos.importe,
            concepto_manual: self.datos.concepto.clone(),
        }
    }
}

/// Número de un recibo manual («RM00003»).
pub fn numero_manual(id: i64) -> String {
    format!("RM{id:05}")
}

fn admite_documento(d: &Documento) -> bool {
    d.computable()
        && match d.datos.tipo {
            TipoDocumento::Factura => true,
            // Un albarán ya facturado se cobra a través de su factura.
            TipoDocumento::Albaran => d.destino.is_none(),
            _ => false,
        }
}

/// Recibos de todos los plazos sin cobrar, en el orden de los documentos.
pub fn recibos(documentos: &[Documento]) -> impl Iterator<Item = Recibo> + '_ {
    documentos.iter().filter(|d| admite_documento(d)).flat_map(|d| {
        let total = u32::try_from(d.datos.plazos.len()).unwrap_or(u32::MAX);
        d.datos.plazos.iter().filter(|p| !p.pagado).map(move |p| Recibo {
            plazo: RefPlazo { documento_id: d.id, numero: p.numero }.into(),
            tipo: Some(d.datos.tipo),
            documento: d.numero_visible(),
            fecha_documento: d.datos.fecha,
            plazos: total,
            cliente_id: d.datos.tercero.id,
            cliente: d.datos.tercero.nombre.clone(),
            nif: d.datos.tercero.nif.clone(),
            vencimiento: p.vencimiento,
            importe: p.importe,
            concepto_manual: String::new(),
        })
    })
}

/// Recibos pendientes que cumplen el filtro, por vencimiento: los de los documentos y los
/// `manuales` (ya convertidos en [`Recibo`]; los cobrados se descartan antes).
pub fn pendientes(documentos: &[Documento], manuales: Vec<Recibo>, filtro: &FiltroRecibos) -> Vec<Recibo> {
    let mut lista: Vec<Recibo> = recibos(documentos)
        .chain(manuales)
        .filter(|r| filtro.cliente_id.is_none_or(|c| r.cliente_id == Some(c)))
        .filter(|r| filtro.desde.is_none_or(|f| r.vencimiento >= f) && filtro.hasta.is_none_or(|f| r.vencimiento <= f))
        .collect();
    lista.sort_by(|a, b| (a.vencimiento, &a.documento, a.plazo).cmp(&(b.vencimiento, &b.documento, b.plazo)));
    lista
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::{Condiciones, RecargoVigente, calcular};
    use crate::documento::{DatosDocumento, Estado, Linea, Tercero};
    use crate::plazos::{FormaPago, generar};

    fn fecha(d: u32, m: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn doc(id: i64, tipo: TipoDocumento, cliente: i64, plazos: &[u32]) -> Documento {
        let mut datos = DatosDocumento::nuevo(tipo, fecha(20, 10));
        datos.tercero = Tercero { id: Some(cliente), nombre: format!("Cliente {cliente}"), ..Default::default() };
        datos.lineas = vec![Linea { descripcion: "x".into(), cantidad: dec!(1), precio: dec!(100), iva: dec!(21), ..Default::default() }];
        let totales = calcular(&datos.lineas_calculo(), &Condiciones::default(), &RecargoVigente);
        datos.plazos = generar(totales.total, datos.fecha, &FormaPago::a_meses("x", plazos));
        Documento {
            id,
            ejercicio: 2026,
            numero: Some(id as u32),
            estado: Estado::Emitido,
            pendiente: totales.total,
            totales,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    #[test]
    fn solo_plazos_pendientes_de_facturas_y_albaranes_sin_facturar() {
        let mut pagada = doc(1, TipoDocumento::Factura, 1, &[1, 2]);
        pagada.datos.plazos[0].pagado = true;
        let mut facturado = doc(3, TipoDocumento::Albaran, 1, &[1]);
        facturado.destino = Some(1);
        let docs = vec![pagada, doc(2, TipoDocumento::Albaran, 2, &[1]), facturado, doc(4, TipoDocumento::Tique, 1, &[0]), doc(5, TipoDocumento::Presupuesto, 1, &[1])];
        let todos = pendientes(&docs, vec![], &FiltroRecibos::default());
        let claves: Vec<_> = todos.iter().map(|r| r.plazo.plazo().map(|p| (p.documento_id, p.numero)).unwrap()).collect();
        assert_eq!(claves, [(2, 1), (1, 2)]);
        assert_eq!(todos[1].numero(), "2600001-2");
        assert_eq!(todos[1].concepto(), "Factura 2600001, plazo 2 de 2");
        assert_eq!(todos[0].concepto(), "Albarán 2600002");

        let del_1 = pendientes(&docs, vec![], &FiltroRecibos { cliente_id: Some(1), ..Default::default() });
        assert_eq!(del_1.len(), 1);
        let diciembre = pendientes(&docs, vec![], &FiltroRecibos { desde: Some(fecha(1, 12)), hasta: Some(fecha(31, 12)), ..Default::default() });
        assert_eq!(diciembre.iter().map(|r| r.vencimiento).collect::<Vec<_>>(), [fecha(20, 12)]);
    }

    fn manual(id: i64, cliente: i64, vence: NaiveDate) -> ReciboManual {
        let datos = DatosReciboManual {
            cliente_id: cliente,
            vencimiento: Some(vence),
            importe: dec!(25),
            concepto: "Cuota de mantenimiento".into(),
            ..Default::default()
        };
        ReciboManual { id, datos: datos.validar(fecha(20, 10)).unwrap(), cobrado: false }
    }

    #[test]
    fn recibos_manuales_entre_los_pendientes() {
        let m = manual(3, 1, fecha(1, 11));
        let r = m.recibo("Cliente 1", "75546719E");
        assert_eq!((r.numero(), r.concepto()), ("RM00003".to_string(), "Cuota de mantenimiento".to_string()));
        assert_eq!((r.fecha_documento, r.plazos, r.tipo), (fecha(20, 10), 1, None));
        let docs = vec![doc(1, TipoDocumento::Factura, 1, &[1])];
        let otro = manual(4, 2, fecha(2, 11)).recibo("Cliente 2", "");
        let todos = pendientes(&docs, vec![r.clone(), otro], &FiltroRecibos { cliente_id: Some(1), ..Default::default() });
        assert_eq!(todos.iter().map(Recibo::numero).collect::<Vec<_>>(), ["RM00003", "2600001-1"]);

        let json = serde_json::to_value(r.plazo).unwrap();
        assert_eq!(json, serde_json::json!({"recibo_manual": 3}));
        assert_eq!(serde_json::from_value::<RefRecibo>(json).unwrap(), RefRecibo::Manual { recibo_manual: 3 });
        let plazo: RefRecibo = serde_json::from_value(serde_json::json!({"documento_id": 1, "numero": 2})).unwrap();
        assert_eq!(plazo, RefRecibo::Plazo(RefPlazo { documento_id: 1, numero: 2 }), "compatible con los plazos de antes");
    }

    #[test]
    fn validacion_de_recibos_manuales() {
        let hoy = fecha(20, 10);
        let vacio = DatosReciboManual::default().validar(hoy).unwrap_err();
        let campos: Vec<_> = vacio.0.iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["cliente_id", "vencimiento", "importe", "concepto"]);

        let bueno = DatosReciboManual {
            cliente_id: 1,
            vencimiento: Some(fecha(1, 11)),
            importe: dec!(10.005),
            concepto: "  Cuota  ".into(),
            iban: "es91 2100 0418 4502 0005 1332".into(),
            bic: "caixesbb".into(),
            mandato_referencia: "M-9".into(),
            mandato_fecha: Some(fecha(1, 1)),
            ..Default::default()
        }
        .validar(hoy)
        .unwrap();
        assert_eq!((bueno.fecha, bueno.importe, bueno.concepto.as_str()), (Some(hoy), dec!(10.01), "Cuota"));
        assert_eq!((bueno.iban.as_str(), bueno.bic.as_str()), ("ES9121000418450200051332", "CAIXESBB"));

        let mal = DatosReciboManual {
            vencimiento: Some(fecha(1, 10)),
            iban: "ES00".into(),
            mandato_referencia: "Ñ".into(),
            concepto: "x".repeat(141),
            ..bueno.clone()
        };
        let campos: Vec<_> = mal.validar(hoy).unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["vencimiento", "concepto", "iban", "mandato_referencia"]);
        let sin_referencia = DatosReciboManual { mandato_referencia: String::new(), ..bueno };
        assert_eq!(sin_referencia.validar(hoy).unwrap_err().0[0].campo, "mandato_referencia");
    }
}
