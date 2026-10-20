//! Reglas de las operaciones masivas del menú Editar sobre artículos.
//!
//! Mejoras sobre FactuCont (spec 00 §9.3): además del porcentaje admite un importe fijo, filtra
//! también por rango de códigos y resuelve las dudas abiertas así:
//! - El precio nuevo se redondea a los decimales del precio actual (mínimo 2, máximo 5).
//! - Si cambia la compra, las tarifas con margen se recalculan (siguen a la compra).
//! - Si cambia una tarifa con margen, se recalcula su margen para que dé el precio nuevo.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::articulo::{DatosArticulo, decimales_precio, misma_familia, redondear_precio};

/// Artículos a los que afecta una operación masiva; los criterios vacíos no filtran.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SeleccionArticulos {
    pub familia: Option<String>,
    pub proveedor_id: Option<i64>,
    /// Primer código del rango (incluido, orden alfabético).
    pub codigo_desde: Option<String>,
    /// Último código del rango (incluido).
    pub codigo_hasta: Option<String>,
}

impl SeleccionArticulos {
    pub fn admite(&self, a: &DatosArticulo) -> bool {
        let vacio = |o: &Option<String>| o.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        vacio(&self.familia).is_none_or(|f| misma_familia(&f, &a.familia))
            && self.proveedor_id.is_none_or(|p| a.proveedor_id == Some(p))
            && vacio(&self.codigo_desde).is_none_or(|d| a.codigo.as_str() >= d.as_str())
            && vacio(&self.codigo_hasta).is_none_or(|h| a.codigo.as_str() <= h.as_str())
    }
}

/// Precio que se modifica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum PrecioAfectado {
    Compra,
    Tarifa1,
    Tarifa2,
    Tarifa3,
}

impl PrecioAfectado {
    fn tarifa(self) -> Option<usize> {
        match self {
            Self::Compra => None,
            Self::Tarifa1 => Some(0),
            Self::Tarifa2 => Some(1),
            Self::Tarifa3 => Some(2),
        }
    }
}

/// Cómo cambia el precio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "valor", rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Variacion {
    /// Porcentaje con signo: 10 sube un 10 %, -5 baja un 5 %.
    Porcentaje(Decimal),
    /// Importe con signo que se suma al precio.
    Importe(Decimal),
}

/// Editar › Modificación automática de precios.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ModificacionPrecios {
    #[serde(default)]
    pub seleccion: SeleccionArticulos,
    pub precio: PrecioAfectado,
    pub variacion: Variacion,
}

/// Precio de un artículo antes y después de la modificación (simulación o resultado).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CambioPrecio {
    pub articulo_id: i64,
    pub codigo: String,
    pub descripcion: String,
    pub antes: Decimal,
    pub despues: Decimal,
    /// Margen de la tarifa (si tiene) antes y después; en compras, `None`.
    pub margen_antes: Option<Decimal>,
    pub margen_despues: Option<Decimal>,
}

/// Aplica la modificación a un artículo. Devuelve (precio antes, precio después) o un error si
/// el precio quedaría negativo.
pub fn modificar_precio(a: &mut DatosArticulo, m: &ModificacionPrecios) -> Result<(Decimal, Decimal), String> {
    let antes = match m.precio.tarifa() {
        None => a.precio_compra,
        Some(i) => a.tarifas[i].precio,
    };
    let bruto = match m.variacion {
        Variacion::Porcentaje(pct) => antes * (Decimal::ONE + pct / Decimal::ONE_HUNDRED),
        Variacion::Importe(importe) => antes + importe,
    };
    let nuevo = redondear_precio(bruto, decimales_precio(antes));
    if nuevo < Decimal::ZERO {
        return Err(format!("el precio de {} quedaría negativo ({nuevo})", a.codigo));
    }
    match m.precio.tarifa() {
        None => a.fijar_compra(nuevo),
        Some(i) => a.fijar_precio(i, nuevo),
    }
    let despues = m.precio.tarifa().map_or(a.precio_compra, |i| a.tarifas[i].precio);
    Ok((antes, despues))
}

/// Margen de la tarifa afectada (ninguno si se modifica la compra).
pub fn margen_afectado(a: &DatosArticulo, precio: PrecioAfectado) -> Option<Decimal> {
    precio.tarifa().and_then(|i| a.tarifas[i].margen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::articulo::Tarifa;
    use rust_decimal_macros::dec;

    fn articulo(codigo: &str) -> DatosArticulo {
        let mut a = DatosArticulo {
            codigo: codigo.into(),
            descripcion: "x".into(),
            familia: "Tornillería".into(),
            proveedor_id: Some(1),
            precio_compra: dec!(10.00),
            ..Default::default()
        };
        a.tarifas = [Tarifa { margen: Some(dec!(25)), precio: dec!(12.50) }, Tarifa { margen: None, precio: dec!(20.00) }, Tarifa::default()];
        a
    }

    fn modificacion(precio: PrecioAfectado, variacion: Variacion) -> ModificacionPrecios {
        ModificacionPrecios { seleccion: SeleccionArticulos::default(), precio, variacion }
    }

    #[test]
    fn seleccion_por_familia_proveedor_y_rango() {
        let a = articulo("B10");
        let s = |f: Option<&str>, p: Option<i64>, d: Option<&str>, h: Option<&str>| SeleccionArticulos {
            familia: f.map(Into::into),
            proveedor_id: p,
            codigo_desde: d.map(Into::into),
            codigo_hasta: h.map(Into::into),
        };
        assert!(s(None, None, None, None).admite(&a));
        assert!(s(Some("TORNILLERÍA"), Some(1), Some("B"), Some("B2")).admite(&a));
        assert!(s(Some(""), None, Some(" "), None).admite(&a), "los textos vacíos no filtran");
        assert!(!s(Some("Pinturas"), None, None, None).admite(&a));
        assert!(!s(None, Some(2), None, None).admite(&a));
        assert!(!s(None, None, Some("C"), None).admite(&a));
        assert!(!s(None, None, None, Some("A")).admite(&a));
    }

    #[test]
    fn subir_la_compra_arrastra_las_tarifas_con_margen() {
        let mut a = articulo("A");
        let r = modificar_precio(&mut a, &modificacion(PrecioAfectado::Compra, Variacion::Porcentaje(dec!(10)))).unwrap();
        assert_eq!(r, (dec!(10.00), dec!(11.00)));
        assert_eq!(a.tarifas[0].precio, dec!(13.75));
        assert_eq!(a.tarifas[1].precio, dec!(20.00), "la tarifa fija no cambia");
    }

    #[test]
    fn cambiar_una_tarifa_con_margen_recalcula_el_margen() {
        let mut a = articulo("A");
        let r = modificar_precio(&mut a, &modificacion(PrecioAfectado::Tarifa1, Variacion::Importe(dec!(0.50)))).unwrap();
        assert_eq!(r, (dec!(12.50), dec!(13.00)));
        assert_eq!(a.tarifas[0].margen, Some(dec!(30)));
        let r = modificar_precio(&mut a, &modificacion(PrecioAfectado::Tarifa2, Variacion::Porcentaje(dec!(-5)))).unwrap();
        assert_eq!(r, (dec!(20.00), dec!(19.00)));
        assert_eq!(a.tarifas[1].margen, None);
    }

    #[test]
    fn conserva_los_decimales_y_no_admite_negativos() {
        let mut a = articulo("A");
        a.precio_compra = dec!(1.2345);
        let r = modificar_precio(&mut a, &modificacion(PrecioAfectado::Compra, Variacion::Porcentaje(dec!(3)))).unwrap();
        assert_eq!(r.1, dec!(1.2715));
        assert!(modificar_precio(&mut a, &modificacion(PrecioAfectado::Tarifa2, Variacion::Importe(dec!(-30)))).is_err());
    }
}
