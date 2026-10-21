//! Cálculo de totales de un documento (factura, albarán, presupuesto…).
//!
//! Reglas (confirmadas en la demo de FactuCont, `docs/hallazgos-demo.md`):
//! 1. Importe de línea = cantidad × precio × (1 − dto/100), redondeado a céntimos **por línea**.
//! 2. Las líneas se agrupan por tipo de IVA en orden de aparición.
//! 3. El descuento general se aplica a la suma redondeada de cada grupo y se vuelve a redondear.
//! 4. Sin IVA incluido: cuota de IVA = base × tipo, redondeada.
//! 5. Con IVA incluido: base = bruto / (1 + tipo), redondeada; cuota = bruto − base.
//!    **Diferencia intencionada**: FactuCont calcula la cuota como base × tipo, de modo que un
//!    precio de 10,00 € con IVA incluido factura 9,99 €. Factora garantiza que el total
//!    coincide con el precio mostrado. El precio con IVA incluido no incluye el recargo.
//!    Con [`Condiciones::cuota_sobre_base`] (tiques con la opción «Ajustar el IVA de los tiques»
//!    desactivada) la cuota vuelve a ser base × tipo, como en FactuCont.
//! 6. Recargo de equivalencia = base × % recargo del tipo, redondeado, por grupo.
//! 7. Retención = Σ bases × % retención, redondeada; se resta del total.
//! 8. Exento de IVA: todas las líneas tributan al 0 %.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::dinero::{con_descuento, porcentaje, redondear};

/// Una línea de documento a efectos de cálculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LineaCalculo {
    pub cantidad: Decimal,
    pub precio: Decimal,
    /// Descuento de la línea en %.
    #[serde(default)]
    pub descuento: Decimal,
    /// Tipo de IVA en %.
    pub iva: Decimal,
    /// Línea de solo texto: no tiene importe.
    #[serde(default)]
    pub comentario: bool,
}

/// Condiciones del documento que afectan al cálculo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Condiciones {
    /// Descuento general en %.
    pub descuento_general: Decimal,
    /// Los precios de las líneas incluyen el IVA.
    pub iva_incluido: bool,
    /// Cliente acogido al recargo de equivalencia.
    pub recargo_equivalencia: bool,
    /// % de retención (IRPF); cero si no retiene.
    pub retencion: Decimal,
    /// Operación exenta de IVA.
    pub exento: bool,
    /// Con IVA incluido, cuota = base × tipo redondeada (el total puede diferir un céntimo del
    /// importe tecleado) en lugar de total − base. No se elige a mano: el caso de uso lo fija en
    /// los tiques según la configuración (`ajustar_iva_tiques`).
    pub cuota_sobre_base: bool,
}

/// Porcentaje de recargo de equivalencia que corresponde a cada tipo de IVA.
pub trait TablaRecargo {
    fn recargo(&self, iva: Decimal) -> Decimal;
}

/// Tipos de recargo de equivalencia vigentes (Ley 37/1992, art. 161).
#[derive(Debug, Clone, Copy, Default)]
pub struct RecargoVigente;

impl RecargoVigente {
    /// Pares (tipo de IVA, recargo) en %.
    const TABLA: [(Decimal, Decimal); 5] = [
        (Decimal::from_parts(21, 0, 0, false, 0), Decimal::from_parts(52, 0, 0, false, 1)),
        (Decimal::from_parts(10, 0, 0, false, 0), Decimal::from_parts(14, 0, 0, false, 1)),
        (Decimal::from_parts(5, 0, 0, false, 0), Decimal::from_parts(62, 0, 0, false, 2)),
        (Decimal::from_parts(4, 0, 0, false, 0), Decimal::from_parts(5, 0, 0, false, 1)),
        (Decimal::from_parts(2, 0, 0, false, 0), Decimal::from_parts(26, 0, 0, false, 2)),
    ];
}

impl TablaRecargo for RecargoVigente {
    fn recargo(&self, iva: Decimal) -> Decimal {
        Self::TABLA
            .iter()
            .find(|(tipo, _)| *tipo == iva)
            .map_or(Decimal::ZERO, |(_, recargo)| *recargo)
    }
}

/// Totales de un tipo de IVA.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct GrupoIva {
    pub iva: Decimal,
    pub base: Decimal,
    pub cuota_iva: Decimal,
    pub recargo: Decimal,
    pub cuota_recargo: Decimal,
}

/// Resultado del cálculo de un documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Totales {
    /// Importe redondeado de cada línea, en el mismo orden (cero en comentarios).
    pub importes_linea: Vec<Decimal>,
    pub grupos: Vec<GrupoIva>,
    pub base_imponible: Decimal,
    pub cuota_iva: Decimal,
    pub cuota_recargo: Decimal,
    pub retencion: Decimal,
    pub total: Decimal,
}

/// Calcula los totales de un documento.
pub fn calcular(lineas: &[LineaCalculo], condiciones: &Condiciones, recargos: &dyn TablaRecargo) -> Totales {
    let mut importes_linea = Vec::with_capacity(lineas.len());
    let mut brutos: Vec<(Decimal, Decimal)> = Vec::new();

    for linea in lineas {
        if linea.comentario {
            importes_linea.push(Decimal::ZERO);
            continue;
        }
        let importe = redondear(con_descuento(linea.cantidad * linea.precio, linea.descuento));
        importes_linea.push(importe);

        let iva = if condiciones.exento { Decimal::ZERO } else { linea.iva };
        match brutos.iter_mut().find(|(tipo, _)| *tipo == iva) {
            Some((_, suma)) => *suma += importe,
            None => brutos.push((iva, importe)),
        }
    }

    let grupos: Vec<GrupoIva> = brutos
        .into_iter()
        .map(|(iva, suma)| grupo(iva, suma, condiciones, recargos))
        .collect();

    let base_imponible: Decimal = grupos.iter().map(|g| g.base).sum();
    let cuota_iva: Decimal = grupos.iter().map(|g| g.cuota_iva).sum();
    let cuota_recargo: Decimal = grupos.iter().map(|g| g.cuota_recargo).sum();
    let retencion = redondear(porcentaje(base_imponible, condiciones.retencion));

    Totales {
        importes_linea,
        grupos,
        base_imponible,
        cuota_iva,
        cuota_recargo,
        retencion,
        total: base_imponible + cuota_iva + cuota_recargo - retencion,
    }
}

fn grupo(iva: Decimal, suma: Decimal, condiciones: &Condiciones, recargos: &dyn TablaRecargo) -> GrupoIva {
    let importe = redondear(con_descuento(suma, condiciones.descuento_general));

    let (base, cuota_iva) = if condiciones.iva_incluido {
        let base = redondear(importe * Decimal::ONE_HUNDRED / (Decimal::ONE_HUNDRED + iva));
        let cuota = if condiciones.cuota_sobre_base { redondear(porcentaje(base, iva)) } else { importe - base };
        (base, cuota)
    } else {
        (importe, redondear(porcentaje(importe, iva)))
    };

    let recargo = if condiciones.recargo_equivalencia { recargos.recargo(iva) } else { Decimal::ZERO };

    GrupoIva {
        iva,
        base,
        cuota_iva,
        recargo,
        cuota_recargo: redondear(porcentaje(base, recargo)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn linea(cantidad: Decimal, precio: Decimal, descuento: Decimal, iva: Decimal) -> LineaCalculo {
        LineaCalculo { cantidad, precio, descuento, iva, comentario: false }
    }

    /// Las cinco líneas de la factura de referencia 2600002 de la demo.
    fn lineas_referencia() -> Vec<LineaCalculo> {
        vec![
            linea(dec!(1), dec!(0.005), dec!(0), dec!(21)),
            linea(dec!(1), dec!(0.005), dec!(0), dec!(21)),
            linea(dec!(3), dec!(10.333), dec!(7.5), dec!(21)),
            linea(dec!(1.5), dec!(19.99), dec!(0), dec!(10)),
            linea(dec!(7), dec!(0.155), dec!(3), dec!(4)),
        ]
    }

    fn con_dto_general() -> Condiciones {
        Condiciones { descuento_general: dec!(5), ..Default::default() }
    }

    fn bases(t: &Totales) -> Vec<Decimal> {
        t.grupos.iter().map(|g| g.base).collect()
    }

    fn cuotas_iva(t: &Totales) -> Vec<Decimal> {
        t.grupos.iter().map(|g| g.cuota_iva).collect()
    }

    #[test]
    fn redondea_por_linea_y_agrupa_por_tipo() {
        let t = calcular(&lineas_referencia(), &Condiciones::default(), &RecargoVigente);
        assert_eq!(t.importes_linea, vec![dec!(0.01), dec!(0.01), dec!(28.67), dec!(29.99), dec!(1.05)]);
        assert_eq!(bases(&t), vec![dec!(28.69), dec!(29.99), dec!(1.05)]);
        assert_eq!(cuotas_iva(&t), vec![dec!(6.02), dec!(3.00), dec!(0.04)]);
        assert_eq!(t.total, dec!(68.79));
    }

    #[test]
    fn descuento_general_sobre_base_redondeada_del_grupo() {
        // Factura 2600002 de la demo.
        let t = calcular(&lineas_referencia(), &con_dto_general(), &RecargoVigente);
        assert_eq!(bases(&t), vec![dec!(27.26), dec!(28.49), dec!(1.00)]);
        assert_eq!(cuotas_iva(&t), vec![dec!(5.72), dec!(2.85), dec!(0.04)]);
        assert_eq!(t.total, dec!(65.36));
    }

    #[test]
    fn retencion_sobre_suma_de_bases() {
        // Factura 2600003 de la demo.
        let condiciones = Condiciones { retencion: dec!(21), ..con_dto_general() };
        let t = calcular(&lineas_referencia(), &condiciones, &RecargoVigente);
        assert_eq!(t.retencion, dec!(11.92));
        assert_eq!(t.total, dec!(53.44));
    }

    #[test]
    fn recargo_de_equivalencia_por_grupo() {
        // Factura 2600004 de la demo.
        let condiciones = Condiciones { recargo_equivalencia: true, ..con_dto_general() };
        let t = calcular(&lineas_referencia(), &condiciones, &RecargoVigente);
        let recargos: Vec<_> = t.grupos.iter().map(|g| (g.recargo, g.cuota_recargo)).collect();
        assert_eq!(recargos, vec![(dec!(5.2), dec!(1.42)), (dec!(1.4), dec!(0.40)), (dec!(0.5), dec!(0.01))]);
        assert_eq!(t.total, dec!(67.19));
    }

    #[test]
    fn iva_incluido_desglosa_por_grupo() {
        // Factura 2600005 de la demo (coincide con FactuCont en este caso).
        let condiciones = Condiciones { iva_incluido: true, ..con_dto_general() };
        let t = calcular(&lineas_referencia(), &condiciones, &RecargoVigente);
        assert_eq!(bases(&t), vec![dec!(22.53), dec!(25.90), dec!(0.96)]);
        assert_eq!(cuotas_iva(&t), vec![dec!(4.73), dec!(2.59), dec!(0.04)]);
        assert_eq!(t.total, dec!(56.75));
    }

    #[test]
    fn iva_incluido_respeta_el_precio_mostrado() {
        // Diferencia intencionada: FactuCont factura 9,99 (8,26 + 1,73) en la factura 2600006.
        let condiciones = Condiciones { iva_incluido: true, ..Default::default() };
        let t = calcular(&[linea(dec!(1), dec!(10), dec!(0), dec!(21))], &condiciones, &RecargoVigente);
        assert_eq!(bases(&t), vec![dec!(8.26)]);
        assert_eq!(cuotas_iva(&t), vec![dec!(1.74)]);
        assert_eq!(t.total, dec!(10.00));
    }

    #[test]
    fn cuota_sobre_base_como_factucont() {
        // Sin ajustar: 10,00 € con IVA incluido factura 8,26 + 1,73 = 9,99 €.
        let condiciones = Condiciones { iva_incluido: true, cuota_sobre_base: true, ..Default::default() };
        let t = calcular(&[linea(dec!(1), dec!(10), dec!(0), dec!(21))], &condiciones, &RecargoVigente);
        assert_eq!((bases(&t), cuotas_iva(&t), t.total), (vec![dec!(8.26)], vec![dec!(1.73)], dec!(9.99)));
        let sin_incluir = Condiciones { cuota_sobre_base: true, ..Default::default() };
        let t = calcular(&[linea(dec!(1), dec!(10), dec!(0), dec!(21))], &sin_incluir, &RecargoVigente);
        assert_eq!(t.total, dec!(12.10), "sin IVA incluido no cambia nada");
    }

    #[test]
    fn exento_agrupa_todo_al_cero() {
        let condiciones = Condiciones { exento: true, ..Default::default() };
        let t = calcular(&lineas_referencia(), &condiciones, &RecargoVigente);
        assert_eq!(bases(&t), vec![dec!(59.73)]);
        assert_eq!(t.cuota_iva, dec!(0));
        assert_eq!(t.total, dec!(59.73));
    }

    #[test]
    fn los_comentarios_no_suman() {
        let mut lineas = lineas_referencia();
        lineas.insert(0, LineaCalculo { comentario: true, ..linea(dec!(0), dec!(0), dec!(0), dec!(0)) });
        let t = calcular(&lineas, &Condiciones::default(), &RecargoVigente);
        assert_eq!(t.importes_linea[0], dec!(0));
        assert_eq!(t.grupos.len(), 3);
        assert_eq!(t.total, dec!(68.79));
    }

    #[test]
    fn documento_vacio() {
        let t = calcular(&[], &Condiciones::default(), &RecargoVigente);
        assert!(t.grupos.is_empty());
        assert_eq!(t.total, dec!(0));
    }
}
