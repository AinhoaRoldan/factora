//! Apuntes fiscales: la vista de un documento que usan libros y modelos.
//!
//! Reglas de cómputo (ver `docs/spec/07-fiscal.md`, «Reglas fijadas en Factora»):
//! - Computan las facturas y tiques emitidos (libro de emitidas) y los gastos (recibidas).
//!   Borradores y anulados no computan.
//! - Las rectificativas computan con su signo (bases negativas) en el periodo de su fecha.
//! - Un tique ya facturado (con destino) no computa: lo hace la factura que lo incluye
//!   (evita el doble cómputo que la ayuda de FactuCont deja abierto).
//! - El periodo se asigna por la fecha de expedición (`fecha`), como FactuCont.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::calculo::GrupoIva;
use crate::documento::{Documento, Estado, TipoDocumento};

/// Libro registro al que pertenece un documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Libro {
    /// Facturas emitidas y facturas simplificadas (tiques).
    Emitidas,
    /// Facturas recibidas (gastos).
    Recibidas,
}

impl Libro {
    pub fn tipos(self) -> &'static [TipoDocumento] {
        match self {
            Self::Emitidas => &[TipoDocumento::Factura, TipoDocumento::Tique],
            Self::Recibidas => &[TipoDocumento::Gasto],
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Emitidas => "facturas emitidas",
            Self::Recibidas => "facturas recibidas",
        }
    }
}

/// Un documento tal como entra en libros y modelos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Apunte {
    pub documento_id: i64,
    pub tipo: TipoDocumento,
    pub fecha: NaiveDate,
    pub fecha_operacion: Option<NaiveDate>,
    pub serie: String,
    pub numero: Option<u32>,
    pub numero_visible: String,
    /// Gastos: número de la factura del proveedor.
    pub referencia_externa: String,
    pub tercero_id: Option<i64>,
    pub tercero: String,
    pub nif: String,
    /// Código postal y país del tercero (domicilio para los modelos informativos).
    #[serde(default)]
    pub codigo_postal: String,
    #[serde(default)]
    pub pais: String,
    pub epigrafe: Option<usize>,
    pub deducible: bool,
    /// Factura rectificativa (sus importes restan).
    pub rectificativa: bool,
    pub grupos: Vec<GrupoIva>,
    pub base_imponible: Decimal,
    pub cuota_iva: Decimal,
    pub cuota_recargo: Decimal,
    /// % de retención del documento.
    pub tipo_retencion: Decimal,
    pub retencion: Decimal,
    pub total: Decimal,
}

/// El documento computa en libros y modelos.
pub fn computable(d: &Documento) -> bool {
    d.estado == Estado::Emitido
        && matches!(d.datos.tipo, TipoDocumento::Factura | TipoDocumento::Tique | TipoDocumento::Gasto)
        && !(d.datos.tipo == TipoDocumento::Tique && d.destino.is_some())
}

impl Apunte {
    /// Apunte de un documento computable; `None` si no computa.
    pub fn de(d: &Documento) -> Option<Self> {
        computable(d).then(|| Self {
            documento_id: d.id,
            tipo: d.datos.tipo,
            fecha: d.datos.fecha,
            fecha_operacion: d.datos.fecha_operacion,
            serie: d.datos.serie.clone(),
            numero: d.numero,
            numero_visible: d.numero_visible(),
            referencia_externa: d.datos.referencia_externa.clone(),
            tercero_id: d.datos.tercero.id,
            tercero: d.datos.tercero.nombre.clone(),
            nif: d.datos.tercero.nif.clone(),
            codigo_postal: d.datos.tercero.codigo_postal.clone(),
            pais: d.datos.tercero.pais.clone(),
            epigrafe: d.datos.epigrafe,
            deducible: d.datos.deducible,
            rectificativa: d.rectifica.is_some(),
            grupos: d.totales.grupos.clone(),
            base_imponible: d.totales.base_imponible,
            cuota_iva: d.totales.cuota_iva,
            cuota_recargo: d.totales.cuota_recargo,
            tipo_retencion: d.datos.condiciones.retencion,
            retencion: d.totales.retencion,
            total: d.totales.total,
        })
    }

    /// Importe total de la operación con impuestos y sin restar la retención (el del modelo 347).
    pub fn importe_operacion(&self) -> Decimal {
        self.total + self.retencion
    }

    pub fn libro(&self) -> Libro {
        if self.tipo == TipoDocumento::Gasto { Libro::Recibidas } else { Libro::Emitidas }
    }
}

/// Apuntes computables de una lista de documentos, ordenados por fecha y número.
pub fn apuntes(documentos: &[Documento]) -> Vec<Apunte> {
    let mut apuntes: Vec<_> = documentos.iter().filter_map(Apunte::de).collect();
    apuntes.sort_by(|a, b| (a.fecha, &a.serie, a.numero, a.documento_id).cmp(&(b.fecha, &b.serie, b.numero, b.documento_id)));
    apuntes
}

/// Bases y cuotas acumuladas de un tipo de IVA y recargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct TotalTipo {
    pub iva: Decimal,
    pub base: Decimal,
    pub cuota_iva: Decimal,
    pub recargo: Decimal,
    pub cuota_recargo: Decimal,
}

/// Suma los grupos de IVA de varios apuntes por (tipo de IVA, tipo de recargo), de mayor a menor tipo.
pub fn por_tipo<'a>(apuntes: impl IntoIterator<Item = &'a Apunte>) -> Vec<TotalTipo> {
    let mut totales: Vec<TotalTipo> = Vec::new();
    for g in apuntes.into_iter().flat_map(|a| &a.grupos) {
        match totales.iter_mut().find(|t| t.iva == g.iva && t.recargo == g.recargo) {
            Some(t) => {
                t.base += g.base;
                t.cuota_iva += g.cuota_iva;
                t.cuota_recargo += g.cuota_recargo;
            }
            None => totales.push(TotalTipo {
                iva: g.iva,
                base: g.base,
                cuota_iva: g.cuota_iva,
                recargo: g.recargo,
                cuota_recargo: g.cuota_recargo,
            }),
        }
    }
    totales.sort_by(|a, b| (b.iva, b.recargo).cmp(&(a.iva, a.recargo)));
    totales
}

/// Base y cuota de un tipo (líneas de los modelos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct BaseCuota {
    /// Tipo en %; cero en las sumas que mezclan tipos.
    pub tipo: Decimal,
    pub base: Decimal,
    pub cuota: Decimal,
}

impl BaseCuota {
    pub fn cero() -> Self {
        Self { tipo: Decimal::ZERO, base: Decimal::ZERO, cuota: Decimal::ZERO }
    }

    pub fn sumar(&mut self, base: Decimal, cuota: Decimal) {
        self.base += base;
        self.cuota += cuota;
    }
}

/// Acumula importes por tipo, de mayor a menor.
pub fn acumular(lineas: &mut Vec<BaseCuota>, tipo: Decimal, base: Decimal, cuota: Decimal) {
    match lineas.iter_mut().find(|l| l.tipo == tipo) {
        Some(l) => l.sumar(base, cuota),
        None => {
            lineas.push(BaseCuota { tipo, base, cuota });
            lineas.sort_by(|a, b| b.tipo.cmp(&a.tipo));
        }
    }
}

#[cfg(test)]
pub(crate) mod pruebas {
    use chrono::NaiveDate;
    use rust_decimal::Decimal;

    use crate::calculo::{Condiciones, RecargoVigente, calcular};
    use crate::documento::{DatosDocumento, Documento, Estado, Linea, Tercero, TipoDocumento};

    pub fn fecha(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    /// Documento emitido con una línea por (precio, IVA %).
    pub fn doc(id: i64, tipo: TipoDocumento, f: NaiveDate, nif: &str, lineas: &[(i64, i64)], condiciones: Condiciones) -> Documento {
        let mut datos = DatosDocumento::nuevo(tipo, f);
        datos.tercero = Tercero { id: Some(id), nombre: format!("Tercero {nif}"), nif: nif.into(), ..Default::default() };
        datos.condiciones = condiciones;
        datos.lineas = lineas
            .iter()
            .map(|(precio, iva)| Linea {
                descripcion: "x".into(),
                precio: Decimal::from(*precio),
                iva: Decimal::from(*iva),
                ..Default::default()
            })
            .collect();
        let totales = calcular(&datos.lineas_calculo(), &datos.condiciones, &RecargoVigente);
        Documento {
            id,
            ejercicio: 2026,
            numero: Some(id as u32),
            estado: Estado::Emitido,
            pendiente: Decimal::ZERO,
            totales,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::pruebas::*;
    use super::*;
    use crate::calculo::Condiciones;

    #[test]
    fn solo_computan_los_emitidos_y_los_tiques_sin_facturar() {
        let f = doc(1, TipoDocumento::Factura, fecha(1, 10), "A", &[(100, 21)], Condiciones::default());
        let mut anulada = f.clone();
        anulada.estado = Estado::Anulado;
        let mut borrador = f.clone();
        borrador.estado = Estado::Borrador;
        let mut tique_facturado = doc(2, TipoDocumento::Tique, fecha(1, 10), "", &[(10, 21)], Condiciones::default());
        tique_facturado.destino = Some(9);
        let albaran = doc(3, TipoDocumento::Albaran, fecha(1, 10), "A", &[(10, 21)], Condiciones::default());
        assert!(computable(&f));
        assert!(!computable(&anulada) && !computable(&borrador) && !computable(&tique_facturado) && !computable(&albaran));
        assert_eq!(apuntes(&[f, anulada, borrador, tique_facturado, albaran]).len(), 1);
    }

    #[test]
    fn suma_por_tipo_de_iva_y_recargo() {
        let re = Condiciones { recargo_equivalencia: true, ..Default::default() };
        let docs = [
            doc(1, TipoDocumento::Factura, fecha(1, 10), "A", &[(100, 21), (50, 10)], Condiciones::default()),
            doc(2, TipoDocumento::Factura, fecha(1, 11), "B", &[(200, 21)], re),
            doc(3, TipoDocumento::Factura, fecha(1, 12), "A", &[(-40, 21)], Condiciones::default()),
        ];
        let totales = por_tipo(&apuntes(&docs));
        let resumen: Vec<_> = totales.iter().map(|t| (t.iva, t.recargo, t.base, t.cuota_iva, t.cuota_recargo)).collect();
        assert_eq!(
            resumen,
            [
                (dec!(21), dec!(5.2), dec!(200.00), dec!(42.00), dec!(10.40)),
                (dec!(21), dec!(0), dec!(60.00), dec!(12.60), dec!(0.00)),
                (dec!(10), dec!(0), dec!(50.00), dec!(5.00), dec!(0.00)),
            ]
        );
    }
}
