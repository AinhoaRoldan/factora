//! Plazo legal para facturar los albaranes (entregas que aún no tienen factura).
//!
//! Cuando el destinatario es empresario o profesional, la factura debe expedirse antes del día 16
//! del mes siguiente a aquel en que se produjo el devengo, es decir, la entrega (art. 11.1 del
//! Reglamento de facturación, RD 1619/2012). Factora no sabe si cada cliente es empresario, así
//! que avisa de todos los albaranes emitidos sin facturar cuyo límite está cerca o ya ha pasado.

use chrono::{Datelike, Days, Months, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::documento::{Documento, Estado, TipoDocumento};

/// Último día para expedir la factura de una entrega del día `devengo`: el 15 del mes siguiente.
pub fn limite_facturacion(devengo: NaiveDate) -> NaiveDate {
    let primero = devengo.with_day(1).unwrap_or(devengo);
    primero + Months::new(1) + Days::new(14)
}

/// Albarán sin facturar con el límite legal de su factura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct AlbaranPorFacturar {
    pub id: i64,
    /// Número visible («2600012», «B/2600003»).
    pub numero: String,
    pub fecha: NaiveDate,
    pub tercero_id: Option<i64>,
    pub tercero: String,
    pub total: Decimal,
    /// Último día para expedir la factura.
    pub limite: NaiveDate,
    /// Días que faltan hasta el límite (0 = hoy es el último día; negativo = ya pasó).
    pub dias: i64,
}

/// Albaranes emitidos sin facturar cuyo límite de facturación llega en `antelacion` días o menos
/// (incluidos los que ya lo han pasado), del más urgente al menos. El devengo es la fecha de la
/// operación si el albarán la indica; si no, su fecha.
pub fn por_facturar(documentos: &[Documento], hoy: NaiveDate, antelacion: u32) -> Vec<AlbaranPorFacturar> {
    let mut lista: Vec<AlbaranPorFacturar> = documentos
        .iter()
        .filter(|d| d.datos.tipo == TipoDocumento::Albaran && d.estado == Estado::Emitido && d.destino.is_none())
        .map(|d| {
            let limite = limite_facturacion(d.datos.fecha_operacion.unwrap_or(d.datos.fecha));
            AlbaranPorFacturar {
                id: d.id,
                numero: d.numero_visible(),
                fecha: d.datos.fecha,
                tercero_id: d.datos.tercero.id,
                tercero: d.datos.tercero.nombre.clone(),
                total: d.totales.total,
                limite,
                dias: (limite - hoy).num_days(),
            }
        })
        .filter(|a| a.dias <= i64::from(antelacion))
        .collect();
    lista.sort_by(|a, b| (a.limite, a.fecha, &a.numero).cmp(&(b.limite, b.fecha, &b.numero)));
    lista
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::{Condiciones, RecargoVigente, calcular};
    use crate::documento::{DatosDocumento, Linea};

    fn fecha(d: u32, m: u32, a: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    fn albaran(id: i64, f: NaiveDate) -> Documento {
        let mut datos = DatosDocumento::nuevo(TipoDocumento::Albaran, f);
        datos.tercero.nombre = format!("Cliente {id}");
        datos.lineas = vec![Linea { descripcion: "Entrega".into(), precio: dec!(100), iva: dec!(21), ..Default::default() }];
        let totales = calcular(&datos.lineas_calculo(), &Condiciones::default(), &RecargoVigente);
        Documento {
            id,
            ejercicio: f.year(),
            numero: Some(u32::try_from(id).unwrap()),
            estado: Estado::Emitido,
            pendiente: totales.total,
            totales,
            datos,
            origenes: Vec::new(),
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    #[test]
    fn el_limite_es_el_15_del_mes_siguiente() {
        assert_eq!(limite_facturacion(fecha(3, 10, 2026)), fecha(15, 11, 2026));
        assert_eq!(limite_facturacion(fecha(31, 1, 2026)), fecha(15, 2, 2026));
        assert_eq!(limite_facturacion(fecha(20, 12, 2026)), fecha(15, 1, 2027), "cambio de año");
    }

    #[test]
    fn avisa_de_los_proximos_y_de_los_pasados() {
        let hoy = fecha(10, 11, 2026);
        let mut facturado = albaran(4, fecha(2, 10, 2026));
        facturado.destino = Some(99);
        let mut con_operacion = albaran(5, fecha(2, 11, 2026));
        con_operacion.datos.fecha_operacion = Some(fecha(30, 10, 2026));
        let docs = vec![
            albaran(1, fecha(5, 11, 2026)),  // límite 15/12: lejos
            albaran(2, fecha(28, 10, 2026)), // límite 15/11: dentro de 5 días
            albaran(3, fecha(20, 9, 2026)),  // límite 15/10: ya pasó
            facturado,
            con_operacion, // devengo en octubre: límite 15/11
        ];
        let lista = por_facturar(&docs, hoy, 5);
        assert_eq!(lista.iter().map(|a| (a.id, a.dias)).collect::<Vec<_>>(), [(3, -26), (2, 5), (5, 5)]);
        assert_eq!(lista[1].limite, fecha(15, 11, 2026));
        assert_eq!(por_facturar(&docs, hoy, 4).len(), 1, "con menos antelación solo el vencido");
    }
}
