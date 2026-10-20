//! Agentes (comerciales a comisión) y vendedores (empleados de tienda): comparten fichero.
//!
//! Diferencia intencionada con FactuCont: el agente tiene asignadas sus rutas, de modo que
//! «Asignar agentes a clientes por rutas» puede proponer el agente de cada ruta.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::validacion::{ErroresValidacion, Validador, porcentaje, recortar, siguiente_codigo_numerico};

/// Datos editables de un agente o vendedor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosAgente {
    /// Código visible, único ("001", "002"…).
    pub codigo: String,
    pub nombre: String,
    /// % de comisión (agentes) o de incentivo (vendedores).
    pub comision: Decimal,
    /// Rutas comerciales que atiende.
    pub rutas: Vec<String>,
    pub notas: String,
}

/// Agente guardado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Agente {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosAgente,
}

impl DatosAgente {
    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        recortar(&mut [&mut self.codigo, &mut self.nombre]);
        self.rutas = crate::listas::normalizar(std::mem::take(&mut self.rutas));
        let mut v = Validador::default();
        v.obligatorio(&self.codigo, "codigo");
        v.obligatorio(&self.nombre, "nombre");
        porcentaje(&mut v, self.comision, "comision");
        v.resultado(self)
    }
}

/// Siguiente código de agente ("001", "002"…).
pub fn siguiente_codigo<'a>(existentes: impl IntoIterator<Item = &'a str>) -> String {
    siguiente_codigo_numerico(existentes, 3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn valida_y_normaliza_rutas() {
        let a = DatosAgente {
            codigo: "001".into(),
            nombre: " Ana ".into(),
            comision: dec!(5),
            rutas: vec![" Norte".into(), "".into(), "norte".into(), "Sur".into()],
            ..Default::default()
        };
        let a = a.validar().unwrap();
        assert_eq!(a.nombre, "Ana");
        assert_eq!(a.rutas, ["Norte", "Sur"]);
    }

    #[test]
    fn errores() {
        let campos: Vec<_> =
            DatosAgente { comision: dec!(-1), ..Default::default() }.validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["codigo", "nombre", "comision"]);
        assert_eq!(siguiente_codigo(["001", "007"]), "008");
        assert_eq!(siguiente_codigo(Vec::<&str>::new()), "001");
    }
}
