//! Operaciones con terceros: modelo 347 y «clientes/proveedores que superan cantidad».
//!
//! Reglas:
//! - Se agrupa por NIF (o por nombre si el documento no tiene NIF) y lado: clientes (clave B,
//!   entregas) con las facturas emitidas, proveedores (clave A, adquisiciones) con los gastos.
//!   Los tiques (facturas simplificadas, normalmente sin destinatario) no se incluyen.
//! - Importe de cada operación = total con IVA y recargo, sin restar la retención. Las
//!   rectificativas restan.
//! - Nunca computan los gastos de nóminas y Seguridad Social.
//! - 347: además se excluyen las operaciones con retención (ya declaradas en 190/180) y se lista
//!   a quien supere 3.005,06 € en el año, con desglose trimestral.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::epigrafes::{ClaseEpigrafe, ClasificadorEpigrafes, clase_de};
use super::periodo::Periodo;
use super::registro::Apunte;
use crate::documento::{Lado, TipoDocumento};

/// Umbral del modelo 347 (equivalente a las antiguas 500.000 pesetas).
pub const UMBRAL_347: Decimal = Decimal::from_parts(300_506, 0, 0, false, 2);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OperacionesTercero {
    pub nif: String,
    pub nombre: String,
    /// Código postal y país del último documento (domicilio del declarado en el fichero).
    #[serde(default)]
    pub codigo_postal: String,
    #[serde(default)]
    pub pais: String,
    pub lado: Lado,
    /// A: adquisiciones (proveedores); B: entregas (clientes).
    pub clave: String,
    pub documentos: usize,
    pub importe: Decimal,
    /// Importe de cada trimestre natural (1T..4T).
    pub trimestres: [Decimal; 4],
}

/// Criterios de agregación.
pub struct CriterioTerceros<'a> {
    pub umbral: Decimal,
    /// Excluir operaciones con retención (347).
    pub excluir_retenciones: bool,
    pub epigrafes: &'a [String],
    pub clasificador: &'a dyn ClasificadorEpigrafes,
}

/// Terceros cuyo volumen de operaciones supera (estrictamente) el umbral, ordenados por lado,
/// importe descendente y nombre.
pub fn terceros_que_superan(apuntes: &[Apunte], criterio: &CriterioTerceros<'_>) -> Vec<OperacionesTercero> {
    let mut mapa: BTreeMap<(u8, String), OperacionesTercero> = BTreeMap::new();
    for a in apuntes {
        if a.tipo == TipoDocumento::Tique || (criterio.excluir_retenciones && !a.retencion.is_zero()) {
            continue;
        }
        let lado = if a.tipo == TipoDocumento::Gasto { Lado::Compra } else { Lado::Venta };
        if lado == Lado::Compra
            && matches!(clase_de(criterio.clasificador, criterio.epigrafes, a.epigrafe), ClaseEpigrafe::Trabajo | ClaseEpigrafe::SeguridadSocial)
        {
            continue;
        }
        let clave = if a.nif.is_empty() { a.tercero.to_uppercase() } else { a.nif.to_uppercase() };
        let t = mapa.entry((lado as u8, clave)).or_insert_with(|| OperacionesTercero {
            nif: a.nif.clone(),
            nombre: a.tercero.clone(),
            codigo_postal: String::new(),
            pais: String::new(),
            lado,
            clave: if lado == Lado::Compra { "A" } else { "B" }.into(),
            documentos: 0,
            importe: Decimal::ZERO,
            trimestres: [Decimal::ZERO; 4],
        });
        let importe = a.importe_operacion();
        if !a.codigo_postal.trim().is_empty() || !a.pais.trim().is_empty() {
            t.codigo_postal = a.codigo_postal.trim().to_string();
            t.pais = a.pais.trim().to_string();
        }
        t.documentos += 1;
        t.importe += importe;
        t.trimestres[Periodo::trimestre_de(a.fecha).indice().unwrap_or(0)] += importe;
    }
    let mut lista: Vec<_> = mapa.into_values().filter(|t| t.importe > criterio.umbral).collect();
    lista.sort_by(|a, b| (a.lado as u8, b.importe, &a.nombre).cmp(&(b.lado as u8, a.importe, &b.nombre)));
    lista
}

/// Modelo 347: declaración anual de operaciones con terceros.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Modelo347 {
    pub ejercicio: i32,
    pub umbral: Decimal,
    pub declarados: Vec<OperacionesTercero>,
    pub total_clientes: Decimal,
    pub total_proveedores: Decimal,
}

impl Modelo347 {
    pub fn new(ejercicio: i32, apuntes_anio: &[Apunte], epigrafes: &[String], clasificador: &dyn ClasificadorEpigrafes) -> Self {
        let criterio = CriterioTerceros { umbral: UMBRAL_347, excluir_retenciones: true, epigrafes, clasificador };
        let declarados = terceros_que_superan(apuntes_anio, &criterio);
        let total = |lado: Lado| declarados.iter().filter(|t| t.lado == lado).map(|t| t.importe).sum();
        Self { ejercicio, umbral: UMBRAL_347, total_clientes: total(Lado::Venta), total_proveedores: total(Lado::Compra), declarados }
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::Condiciones;
    use crate::empresa::EPIGRAFES_POR_DEFECTO;
    use crate::fiscal::epigrafes::ClasificadorPorNombre;
    use crate::fiscal::registro::apuntes;
    use crate::fiscal::registro::pruebas::*;

    #[test]
    fn umbral_trimestres_y_exclusiones() {
        let epigrafes: Vec<String> = EPIGRAFES_POR_DEFECTO.iter().map(ToString::to_string).collect();
        let mut nomina = doc(7, TipoDocumento::Gasto, fecha(3, 1), "N", &[(5000, 0)], Condiciones::default());
        nomina.datos.epigrafe = Some(1);
        let docs = [
            // Cliente A: 2000 + 21 % en 1T y 500 + 21 % en 3T = 3025 > 3005,06.
            doc(1, TipoDocumento::Factura, fecha(2, 1), "A", &[(2000, 21)], Condiciones::default()),
            doc(2, TipoDocumento::Factura, fecha(8, 1), "A", &[(500, 21)], Condiciones::default()),
            // Cliente B: 2483,52 × 1,21 = 3005,06 → no supera.
            doc(3, TipoDocumento::Factura, fecha(2, 1), "B", &[(248352, 21)], Condiciones::default()),
            // Cliente C con retención: fuera del 347.
            doc(4, TipoDocumento::Factura, fecha(2, 1), "C", &[(9000, 21)], Condiciones { retencion: dec!(15), ..Default::default() }),
            // Tique de 10.000: fuera.
            doc(5, TipoDocumento::Tique, fecha(2, 1), "", &[(10000, 21)], Condiciones::default()),
            // Proveedor P: 4000 + 21 %.
            doc(6, TipoDocumento::Gasto, fecha(11, 1), "P", &[(4000, 21)], Condiciones::default()),
            nomina,
        ];
        let mut docs = docs.to_vec();
        docs[2].totales.grupos[0].base = dec!(2483.52);
        docs[2].totales.grupos[0].cuota_iva = dec!(521.54);
        docs[2].totales.total = dec!(3005.06);

        let m = Modelo347::new(2026, &apuntes(&docs), &epigrafes, &ClasificadorPorNombre);
        let resumen: Vec<_> = m.declarados.iter().map(|t| (t.nif.as_str(), t.clave.as_str(), t.importe)).collect();
        assert_eq!(resumen, [("A", "B", dec!(3025.00)), ("P", "A", dec!(4840.00))]);
        assert_eq!(m.declarados[0].trimestres, [dec!(2420.00), dec!(0), dec!(605.00), dec!(0)]);
        assert_eq!((m.total_clientes, m.total_proveedores), (dec!(3025.00), dec!(4840.00)));

        let criterio = CriterioTerceros { umbral: dec!(1000), excluir_retenciones: false, epigrafes: &epigrafes, clasificador: &ClasificadorPorNombre };
        let superan = terceros_que_superan(&apuntes(&docs), &criterio);
        let nifs: Vec<_> = superan.iter().map(|t| t.nif.as_str()).collect();
        assert_eq!(nifs, ["C", "A", "B", "P"]);
    }
}
