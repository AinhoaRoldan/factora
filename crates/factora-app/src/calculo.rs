use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::calculo::{self, Condiciones, LineaCalculo, TablaRecargo, Totales};
use factora_core::plazos::{self, FormaPago, Plazo};
use rust_decimal::Decimal;

/// Cálculos sin persistencia: totales de documento y plazos de cobro.
#[derive(Clone)]
pub struct ServicioCalculo {
    recargos: Arc<dyn TablaRecargo + Send + Sync>,
}

impl ServicioCalculo {
    pub fn new(recargos: Arc<dyn TablaRecargo + Send + Sync>) -> Self {
        Self { recargos }
    }

    pub fn totales(&self, lineas: &[LineaCalculo], condiciones: &Condiciones) -> Totales {
        calculo::calcular(lineas, condiciones, self.recargos.as_ref())
    }

    pub fn plazos(&self, importe: Decimal, fecha: NaiveDate, forma: &FormaPago) -> Vec<Plazo> {
        plazos::generar(importe, fecha, forma)
    }
}
