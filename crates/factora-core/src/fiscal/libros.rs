//! Libros registro de facturas emitidas y recibidas, y «libros para el contable».

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::csv::{self, Csv};
use crate::documento::TipoDocumento;
use super::periodo::PeriodoFiscal;
use super::registro::{Apunte, Libro, TotalTipo, por_tipo};

/// Sumas de un libro.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SumasLibro {
    pub documentos: usize,
    pub base_imponible: Decimal,
    pub cuota_iva: Decimal,
    pub cuota_recargo: Decimal,
    pub retencion: Decimal,
    pub total: Decimal,
}

impl SumasLibro {
    pub fn de<'a>(apuntes: impl IntoIterator<Item = &'a Apunte>) -> Self {
        apuntes.into_iter().fold(Self::default(), |mut s, a| {
            s.documentos += 1;
            s.base_imponible += a.base_imponible;
            s.cuota_iva += a.cuota_iva;
            s.cuota_recargo += a.cuota_recargo;
            s.retencion += a.retencion;
            s.total += a.total;
            s
        })
    }
}

/// Libro registro de un periodo: un apunte por documento, con su desglose por tipo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LibroRegistro {
    pub libro: Libro,
    pub periodo: PeriodoFiscal,
    pub apuntes: Vec<Apunte>,
    /// Totales por tipo de IVA y recargo.
    pub por_tipo: Vec<TotalTipo>,
    pub sumas: SumasLibro,
    /// Recibidas: suma de los gastos no deducibles (se listan pero no influyen en IVA ni IRPF).
    pub no_deducible: Decimal,
}

impl LibroRegistro {
    /// Libro a partir de los apuntes ya filtrados por periodo y libro.
    pub fn new(libro: Libro, periodo: PeriodoFiscal, apuntes: Vec<Apunte>) -> Self {
        let no_deducible = apuntes.iter().filter(|a| !a.deducible && libro == Libro::Recibidas).map(|a| a.total).sum();
        Self { libro, periodo, por_tipo: por_tipo(&apuntes), sumas: SumasLibro::de(&apuntes), apuntes, no_deducible }
    }

    /// Exportación con una fila por documento y tipo de IVA (como los libros registro de la AEAT):
    /// retención y total solo en la primera fila de cada documento, para que las columnas sumen.
    pub fn csv(&self, epigrafes: &[String]) -> Csv {
        let recibidas = self.libro == Libro::Recibidas;
        let mut cabecera = vec!["Fecha expedición", "Fecha operación", "Serie", "Número"];
        if recibidas {
            cabecera.extend(["Nº factura proveedor", "NIF proveedor", "Nombre proveedor", "Epígrafe", "Deducible"]);
        } else {
            cabecera.extend(["Tipo", "NIF destinatario", "Nombre destinatario"]);
        }
        cabecera.extend(["Base imponible", "Tipo IVA", "Cuota IVA", "Tipo RE", "Cuota RE", "Tipo retención", "Retención", "Total"]);
        let mut fichero = Csv::new(cabecera);
        for a in &self.apuntes {
            for (i, g) in a.grupos.iter().enumerate() {
                let mut fila = vec![csv::fecha(a.fecha), csv::fecha_opcional(a.fecha_operacion), a.serie.clone(), a.numero_visible.clone()];
                if recibidas {
                    let epigrafe = a.epigrafe.and_then(|e| epigrafes.get(e)).cloned().unwrap_or_default();
                    fila.extend([
                        a.referencia_externa.clone(),
                        a.nif.clone(),
                        a.tercero.clone(),
                        epigrafe,
                        if a.deducible { "Sí" } else { "No" }.into(),
                    ]);
                } else {
                    let tipo = match (a.rectificativa, a.tipo) {
                        (true, _) => "Rectificativa",
                        (false, TipoDocumento::Tique) => "Simplificada",
                        _ => "Factura",
                    };
                    fila.extend([tipo.into(), a.nif.clone(), a.tercero.clone()]);
                }
                let primera = i == 0;
                fila.extend([
                    csv::importe(g.base),
                    csv::porcentaje(g.iva),
                    csv::importe(g.cuota_iva),
                    csv::porcentaje(g.recargo),
                    csv::importe(g.cuota_recargo),
                    if primera { csv::porcentaje(a.tipo_retencion) } else { String::new() },
                    if primera { csv::importe(a.retencion) } else { String::new() },
                    if primera { csv::importe(a.total) } else { String::new() },
                ]);
                fichero.fila(fila);
            }
        }
        fichero
    }
}

/// «Libros para el contable»: una fila por documento y una columna por cada % de IVA, de recargo
/// y de retención que aparezca (columnas dinámicas, como FactuCont), con fila de totales.
pub fn libro_contable(apuntes: &[Apunte]) -> Csv {
    let mut ivas: Vec<Decimal> = apuntes.iter().flat_map(|a| a.grupos.iter().map(|g| g.iva)).collect();
    let mut recargos: Vec<Decimal> =
        apuntes.iter().flat_map(|a| a.grupos.iter().filter(|g| !g.recargo.is_zero()).map(|g| g.recargo)).collect();
    let mut retenciones: Vec<Decimal> = apuntes.iter().filter(|a| !a.retencion.is_zero()).map(|a| a.tipo_retencion).collect();
    for lista in [&mut ivas, &mut recargos, &mut retenciones] {
        lista.sort_by(|a, b| b.cmp(a));
        lista.dedup();
    }
    let pct = |d: &Decimal| csv::porcentaje(*d);
    let mut cabecera = vec!["Número".to_string(), "Fecha".into(), "Código titular".into(), "NIF".into(), "Nombre".into()];
    for iva in &ivas {
        cabecera.push(format!("Base IVA {} %", pct(iva)));
        cabecera.push(format!("Cuota IVA {} %", pct(iva)));
    }
    cabecera.extend(recargos.iter().map(|r| format!("Cuota RE {} %", pct(r))));
    cabecera.extend(retenciones.iter().map(|r| format!("Retención {} %", pct(r))));
    cabecera.push("Total".into());

    let columnas = cabecera.len() - 5;
    let mut sumas = vec![Decimal::ZERO; columnas];
    let mut fichero = Csv::new(cabecera);
    for a in apuntes {
        let mut valores = vec![Decimal::ZERO; columnas];
        for g in &a.grupos {
            let i = ivas.iter().position(|t| *t == g.iva).expect("tipo listado");
            valores[2 * i] += g.base;
            valores[2 * i + 1] += g.cuota_iva;
            if let Some(j) = recargos.iter().position(|r| *r == g.recargo) {
                valores[2 * ivas.len() + j] += g.cuota_recargo;
            }
        }
        if let Some(k) = retenciones.iter().position(|r| *r == a.tipo_retencion && !a.retencion.is_zero()) {
            valores[2 * ivas.len() + recargos.len() + k] += a.retencion;
        }
        valores[columnas - 1] = a.total;
        sumas.iter_mut().zip(&valores).for_each(|(s, v)| *s += v);
        let mut fila = vec![
            a.numero_visible.clone(),
            csv::fecha(a.fecha),
            a.tercero_id.map(|i| i.to_string()).unwrap_or_default(),
            a.nif.clone(),
            a.tercero.clone(),
        ];
        fila.extend(valores.into_iter().map(csv::importe));
        fichero.fila(fila);
    }
    let mut total = vec!["TOTAL".to_string(), String::new(), String::new(), String::new(), String::new()];
    total.extend(sumas.into_iter().map(csv::importe));
    fichero.fila(total);
    fichero
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::Condiciones;
    use crate::fiscal::periodo::Periodo;
    use crate::fiscal::registro::apuntes;
    use crate::fiscal::registro::pruebas::*;

    fn emitidas() -> Vec<Apunte> {
        let ret = Condiciones { retencion: dec!(15), ..Default::default() };
        apuntes(&[
            doc(1, TipoDocumento::Factura, fecha(1, 10), "B1", &[(100, 21), (50, 10)], Condiciones::default()),
            doc(2, TipoDocumento::Factura, fecha(2, 10), "B2", &[(1000, 21)], ret),
        ])
    }

    #[test]
    fn sumas_del_libro() {
        let libro = LibroRegistro::new(Libro::Emitidas, PeriodoFiscal::new(2026, Periodo::T1), emitidas());
        assert_eq!(libro.sumas.documentos, 2);
        assert_eq!(libro.sumas.base_imponible, dec!(1150.00));
        assert_eq!(libro.sumas.cuota_iva, dec!(236.00));
        assert_eq!(libro.sumas.retencion, dec!(150.00));
        assert_eq!(libro.sumas.total, dec!(1236.00));
        assert_eq!(libro.por_tipo.len(), 2);
    }

    #[test]
    fn csv_una_fila_por_tipo_con_total_en_la_primera() {
        let libro = LibroRegistro::new(Libro::Emitidas, PeriodoFiscal::new(2026, Periodo::T1), emitidas());
        let texto = libro.csv(&[]).a_texto();
        let lineas: Vec<_> = texto.trim_start_matches(csv::BOM).lines().collect();
        assert_eq!(lineas.len(), 4);
        assert!(lineas[0].starts_with("Fecha expedición;Fecha operación;Serie;Número;Tipo;NIF destinatario"));
        assert_eq!(lineas[1], "10/01/2026;;;2600001;Factura;B1;Tercero B1;100,00;21;21,00;0;0,00;0;0,00;176,00");
        assert_eq!(lineas[2], "10/01/2026;;;2600001;Factura;B1;Tercero B1;50,00;10;5,00;0;0,00;;;");
        assert_eq!(lineas[3], "10/02/2026;;;2600002;Factura;B2;Tercero B2;1000,00;21;210,00;0;0,00;15;150,00;1060,00");
    }

    #[test]
    fn libro_contable_con_columnas_dinamicas_y_totales() {
        let texto = libro_contable(&emitidas()).a_texto();
        let lineas: Vec<_> = texto.trim_start_matches(csv::BOM).lines().collect();
        assert_eq!(
            lineas[0],
            "Número;Fecha;Código titular;NIF;Nombre;Base IVA 21 %;Cuota IVA 21 %;Base IVA 10 %;Cuota IVA 10 %;Retención 15 %;Total"
        );
        assert_eq!(lineas[1], "2600001;10/01/2026;1;B1;Tercero B1;100,00;21,00;50,00;5,00;0,00;176,00");
        assert_eq!(lineas[3], "TOTAL;;;;;1100,00;231,00;50,00;5,00;150,00;1236,00");
    }
}
