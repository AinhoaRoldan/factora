//! Recibos: plazos de cobro pendientes de facturas y de albaranes sin facturar (Listados →
//! Impresión de recibos). Los tiques se cobran en el mostrador y no generan recibos.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::documento::{Documento, TipoDocumento};

/// Un plazo concreto de un documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RefPlazo {
    pub documento_id: i64,
    /// Número del plazo (1, 2…).
    pub numero: u32,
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

/// Plazo pendiente de cobro listo para imprimirse como recibo o domiciliarse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Recibo {
    pub plazo: RefPlazo,
    pub tipo: TipoDocumento,
    /// Número visible del documento («2600007»).
    pub documento: String,
    pub fecha_documento: NaiveDate,
    /// Número de plazos del documento.
    pub plazos: u32,
    pub cliente_id: Option<i64>,
    pub cliente: String,
    pub nif: String,
    pub vencimiento: NaiveDate,
    pub importe: Decimal,
}

impl Recibo {
    /// Número del recibo: documento y plazo («2600007-1»). Es también la referencia del adeudo SEPA.
    pub fn numero(&self) -> String {
        format!("{}-{}", self.documento, self.plazo.numero)
    }

    /// Concepto: «Factura 2600007, plazo 1 de 3».
    pub fn concepto(&self) -> String {
        let nombre = match self.tipo {
            TipoDocumento::Albaran => "Albarán",
            _ => "Factura",
        };
        if self.plazos > 1 {
            format!("{nombre} {}, plazo {} de {}", self.documento, self.plazo.numero, self.plazos)
        } else {
            format!("{nombre} {}", self.documento)
        }
    }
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
            plazo: RefPlazo { documento_id: d.id, numero: p.numero },
            tipo: d.datos.tipo,
            documento: d.numero_visible(),
            fecha_documento: d.datos.fecha,
            plazos: total,
            cliente_id: d.datos.tercero.id,
            cliente: d.datos.tercero.nombre.clone(),
            nif: d.datos.tercero.nif.clone(),
            vencimiento: p.vencimiento,
            importe: p.importe,
        })
    })
}

/// Recibos pendientes que cumplen el filtro, por vencimiento.
pub fn pendientes(documentos: &[Documento], filtro: &FiltroRecibos) -> Vec<Recibo> {
    let mut lista: Vec<Recibo> = recibos(documentos)
        .filter(|r| filtro.cliente_id.is_none_or(|c| r.cliente_id == Some(c)))
        .filter(|r| filtro.desde.is_none_or(|f| r.vencimiento >= f) && filtro.hasta.is_none_or(|f| r.vencimiento <= f))
        .collect();
    lista.sort_by(|a, b| (a.vencimiento, &a.documento, a.plazo.numero).cmp(&(b.vencimiento, &b.documento, b.plazo.numero)));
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
        let todos = pendientes(&docs, &FiltroRecibos::default());
        let claves: Vec<_> = todos.iter().map(|r| (r.plazo.documento_id, r.plazo.numero)).collect();
        assert_eq!(claves, [(2, 1), (1, 2)]);
        assert_eq!(todos[1].numero(), "2600001-2");
        assert_eq!(todos[1].concepto(), "Factura 2600001, plazo 2 de 2");
        assert_eq!(todos[0].concepto(), "Albarán 2600002");

        let del_1 = pendientes(&docs, &FiltroRecibos { cliente_id: Some(1), ..Default::default() });
        assert_eq!(del_1.len(), 1);
        let diciembre = pendientes(&docs, &FiltroRecibos { desde: Some(fecha(1, 12)), hasta: Some(fecha(31, 12)), ..Default::default() });
        assert_eq!(diciembre.iter().map(|r| r.vencimiento).collect::<Vec<_>>(), [fecha(20, 12)]);
    }
}
