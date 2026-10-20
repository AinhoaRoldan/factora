//! Liquidaciones guardadas: el resultado de un 303 o un 130 tal como se presentó.
//!
//! Sirven para arrastrar las cuotas a compensar del 303 (también de un ejercicio al siguiente,
//! como la «memoria» del triángulo rojo de FactuCont) y los pagos fraccionados anteriores del 130.
//! Lo guardado prevalece sobre lo recalculado.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::periodo::PeriodoFiscal;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum ModeloLiquidacion {
    #[serde(rename = "303")]
    Iva303,
    #[serde(rename = "130")]
    Irpf130,
}

impl ModeloLiquidacion {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Iva303 => "303",
            Self::Irpf130 => "130",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        [Self::Iva303, Self::Irpf130].into_iter().find(|m| m.codigo() == codigo)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Liquidacion {
    pub modelo: ModeloLiquidacion,
    pub periodo: PeriodoFiscal,
    /// Resultado de la autoliquidación (positivo: a ingresar).
    pub resultado: Decimal,
    /// 303: cuotas que quedan para compensar en periodos posteriores.
    pub a_compensar: Decimal,
    pub fecha: NaiveDate,
}
