//! Modelo 303 (autoliquidación trimestral de IVA) y modelo 390 (resumen anual).
//!
//! Reglas (ver `docs/spec/07-fiscal.md`):
//! - Devengado: bases y cuotas de facturas emitidas y tiques (opcional, por defecto sí) por tipo
//!   de IVA; el recargo de equivalencia repercutido aparte, por tipo de recargo. Las bases al 0 %
//!   (exentas) no van a las líneas de devengo: se informan aparte.
//! - Deducible: cuotas de IVA de los gastos marcados como deducibles (el recargo soportado no se
//!   deduce). Los gastos vinculados a un bien de inversión van a la línea de bienes de inversión;
//!   los bienes sin gasto vinculado aportan su propia cuota en el periodo de su adquisición.
//! - Resultado = devengado − deducible − cuotas a compensar de periodos anteriores aplicadas
//!   (como mucho, hasta dejar el resultado a cero). Un resultado negativo se compensa en periodos
//!   siguientes salvo que en el último periodo del año se pida la devolución.

use std::collections::HashSet;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::periodo::PeriodoFiscal;
use super::registro::{Apunte, BaseCuota, acumular};
use crate::documento::TipoDocumento;

/// Opciones del cálculo del 303.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesIva {
    /// Incluir las ventas en mostrador (tiques). Por defecto sí.
    pub computar_tiques: bool,
    /// Incluir el IVA de los bienes de inversión. Por defecto sí.
    pub computar_bienes: bool,
    /// Cuotas a compensar de periodos anteriores tecleadas a mano; sin valor se toman de las
    /// liquidaciones guardadas (o se calculan dentro del mismo ejercicio).
    pub cuotas_a_compensar: Option<Decimal>,
    /// Si el resultado es negativo en el último periodo del año, pedir la devolución en vez de compensar.
    pub solicitar_devolucion: bool,
}

impl Default for OpcionesIva {
    fn default() -> Self {
        Self { computar_tiques: true, computar_bienes: true, cuotas_a_compensar: None, solicitar_devolucion: false }
    }
}

/// IVA soportado de un bien de inversión sin gasto vinculado.
#[derive(Debug, Clone, PartialEq)]
pub struct IvaBien {
    /// Tipo de IVA en %.
    pub tipo: Decimal,
    pub base: Decimal,
    pub cuota: Decimal,
}

/// Datos de entrada del cálculo: apuntes del periodo ya filtrados por fecha.
pub struct EntradaIva<'a> {
    pub periodo: PeriodoFiscal,
    pub emitidas: &'a [Apunte],
    pub recibidas: &'a [Apunte],
    /// Gastos vinculados a bienes de inversión.
    pub gastos_de_bienes: &'a HashSet<i64>,
    /// Bienes adquiridos en el periodo sin gasto vinculado.
    pub bienes: &'a [IvaBien],
    /// Cuotas pendientes de compensar procedentes de periodos anteriores.
    pub pendiente_anterior: Decimal,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Modelo303 {
    pub periodo: PeriodoFiscal,
    pub opciones: OpcionesIva,
    /// IVA devengado en régimen general, por tipo.
    pub devengado: Vec<BaseCuota>,
    /// Recargo de equivalencia repercutido, por tipo de recargo.
    pub recargo_equivalencia: Vec<BaseCuota>,
    /// Bases de operaciones al 0 % o exentas (informativo).
    pub base_exenta: Decimal,
    /// Ventas en mostrador incluidas en el devengado (informativo).
    pub base_tiques: Decimal,
    /// Total cuota devengada (IVA + recargo). Casilla 27.
    pub total_devengado: Decimal,
    /// IVA deducible en operaciones interiores corrientes. Casillas 28 (base) y 29 (cuota).
    pub deducible_corrientes: BaseCuota,
    /// IVA deducible en operaciones interiores de bienes de inversión. Casillas 30 y 31.
    pub deducible_bienes_inversion: BaseCuota,
    /// Desglose por tipo de IVA del deducible corriente (lo pide el 390).
    #[serde(default)]
    pub deducible_corrientes_tipos: Vec<BaseCuota>,
    /// Desglose por tipo de IVA del deducible de bienes de inversión.
    #[serde(default)]
    pub deducible_bienes_tipos: Vec<BaseCuota>,
    /// Total a deducir. Casilla 45.
    pub total_deducir: Decimal,
    /// Devengado − deducible. Casilla 46 (resultado del régimen general).
    pub diferencia: Decimal,
    /// Cuotas pendientes de compensar de periodos anteriores.
    pub compensar_pendiente: Decimal,
    /// Parte aplicada en este periodo.
    pub compensar_aplicado: Decimal,
    /// Resultado de la liquidación (positivo: a ingresar).
    pub resultado: Decimal,
    pub a_ingresar: Decimal,
    pub a_devolver: Decimal,
    /// Cuotas que quedan para compensar en periodos posteriores.
    pub a_compensar: Decimal,
    pub avisos: Vec<String>,
}

pub fn calcular_303(entrada: &EntradaIva<'_>, opciones: &OpcionesIva) -> Modelo303 {
    let mut devengado = Vec::new();
    let mut recargo = Vec::new();
    let mut base_exenta = Decimal::ZERO;
    let mut base_tiques = Decimal::ZERO;
    for a in entrada.emitidas {
        if a.tipo == TipoDocumento::Tique {
            if !opciones.computar_tiques {
                continue;
            }
            base_tiques += a.base_imponible;
        }
        for g in &a.grupos {
            if g.iva.is_zero() {
                base_exenta += g.base;
            } else {
                acumular(&mut devengado, g.iva, g.base, g.cuota_iva);
            }
            if !g.recargo.is_zero() {
                acumular(&mut recargo, g.recargo, g.base, g.cuota_recargo);
            }
        }
    }

    let mut corrientes = BaseCuota::cero();
    let mut bienes = BaseCuota::cero();
    let mut corrientes_tipos = Vec::new();
    let mut bienes_tipos = Vec::new();
    for a in entrada.recibidas.iter().filter(|a| a.deducible) {
        let de_bien = entrada.gastos_de_bienes.contains(&a.documento_id);
        if de_bien && !opciones.computar_bienes {
            continue;
        }
        let (destino, tipos) = if de_bien { (&mut bienes, &mut bienes_tipos) } else { (&mut corrientes, &mut corrientes_tipos) };
        for g in a.grupos.iter().filter(|g| !g.iva.is_zero()) {
            destino.sumar(g.base, g.cuota_iva);
            acumular(tipos, g.iva, g.base, g.cuota_iva);
        }
    }
    if opciones.computar_bienes {
        for b in entrada.bienes.iter().filter(|b| !b.cuota.is_zero()) {
            bienes.sumar(b.base, b.cuota);
            acumular(&mut bienes_tipos, b.tipo, b.base, b.cuota);
        }
    }

    let total_devengado: Decimal = devengado.iter().chain(&recargo).map(|l| l.cuota).sum();
    let total_deducir = corrientes.cuota + bienes.cuota;
    let diferencia = total_devengado - total_deducir;
    let pendiente = opciones.cuotas_a_compensar.unwrap_or(entrada.pendiente_anterior).max(Decimal::ZERO);

    let mut avisos = Vec::new();
    // En el último periodo se puede pedir la devolución de todo lo pendiente, aplicándolo entero.
    let devolver = opciones.solicitar_devolucion && entrada.periodo.es_ultimo() && diferencia - pendiente < Decimal::ZERO;
    if opciones.solicitar_devolucion && !entrada.periodo.es_ultimo() && diferencia < Decimal::ZERO {
        avisos.push("La devolución solo se puede pedir en el último periodo del año: el resultado negativo se compensa.".into());
    }
    let aplicado = if devolver { pendiente } else { pendiente.min(diferencia.max(Decimal::ZERO)) };
    let resultado = diferencia - aplicado;
    let a_devolver = if devolver { -resultado } else { Decimal::ZERO };
    let a_compensar = if devolver { Decimal::ZERO } else { pendiente - aplicado + (-resultado).max(Decimal::ZERO) };

    Modelo303 {
        periodo: entrada.periodo,
        opciones: opciones.clone(),
        devengado,
        recargo_equivalencia: recargo,
        base_exenta,
        base_tiques,
        total_devengado,
        deducible_corrientes: corrientes,
        deducible_bienes_inversion: bienes,
        deducible_corrientes_tipos: corrientes_tipos,
        deducible_bienes_tipos: bienes_tipos,
        total_deducir,
        diferencia,
        compensar_pendiente: pendiente,
        compensar_aplicado: aplicado,
        resultado,
        a_ingresar: resultado.max(Decimal::ZERO),
        a_devolver,
        a_compensar,
        avisos,
    }
}

/// Resultado de un trimestre en el resumen anual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenTrimestre {
    pub periodo: PeriodoFiscal,
    pub total_devengado: Decimal,
    pub total_deducir: Decimal,
    pub resultado: Decimal,
    /// El resultado procede de una liquidación guardada (no recalculada).
    pub guardado: bool,
}

/// Modelo 390: resumen anual del IVA.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Modelo390 {
    pub ejercicio: i32,
    /// Agregado del año con las mismas reglas que el 303.
    pub anual: Modelo303,
    /// Volumen de operaciones: bases devengadas, incluidas las exentas.
    pub volumen_operaciones: Decimal,
    pub trimestres: Vec<ResumenTrimestre>,
    /// Suma de los resultados de los cuatro trimestres.
    pub suma_resultados: Decimal,
}

impl Modelo390 {
    pub fn new(anual: Modelo303, trimestres: Vec<ResumenTrimestre>) -> Self {
        let volumen_operaciones = anual.devengado.iter().map(|l| l.base).sum::<Decimal>() + anual.base_exenta;
        Self {
            ejercicio: anual.periodo.ejercicio,
            volumen_operaciones,
            suma_resultados: trimestres.iter().map(|t| t.resultado).sum(),
            trimestres,
            anual,
        }
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::Condiciones;
    use crate::fiscal::periodo::Periodo;
    use crate::fiscal::registro::apuntes;
    use crate::fiscal::registro::pruebas::*;

    fn t1() -> PeriodoFiscal {
        PeriodoFiscal::new(2026, Periodo::T1)
    }

    fn calcular(emitidas: &[Apunte], recibidas: &[Apunte], pendiente: Decimal, opciones: &OpcionesIva) -> Modelo303 {
        let vacio = HashSet::new();
        let entrada =
            EntradaIva { periodo: t1(), emitidas, recibidas, gastos_de_bienes: &vacio, bienes: &[], pendiente_anterior: pendiente };
        calcular_303(&entrada, opciones)
    }

    #[test]
    fn devengado_deducible_y_resultado() {
        let re = Condiciones { recargo_equivalencia: true, ..Default::default() };
        let emitidas = apuntes(&[
            doc(1, TipoDocumento::Factura, fecha(1, 10), "A", &[(1000, 21), (200, 10)], Condiciones::default()),
            doc(2, TipoDocumento::Factura, fecha(2, 10), "B", &[(100, 21)], re),
            doc(3, TipoDocumento::Tique, fecha(2, 11), "", &[(50, 21), (30, 0)], Condiciones::default()),
            doc(4, TipoDocumento::Factura, fecha(3, 1), "A", &[(-100, 21)], Condiciones::default()),
        ]);
        let mut no_deducible = doc(6, TipoDocumento::Gasto, fecha(2, 2), "P", &[(500, 21)], Condiciones::default());
        no_deducible.datos.deducible = false;
        let recibidas = apuntes(&[doc(5, TipoDocumento::Gasto, fecha(1, 15), "P", &[(400, 21), (100, 4)], Condiciones::default()), no_deducible]);

        let m = calcular(&emitidas, &recibidas, Decimal::ZERO, &OpcionesIva::default());
        let devengado: Vec<_> = m.devengado.iter().map(|l| (l.tipo, l.base, l.cuota)).collect();
        // 21 %: 1000 + 100 + 50 − 100 = 1050 → 220,50; 10 %: 200 → 20.
        assert_eq!(devengado, [(dec!(21), dec!(1050.00), dec!(220.50)), (dec!(10), dec!(200.00), dec!(20.00))]);
        let recargo: Vec<_> = m.recargo_equivalencia.iter().map(|l| (l.tipo, l.base, l.cuota)).collect();
        assert_eq!(recargo, [(dec!(5.2), dec!(100.00), dec!(5.20))]);
        assert_eq!((m.base_exenta, m.base_tiques), (dec!(30.00), dec!(80.00)));
        assert_eq!(m.total_devengado, dec!(245.70));
        assert_eq!((m.deducible_corrientes.base, m.deducible_corrientes.cuota), (dec!(500.00), dec!(88.00)));
        assert_eq!(m.total_deducir, dec!(88.00));
        assert_eq!((m.resultado, m.a_ingresar, m.a_compensar), (dec!(157.70), dec!(157.70), dec!(0)));

        let sin_tiques = calcular(&emitidas, &recibidas, Decimal::ZERO, &OpcionesIva { computar_tiques: false, ..Default::default() });
        assert_eq!(sin_tiques.total_devengado, dec!(235.20));
    }

    #[test]
    fn compensacion_de_periodos_anteriores() {
        let emitidas = apuntes(&[doc(1, TipoDocumento::Factura, fecha(1, 10), "A", &[(1000, 21)], Condiciones::default())]);
        let m = calcular(&emitidas, &[], dec!(50), &OpcionesIva::default());
        assert_eq!((m.compensar_aplicado, m.resultado, m.a_compensar), (dec!(50), dec!(160.00), dec!(0)));
        let m = calcular(&emitidas, &[], dec!(300), &OpcionesIva::default());
        assert_eq!((m.compensar_aplicado, m.resultado, m.a_compensar), (dec!(210.00), dec!(0.00), dec!(90.00)));
        let manual = calcular(&emitidas, &[], dec!(300), &OpcionesIva { cuotas_a_compensar: Some(dec!(10)), ..Default::default() });
        assert_eq!(manual.resultado, dec!(200.00));
    }

    #[test]
    fn resultado_negativo_se_compensa_o_se_devuelve_en_el_ultimo_periodo() {
        let recibidas = apuntes(&[doc(1, TipoDocumento::Gasto, fecha(1, 10), "P", &[(1000, 21)], Condiciones::default())]);
        let devolucion = OpcionesIva { solicitar_devolucion: true, ..Default::default() };
        let m = calcular(&[], &recibidas, dec!(20), &devolucion);
        assert_eq!((m.resultado, m.a_devolver, m.a_compensar), (dec!(-210.00), dec!(0), dec!(230.00)));
        assert_eq!(m.avisos.len(), 1);

        let vacio = HashSet::new();
        let entrada = EntradaIva {
            periodo: PeriodoFiscal::new(2026, Periodo::T4),
            emitidas: &[],
            recibidas: &recibidas,
            gastos_de_bienes: &vacio,
            bienes: &[],
            pendiente_anterior: dec!(20),
        };
        let m = calcular_303(&entrada, &devolucion);
        assert_eq!((m.compensar_aplicado, m.resultado, m.a_devolver, m.a_compensar), (dec!(20), dec!(-230.00), dec!(230.00), dec!(0)));
    }

    #[test]
    fn bienes_de_inversion_en_su_linea() {
        let recibidas = apuntes(&[
            doc(1, TipoDocumento::Gasto, fecha(1, 10), "P", &[(1000, 21)], Condiciones::default()),
            doc(2, TipoDocumento::Gasto, fecha(1, 11), "P", &[(100, 21)], Condiciones::default()),
        ]);
        let de_bienes = HashSet::from([1]);
        let bienes = [IvaBien { tipo: dec!(21), base: dec!(500), cuota: dec!(105) }];
        let entrada =
            EntradaIva { periodo: t1(), emitidas: &[], recibidas: &recibidas, gastos_de_bienes: &de_bienes, bienes: &bienes, pendiente_anterior: dec!(0) };
        let m = calcular_303(&entrada, &OpcionesIva::default());
        assert_eq!((m.deducible_corrientes.base, m.deducible_corrientes.cuota), (dec!(100.00), dec!(21.00)));
        assert_eq!((m.deducible_bienes_inversion.base, m.deducible_bienes_inversion.cuota), (dec!(1500.00), dec!(315.00)));
        // Desglose por tipo para el 390.
        let tipos: Vec<_> = m.deducible_bienes_tipos.iter().map(|l| (l.tipo, l.base, l.cuota)).collect();
        assert_eq!(tipos, [(dec!(21), dec!(1500.00), dec!(315.00))]);
        assert_eq!(m.deducible_corrientes_tipos.len(), 1);
        let sin = calcular_303(&entrada, &OpcionesIva { computar_bienes: false, ..Default::default() });
        assert_eq!(sin.total_deducir, dec!(21.00));
    }
}
