//! Reordenar gastos: renumera los gastos de una serie y ejercicio por orden cronológico.
//!
//! Las facturas recibidas se registran según llegan; esta operación asigna números correlativos
//! por fecha desde un número inicial. No toca el número de la factura del proveedor ni ningún otro
//! tipo de documento. Empates de fecha: se respeta el orden del número actual y, después, el de alta.
//! Como en Factora el ejercicio del gasto es el año de su fecha, no existe el «solapamiento» de
//! FactuCont (gastos con la numeración de un año y fecha de otro).

use serde::{Deserialize, Serialize};

use crate::documento::{Documento, TipoDocumento, numero_visible};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CambioNumero {
    pub id: i64,
    pub anterior: String,
    pub nuevo: String,
    #[serde(skip)]
    pub numero: u32,
}

/// Nueva numeración de los gastos dados (de una misma serie y ejercicio). Solo devuelve los que cambian.
pub fn reordenar(gastos: &[Documento], numero_inicial: u32) -> Vec<CambioNumero> {
    let mut ordenados: Vec<&Documento> = gastos.iter().filter(|d| d.datos.tipo == TipoDocumento::Gasto).collect();
    ordenados.sort_by_key(|d| (d.datos.fecha, d.numero, d.id));
    ordenados
        .into_iter()
        .zip(numero_inicial.max(1)..)
        .filter(|(d, n)| d.numero != Some(*n))
        .map(|(d, n)| CambioNumero {
            id: d.id,
            anterior: d.numero_visible(),
            nuevo: numero_visible(&d.datos.serie, d.ejercicio, Some(n)),
            numero: n,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calculo::Condiciones;
    use crate::fiscal::registro::pruebas::*;

    #[test]
    fn numera_por_fecha_y_conserva_los_que_ya_estan_bien() {
        let mut g1 = doc(1, TipoDocumento::Gasto, fecha(3, 1), "P", &[(10, 21)], Condiciones::default());
        let mut g2 = doc(2, TipoDocumento::Gasto, fecha(1, 15), "P", &[(10, 21)], Condiciones::default());
        let mut g3 = doc(3, TipoDocumento::Gasto, fecha(1, 15), "P", &[(10, 21)], Condiciones::default());
        let g4 = doc(4, TipoDocumento::Gasto, fecha(4, 1), "P", &[(10, 21)], Condiciones::default());
        (g1.numero, g2.numero, g3.numero) = (Some(1), Some(3), Some(2));
        let cambios: Vec<_> = reordenar(&[g1, g2, g3, g4], 1).into_iter().map(|c| (c.id, c.anterior, c.nuevo)).collect();
        assert_eq!(
            cambios,
            [(3, "2600002".into(), "2600001".into()), (2, "2600003".into(), "2600002".into()), (1, "2600001".into(), "2600003".into())]
        );
    }
}
