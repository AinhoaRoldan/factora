//! Modelo 130: pago fraccionado del IRPF en estimación directa (actividades económicas).
//!
//! Cálculo acumulado desde el 1 de enero hasta el fin del trimestre (casillas 01 a 07 del
//! apartado I del modelo):
//! - 01 Ingresos computables: bases imponibles de facturas emitidas y, por defecto, tiques.
//! - 02 Gastos fiscalmente deducibles: bases de los gastos deducibles (sin los vinculados a un
//!   bien de inversión, que se deducen vía amortización) más las amortizaciones del periodo.
//!   Si la empresa está en recargo de equivalencia, el IVA y el recargo soportados no se deducen
//!   en el 303 y se suman al gasto.
//! - 03 Rendimiento neto = 01 − 02.
//! - 04 20 % de 03 si es positivo.
//! - 05 Pagos fraccionados de trimestres anteriores del año (resultados positivos).
//! - 06 Retenciones e ingresos a cuenta: retenciones de las facturas emitidas.
//! - 07 Resultado = 04 − 05 − 06; si es negativo no hay nada que ingresar.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::periodo::PeriodoFiscal;
use super::registro::Apunte;
use crate::dinero::{porcentaje, redondear};
use crate::documento::TipoDocumento;

/// Porcentaje del pago fraccionado de actividades económicas en estimación directa.
pub const PORCENTAJE_130: Decimal = Decimal::from_parts(20, 0, 0, false, 0);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesIrpf {
    /// Sumar las ventas en mostrador a los ingresos. Por defecto sí.
    pub incluir_tiques: bool,
    /// Pagos fraccionados anteriores tecleados a mano; sin valor se toman de las liquidaciones
    /// guardadas o se calculan.
    pub pagos_anteriores: Option<Decimal>,
}

impl Default for OpcionesIrpf {
    fn default() -> Self {
        Self { incluir_tiques: true, pagos_anteriores: None }
    }
}

pub struct EntradaIrpf<'a> {
    pub periodo: PeriodoFiscal,
    /// Apuntes del 1 de enero al fin del trimestre.
    pub emitidas: &'a [Apunte],
    pub recibidas: &'a [Apunte],
    pub gastos_de_bienes: &'a std::collections::HashSet<i64>,
    /// Amortización acumulada del 1 de enero al fin del trimestre.
    pub amortizaciones: Decimal,
    pub pagos_anteriores: Decimal,
    /// La empresa está en recargo de equivalencia (su IVA soportado es gasto).
    pub iva_es_gasto: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Modelo130 {
    pub periodo: PeriodoFiscal,
    pub opciones: OpcionesIrpf,
    /// Casilla 01.
    pub ingresos: Decimal,
    /// Parte de los ingresos que procede de tiques (informativo).
    pub ingresos_tiques: Decimal,
    /// Casilla 02.
    pub gastos: Decimal,
    /// Desglose de la casilla 02: gastos de facturas recibidas.
    pub gastos_facturas: Decimal,
    /// Desglose de la casilla 02: amortizaciones de bienes de inversión.
    pub amortizaciones: Decimal,
    /// Casilla 03.
    pub rendimiento: Decimal,
    pub porcentaje: Decimal,
    /// Casilla 04.
    pub cuota: Decimal,
    /// Casilla 05.
    pub pagos_anteriores: Decimal,
    /// Casilla 06.
    pub retenciones: Decimal,
    /// Casilla 07.
    pub resultado: Decimal,
    pub a_ingresar: Decimal,
    pub avisos: Vec<String>,
}

pub fn calcular_130(e: &EntradaIrpf<'_>, opciones: &OpcionesIrpf) -> Modelo130 {
    let emitidas: Vec<&Apunte> = e.emitidas.iter().filter(|a| opciones.incluir_tiques || a.tipo != TipoDocumento::Tique).collect();
    let ingresos: Decimal = emitidas.iter().map(|a| a.base_imponible).sum();
    let ingresos_tiques = emitidas.iter().filter(|a| a.tipo == TipoDocumento::Tique).map(|a| a.base_imponible).sum();
    let retenciones = emitidas.iter().map(|a| a.retencion).sum();
    let gastos_facturas: Decimal = e
        .recibidas
        .iter()
        .filter(|a| a.deducible && !e.gastos_de_bienes.contains(&a.documento_id))
        .map(|a| if e.iva_es_gasto { a.base_imponible + a.cuota_iva + a.cuota_recargo } else { a.base_imponible })
        .sum();
    let gastos = gastos_facturas + e.amortizaciones;
    let rendimiento = ingresos - gastos;
    let cuota = redondear(porcentaje(rendimiento.max(Decimal::ZERO), PORCENTAJE_130));
    let pagos_anteriores = opciones.pagos_anteriores.unwrap_or(e.pagos_anteriores);
    let resultado = cuota - pagos_anteriores - retenciones;
    Modelo130 {
        periodo: e.periodo,
        opciones: opciones.clone(),
        ingresos,
        ingresos_tiques,
        gastos,
        gastos_facturas,
        amortizaciones: e.amortizaciones,
        rendimiento,
        porcentaje: PORCENTAJE_130,
        cuota,
        pagos_anteriores,
        retenciones,
        resultado,
        a_ingresar: resultado.max(Decimal::ZERO),
        avisos: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::Condiciones;
    use crate::fiscal::periodo::Periodo;
    use crate::fiscal::registro::apuntes;
    use crate::fiscal::registro::pruebas::*;

    #[test]
    fn rendimiento_acumulado_cuota_y_deducciones() {
        let ret = Condiciones { retencion: dec!(15), ..Default::default() };
        let emitidas = apuntes(&[
            doc(1, TipoDocumento::Factura, fecha(1, 10), "A", &[(2000, 21)], ret),
            doc(2, TipoDocumento::Factura, fecha(4, 10), "B", &[(3000, 21)], Condiciones::default()),
            doc(3, TipoDocumento::Tique, fecha(5, 10), "", &[(500, 21)], Condiciones::default()),
        ]);
        let mut no_deducible = doc(5, TipoDocumento::Gasto, fecha(4, 2), "P", &[(300, 21)], Condiciones::default());
        no_deducible.datos.deducible = false;
        let recibidas = apuntes(&[
            doc(4, TipoDocumento::Gasto, fecha(2, 1), "P", &[(1000, 21)], Condiciones::default()),
            no_deducible,
            doc(6, TipoDocumento::Gasto, fecha(5, 1), "P", &[(800, 21)], Condiciones::default()),
        ]);
        let de_bienes = HashSet::from([6]);
        let entrada = EntradaIrpf {
            periodo: PeriodoFiscal::new(2026, Periodo::T2),
            emitidas: &emitidas,
            recibidas: &recibidas,
            gastos_de_bienes: &de_bienes,
            amortizaciones: dec!(40),
            pagos_anteriores: dec!(100),
            iva_es_gasto: false,
        };
        let m = calcular_130(&entrada, &OpcionesIrpf::default());
        // Ingresos 5500; gastos 1000 + 40; rendimiento 4460; 20 % = 892; − 100 − 300 = 492.
        assert_eq!((m.ingresos, m.ingresos_tiques), (dec!(5500.00), dec!(500.00)));
        assert_eq!((m.gastos_facturas, m.gastos), (dec!(1000.00), dec!(1040.00)));
        assert_eq!((m.rendimiento, m.cuota), (dec!(4460.00), dec!(892.00)));
        assert_eq!((m.retenciones, m.resultado, m.a_ingresar), (dec!(300.00), dec!(492.00), dec!(492.00)));

        let sin_tiques = calcular_130(&entrada, &OpcionesIrpf { incluir_tiques: false, pagos_anteriores: Some(dec!(900)) });
        assert_eq!((sin_tiques.ingresos, sin_tiques.cuota), (dec!(5000.00), dec!(792.00)));
        assert_eq!((sin_tiques.resultado, sin_tiques.a_ingresar), (dec!(-408.00), dec!(0)));

        let en_recargo = calcular_130(&EntradaIrpf { iva_es_gasto: true, ..entrada }, &OpcionesIrpf::default());
        assert_eq!(en_recargo.gastos_facturas, dec!(1210.00));
    }

    #[test]
    fn rendimiento_negativo_no_da_cuota() {
        let recibidas = apuntes(&[doc(1, TipoDocumento::Gasto, fecha(1, 10), "P", &[(1000, 21)], Condiciones::default())]);
        let entrada = EntradaIrpf {
            periodo: PeriodoFiscal::new(2026, Periodo::T1),
            emitidas: &[],
            recibidas: &recibidas,
            gastos_de_bienes: &HashSet::new(),
            amortizaciones: Decimal::ZERO,
            pagos_anteriores: Decimal::ZERO,
            iva_es_gasto: false,
        };
        let m = calcular_130(&entrada, &OpcionesIrpf::default());
        assert_eq!((m.rendimiento, m.cuota, m.resultado), (dec!(-1000.00), dec!(0.00), dec!(0.00)));
    }
}
