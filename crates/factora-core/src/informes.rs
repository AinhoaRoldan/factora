//! Listados y estadísticas calculados sobre documentos (funciones puras).
//!
//! Cada informe devuelve datos tipados y sabe convertirse en un [`Informe`] genérico (tabla con
//! título y totales) que se imprime en PDF o se exporta a CSV sin código específico.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::dinero::{euros, formato_es, redondear};
use crate::documento::{Documento, Lado, TipoDocumento};

/// Tabla genérica imprimible o exportable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Informe {
    pub titulo: String,
    pub subtitulo: String,
    pub columnas: Vec<Columna>,
    pub filas: Vec<Vec<String>>,
    /// Fila de totales (misma longitud que `columnas`), si procede.
    pub totales: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Columna {
    pub titulo: String,
    /// Columna numérica: se alinea a la derecha.
    pub numerica: bool,
}

fn columnas(definicion: &[(&str, bool)]) -> Vec<Columna> {
    definicion.iter().map(|(t, n)| Columna { titulo: (*t).into(), numerica: *n }).collect()
}

impl Informe {
    /// CSV con separador `;` y coma decimal (lo que abre bien una hoja de cálculo en español).
    pub fn csv(&self) -> String {
        let campo = |s: &str| {
            if s.contains([';', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
        };
        let mut lineas = vec![self.columnas.iter().map(|c| campo(&c.titulo)).collect::<Vec<_>>().join(";")];
        let filas = self.filas.iter().chain(self.totales.iter());
        lineas.extend(filas.map(|f| f.iter().map(|c| campo(&c.replace(" €", ""))).collect::<Vec<_>>().join(";")));
        lineas.join("\r\n") + "\r\n"
    }
}

fn periodo(desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> String {
    let f = |d: NaiveDate| d.format("%d/%m/%Y").to_string();
    match (desde, hasta) {
        (Some(d), Some(h)) => format!("Del {} al {}", f(d), f(h)),
        (Some(d), None) => format!("Desde el {}", f(d)),
        (None, Some(h)) => format!("Hasta el {}", f(h)),
        (None, None) => "Todas las fechas".into(),
    }
}

/// Documentos que cuentan como ventas (facturas y tiques emitidos; las rectificativas restan).
pub fn ventas(documentos: &[Documento]) -> impl Iterator<Item = &Documento> {
    documentos.iter().filter(|d| d.computable() && matches!(d.datos.tipo, TipoDocumento::Factura | TipoDocumento::Tique))
}

// ---------------------------------------------------------------- Listado de documentos

pub fn listado_documentos(titulo: &str, documentos: &[Documento], desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Informe {
    let mut base = Decimal::ZERO;
    let mut total = Decimal::ZERO;
    let mut pendiente = Decimal::ZERO;
    let filas = documentos
        .iter()
        .map(|d| {
            base += d.totales.base_imponible;
            total += d.totales.total;
            pendiente += d.pendiente;
            vec![
                d.numero_visible(),
                d.datos.fecha.format("%d/%m/%Y").to_string(),
                d.datos.tercero.nombre.clone(),
                d.datos.tercero.nif.clone(),
                euros(d.totales.base_imponible),
                euros(d.totales.total),
                euros(d.pendiente),
            ]
        })
        .collect();
    Informe {
        titulo: titulo.into(),
        subtitulo: periodo(desde, hasta),
        columnas: columnas(&[("Número", false), ("Fecha", false), ("Tercero", false), ("NIF", false), ("Base", true), ("Total", true), ("Pendiente", true)]),
        filas,
        totales: Some(vec![format!("{} documentos", documentos.len()), String::new(), String::new(), String::new(), euros(base), euros(total), euros(pendiente)]),
    }
}

// ---------------------------------------------------------------- Ventas por forma de pago

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct VentaPorFormaPago {
    pub forma_pago: String,
    pub documentos: usize,
    pub total: Decimal,
}

pub fn ventas_por_forma_pago(documentos: &[Documento]) -> Vec<VentaPorFormaPago> {
    let mut grupos: BTreeMap<String, (usize, Decimal)> = BTreeMap::new();
    for d in ventas(documentos) {
        let nombre = d.datos.forma_pago.as_ref().map_or_else(|| "Contado".to_string(), |f| f.nombre.clone());
        let g = grupos.entry(nombre).or_default();
        g.0 += 1;
        g.1 += d.totales.total;
    }
    grupos.into_iter().map(|(forma_pago, (documentos, total))| VentaPorFormaPago { forma_pago, documentos, total }).collect()
}

pub fn informe_ventas_forma_pago(filas: &[VentaPorFormaPago], desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Informe {
    Informe {
        titulo: "Ventas por forma de pago".into(),
        subtitulo: periodo(desde, hasta),
        columnas: columnas(&[("Forma de pago", false), ("Documentos", true), ("Total", true)]),
        filas: filas.iter().map(|f| vec![f.forma_pago.clone(), f.documentos.to_string(), euros(f.total)]).collect(),
        totales: Some(vec![
            "Total".into(),
            filas.iter().map(|f| f.documentos).sum::<usize>().to_string(),
            euros(filas.iter().map(|f| f.total).sum()),
        ]),
    }
}

// ---------------------------------------------------------------- Plazos

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LineaPlazo {
    pub documento_id: i64,
    pub documento: String,
    pub tercero: String,
    pub numero: u32,
    pub vencimiento: NaiveDate,
    pub importe: Decimal,
    pub pagado: bool,
}

/// Plazos de documentos de un lado (cobros de ventas o pagos de compras) con vencimiento en el
/// periodo, en orden cronológico. `pagados`: `Some(true)` solo pagados, `Some(false)` pendientes.
pub fn plazos(documentos: &[Documento], lado: Lado, desde: Option<NaiveDate>, hasta: Option<NaiveDate>, pagados: Option<bool>) -> Vec<LineaPlazo> {
    let mut lineas: Vec<LineaPlazo> = documentos
        .iter()
        .filter(|d| d.computable() && d.datos.tipo.lado() == lado && !matches!(d.datos.tipo, TipoDocumento::Presupuesto | TipoDocumento::PedidoProveedor))
        // Un albarán ya facturado cobra a través de su factura.
        .filter(|d| !(d.datos.tipo == TipoDocumento::Albaran && d.destino.is_some()))
        .flat_map(|d| {
            d.datos.plazos.iter().map(move |p| LineaPlazo {
                documento_id: d.id,
                documento: format!("{} {}", d.datos.tipo.nombre(), d.numero_visible()),
                tercero: d.datos.tercero.nombre.clone(),
                numero: p.numero,
                vencimiento: p.vencimiento,
                importe: p.importe,
                pagado: p.pagado,
            })
        })
        .filter(|l| desde.is_none_or(|f| l.vencimiento >= f) && hasta.is_none_or(|f| l.vencimiento <= f))
        .filter(|l| pagados.is_none_or(|p| p == l.pagado))
        .collect();
    lineas.sort_by_key(|l| (l.vencimiento, l.documento_id, l.numero));
    lineas
}

pub fn informe_plazos(lineas: &[LineaPlazo], titulo: &str, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Informe {
    Informe {
        titulo: titulo.into(),
        subtitulo: periodo(desde, hasta),
        columnas: columnas(&[("Vencimiento", false), ("Documento", false), ("Tercero", false), ("Plazo", true), ("Importe", true), ("Estado", false)]),
        filas: lineas
            .iter()
            .map(|l| {
                vec![
                    l.vencimiento.format("%d/%m/%Y").to_string(),
                    l.documento.clone(),
                    l.tercero.clone(),
                    l.numero.to_string(),
                    euros(l.importe),
                    if l.pagado { "Pagado".into() } else { "Pendiente".into() },
                ]
            })
            .collect(),
        totales: Some(vec![
            format!("{} plazos", lineas.len()),
            String::new(),
            String::new(),
            String::new(),
            euros(lineas.iter().map(|l| l.importe).sum()),
            String::new(),
        ]),
    }
}

// ---------------------------------------------------------------- Consumos

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Consumo {
    /// Código y descripción del artículo, o nombre y NIF del cliente.
    pub clave: String,
    pub descripcion: String,
    pub unidades: Decimal,
    pub importe: Decimal,
}

/// Unidades e importe (base sin descuento general) vendidos por artículo (código; sin código, por descripción).
pub fn consumo_articulos(documentos: &[Documento]) -> Vec<Consumo> {
    let mut grupos: BTreeMap<String, Consumo> = BTreeMap::new();
    for d in ventas(documentos) {
        for (l, importe) in d.datos.lineas.iter().zip(&d.totales.importes_linea).filter(|(l, _)| !l.comentario) {
            let clave = if l.codigo.is_empty() { l.descripcion.clone() } else { l.codigo.clone() };
            let c = grupos.entry(clave.clone()).or_insert_with(|| Consumo {
                clave,
                descripcion: l.descripcion.clone(),
                unidades: Decimal::ZERO,
                importe: Decimal::ZERO,
            });
            c.unidades += l.cantidad;
            c.importe += *importe;
        }
    }
    ordenar_por_importe(grupos.into_values().collect())
}

/// Base imponible facturada por cliente.
pub fn consumo_clientes(documentos: &[Documento]) -> Vec<Consumo> {
    let mut grupos: BTreeMap<String, Consumo> = BTreeMap::new();
    for d in ventas(documentos) {
        let clave = if d.datos.tercero.nif.is_empty() { d.datos.tercero.nombre.clone() } else { d.datos.tercero.nif.clone() };
        let nombre = if d.datos.tercero.nombre.is_empty() { "Clientes de mostrador".into() } else { d.datos.tercero.nombre.clone() };
        let c = grupos.entry(clave.clone()).or_insert_with(|| Consumo { clave, descripcion: nombre, unidades: Decimal::ZERO, importe: Decimal::ZERO });
        c.unidades += Decimal::ONE;
        c.importe += d.totales.base_imponible;
    }
    ordenar_por_importe(grupos.into_values().collect())
}

/// Clientes que han comprado un artículo (por código), con unidades e importe.
pub fn consumidores_articulo(documentos: &[Documento], codigo: &str) -> Vec<Consumo> {
    let mut grupos: BTreeMap<String, Consumo> = BTreeMap::new();
    for d in ventas(documentos) {
        for (l, importe) in d.datos.lineas.iter().zip(&d.totales.importes_linea).filter(|(l, _)| !l.comentario && l.codigo == codigo) {
            let clave = d.datos.tercero.nif.clone();
            let c = grupos.entry(clave.clone()).or_insert_with(|| Consumo {
                clave,
                descripcion: d.datos.tercero.nombre.clone(),
                unidades: Decimal::ZERO,
                importe: Decimal::ZERO,
            });
            c.unidades += l.cantidad;
            c.importe += *importe;
        }
    }
    ordenar_por_importe(grupos.into_values().collect())
}

fn ordenar_por_importe(mut consumos: Vec<Consumo>) -> Vec<Consumo> {
    consumos.sort_by(|a, b| b.importe.cmp(&a.importe).then_with(|| a.clave.cmp(&b.clave)));
    consumos
}

pub fn informe_consumo(titulo: &str, cabecera: (&str, &str), consumos: &[Consumo], desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Informe {
    Informe {
        titulo: titulo.into(),
        subtitulo: periodo(desde, hasta),
        columnas: columnas(&[(cabecera.0, false), (cabecera.1, false), ("Unidades", true), ("Importe", true)]),
        filas: consumos
            .iter()
            .map(|c| vec![c.clave.clone(), c.descripcion.clone(), formato_es(c.unidades.normalize()), euros(c.importe)])
            .collect(),
        totales: Some(vec![
            "Total".into(),
            String::new(),
            formato_es(consumos.iter().map(|c| c.unidades).sum::<Decimal>().normalize()),
            euros(consumos.iter().map(|c| c.importe).sum()),
        ]),
    }
}

// ---------------------------------------------------------------- Beneficio

/// Coste unitario de un artículo (precio de compra), proporcionado por quien conoce los artículos.
pub trait CosteArticulos {
    fn coste(&self, codigo: &str) -> Option<Decimal>;
}

/// Coste medio de compra calculado con las líneas de los gastos (cuando no hay ficha de artículo).
pub struct CosteMedioCompras(BTreeMap<String, Decimal>);

impl CosteMedioCompras {
    pub fn de(documentos: &[Documento]) -> Self {
        let mut acumulado: BTreeMap<String, (Decimal, Decimal)> = BTreeMap::new();
        for d in documentos.iter().filter(|d| d.computable() && d.datos.tipo == TipoDocumento::Gasto) {
            for (l, importe) in d.datos.lineas.iter().zip(&d.totales.importes_linea).filter(|(l, _)| !l.comentario && !l.codigo.is_empty()) {
                let a = acumulado.entry(l.codigo.clone()).or_default();
                a.0 += l.cantidad;
                a.1 += *importe;
            }
        }
        Self(acumulado.into_iter().filter(|(_, (u, _))| !u.is_zero()).map(|(c, (u, i))| (c, i / u)).collect())
    }
}

impl CosteArticulos for CosteMedioCompras {
    fn coste(&self, codigo: &str) -> Option<Decimal> {
        self.0.get(codigo).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct BeneficioArticulo {
    pub codigo: String,
    pub descripcion: String,
    pub unidades: Decimal,
    pub ventas: Decimal,
    /// `None` si no se conoce el coste del artículo.
    pub coste: Option<Decimal>,
    pub beneficio: Option<Decimal>,
    /// Margen sobre ventas en %.
    pub margen: Option<Decimal>,
}

/// Beneficio por artículo: ventas menos coste de las unidades vendidas.
pub fn beneficio(documentos: &[Documento], costes: &dyn CosteArticulos) -> Vec<BeneficioArticulo> {
    consumo_articulos(documentos)
        .into_iter()
        .map(|c| {
            let coste = costes.coste(&c.clave).map(|u| redondear(u * c.unidades));
            let beneficio = coste.map(|coste| c.importe - coste);
            BeneficioArticulo {
                margen: beneficio.filter(|_| !c.importe.is_zero()).map(|b| redondear(b * Decimal::ONE_HUNDRED / c.importe)),
                codigo: c.clave,
                descripcion: c.descripcion,
                unidades: c.unidades,
                ventas: c.importe,
                coste,
                beneficio,
            }
        })
        .collect()
}

pub fn informe_beneficio(filas: &[BeneficioArticulo], desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Informe {
    let opcional = |v: Option<Decimal>| v.map(euros).unwrap_or_else(|| "—".into());
    Informe {
        titulo: "Cálculo del beneficio".into(),
        subtitulo: periodo(desde, hasta),
        columnas: columnas(&[("Código", false), ("Descripción", false), ("Unidades", true), ("Ventas", true), ("Coste", true), ("Beneficio", true), ("Margen", true)]),
        filas: filas
            .iter()
            .map(|f| {
                vec![
                    f.codigo.clone(),
                    f.descripcion.clone(),
                    formato_es(f.unidades.normalize()),
                    euros(f.ventas),
                    opcional(f.coste),
                    opcional(f.beneficio),
                    f.margen.map(|m| format!("{} %", formato_es(m))).unwrap_or_else(|| "—".into()),
                ]
            })
            .collect(),
        totales: Some(vec![
            "Total".into(),
            String::new(),
            String::new(),
            euros(filas.iter().map(|f| f.ventas).sum()),
            euros(filas.iter().filter_map(|f| f.coste).sum()),
            euros(filas.iter().filter_map(|f| f.beneficio).sum()),
            String::new(),
        ]),
    }
}

// ---------------------------------------------------------------- Liquidación de agentes

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LiquidacionAgente {
    pub agente_id: i64,
    pub documentos: usize,
    pub base: Decimal,
    pub comision: Decimal,
}

/// Comisión de cada agente: Σ base imponible × % de comisión de cada factura (las rectificativas
/// restan). Solo facturas: los tiques se liquidan a los vendedores ([`liquidacion_vendedores`]).
pub fn liquidacion_agentes(documentos: &[Documento]) -> Vec<LiquidacionAgente> {
    liquidar(ventas(documentos).filter(|d| d.datos.tipo == TipoDocumento::Factura), |d| d.datos.comision)
}

/// Incentivo de cada vendedor sobre sus ventas en mostrador: Σ base imponible × %.
/// En FactuCont el tique no guarda el porcentaje y se lee de la ficha al liquidar (un cambio de
/// porcentaje afecta a ventas pasadas). **Diferencia intencionada**: si el tique guarda un % (lo
/// propone la ficha al venderse) se usa ese; si no, el de la ficha (`incentivo`).
pub fn liquidacion_vendedores(documentos: &[Documento], incentivo: impl Fn(i64) -> Decimal) -> Vec<LiquidacionAgente> {
    liquidar(ventas(documentos).filter(|d| d.datos.tipo == TipoDocumento::Tique), |d| {
        if d.datos.comision.is_zero() { d.datos.agente_id.map(&incentivo).unwrap_or_default() } else { d.datos.comision }
    })
}

fn liquidar<'a>(documentos: impl Iterator<Item = &'a Documento>, porcentaje: impl Fn(&Documento) -> Decimal) -> Vec<LiquidacionAgente> {
    let mut grupos: BTreeMap<i64, LiquidacionAgente> = BTreeMap::new();
    for d in documentos {
        let Some(agente_id) = d.datos.agente_id else { continue };
        let l = grupos.entry(agente_id).or_insert(LiquidacionAgente { agente_id, documentos: 0, base: Decimal::ZERO, comision: Decimal::ZERO });
        l.documentos += 1;
        l.base += d.totales.base_imponible;
        l.comision += redondear(d.totales.base_imponible * porcentaje(d) / Decimal::ONE_HUNDRED);
    }
    grupos.into_values().collect()
}

/// Informe de una liquidación con el código y el nombre de cada agente (`agente` devuelve
/// ambos; un agente borrado aparece como «Agente {id}»).
pub fn informe_liquidacion(
    titulo: &str,
    filas: &[LiquidacionAgente],
    agente: impl Fn(i64) -> Option<(String, String)>,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
) -> Informe {
    Informe {
        titulo: titulo.into(),
        subtitulo: periodo(desde, hasta),
        columnas: columnas(&[("Código", false), ("Agente", false), ("Documentos", true), ("Base", true), ("Comisión", true)]),
        filas: filas
            .iter()
            .map(|f| {
                let (codigo, nombre) = agente(f.agente_id).unwrap_or_else(|| (String::new(), format!("Agente {}", f.agente_id)));
                vec![codigo, nombre, f.documentos.to_string(), euros(f.base), euros(f.comision)]
            })
            .collect(),
        totales: Some(vec![
            "Total".into(),
            String::new(),
            filas.iter().map(|f| f.documentos).sum::<usize>().to_string(),
            euros(filas.iter().map(|f| f.base).sum()),
            euros(filas.iter().map(|f| f.comision).sum()),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::{Condiciones, RecargoVigente, calcular};
    use crate::documento::{DatosDocumento, Estado, Linea, Tercero};
    use crate::plazos::{FormaPago, generar};

    fn fecha(d: u32, m: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn doc(id: i64, tipo: TipoDocumento, cliente: &str, lineas: Vec<(&str, Decimal, Decimal)>) -> Documento {
        let mut datos = DatosDocumento::nuevo(tipo, fecha(1, 3));
        datos.tercero = Tercero { nombre: cliente.into(), nif: format!("NIF-{cliente}"), ..Default::default() };
        datos.lineas = lineas
            .into_iter()
            .map(|(codigo, cantidad, precio)| Linea { codigo: codigo.into(), descripcion: format!("Artículo {codigo}"), cantidad, precio, iva: dec!(21), ..Default::default() })
            .collect();
        let totales = calcular(&datos.lineas_calculo(), &Condiciones::default(), &RecargoVigente);
        datos.plazos = generar(totales.total, datos.fecha, &FormaPago::a_meses("30/60", &[1, 2]));
        datos.forma_pago = Some(FormaPago::a_meses("30/60", &[1, 2]));
        Documento {
            id,
            ejercicio: 2026,
            numero: Some(id as u32),
            estado: Estado::Emitido,
            pendiente: totales.total,
            totales,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    fn muestra() -> Vec<Documento> {
        let mut tique = doc(3, TipoDocumento::Tique, "", vec![("A", dec!(1), dec!(10))]);
        tique.datos.forma_pago = None;
        tique.datos.plazos = generar(tique.totales.total, tique.datos.fecha, &FormaPago::contado());
        let mut anulada = doc(4, TipoDocumento::Factura, "Ana", vec![("A", dec!(100), dec!(10))]);
        anulada.estado = Estado::Anulado;
        vec![
            doc(1, TipoDocumento::Factura, "Ana", vec![("A", dec!(2), dec!(10)), ("B", dec!(1), dec!(5))]),
            doc(2, TipoDocumento::Factura, "Luis", vec![("A", dec!(3), dec!(10))]),
            tique,
            anulada,
            doc(5, TipoDocumento::Albaran, "Ana", vec![("A", dec!(50), dec!(10))]),
            doc(6, TipoDocumento::Gasto, "Proveedor", vec![("A", dec!(10), dec!(4)), ("A", dec!(10), dec!(6))]),
        ]
    }

    #[test]
    fn consumos_solo_de_ventas_computables() {
        let docs = muestra();
        let articulos = consumo_articulos(&docs);
        assert_eq!(articulos.iter().map(|c| (c.clave.as_str(), c.unidades, c.importe)).collect::<Vec<_>>(), [("A", dec!(6), dec!(60.00)), ("B", dec!(1), dec!(5.00))]);
        let clientes = consumo_clientes(&docs);
        assert_eq!(clientes.iter().map(|c| (c.descripcion.as_str(), c.importe)).collect::<Vec<_>>(), [("Luis", dec!(30.00)), ("Ana", dec!(25.00)), ("Clientes de mostrador", dec!(10.00))]);
        let de_a = consumidores_articulo(&docs, "A");
        assert_eq!(de_a.iter().map(|c| (c.descripcion.as_str(), c.unidades)).collect::<Vec<_>>(), [("Luis", dec!(3)), ("Ana", dec!(2)), ("", dec!(1))]);
    }

    #[test]
    fn beneficio_con_coste_medio_de_compras() {
        let docs = muestra();
        let costes = CosteMedioCompras::de(&docs);
        assert_eq!(costes.coste("A"), Some(dec!(5)));
        let filas = beneficio(&docs, &costes);
        assert_eq!((filas[0].coste, filas[0].beneficio, filas[0].margen), (Some(dec!(30.00)), Some(dec!(30.00)), Some(dec!(50.00))));
        assert_eq!((filas[1].coste, filas[1].beneficio), (None, None));
        assert_eq!(informe_beneficio(&filas, None, None).filas[1][4], "—");
    }

    #[test]
    fn ventas_por_forma_de_pago_y_plazos() {
        let docs = muestra();
        let formas = ventas_por_forma_pago(&docs);
        assert_eq!(formas.iter().map(|f| (f.forma_pago.as_str(), f.documentos)).collect::<Vec<_>>(), [("30/60", 2), ("Contado", 1)]);
        let cobros = plazos(&docs, Lado::Venta, None, None, Some(false));
        assert_eq!(cobros.len(), 2 + 2 + 2 + 1, "facturas, albarán sin facturar y tique; no la anulada");
        assert!(cobros.windows(2).all(|w| w[0].vencimiento <= w[1].vencimiento));
        assert_eq!(plazos(&docs, Lado::Compra, Some(fecha(1, 5)), None, None).len(), 1);
    }

    #[test]
    fn liquidacion_de_agentes() {
        let mut docs = muestra();
        docs[0].datos.agente_id = Some(7);
        docs[0].datos.comision = dec!(10);
        docs[1].datos.agente_id = Some(7);
        docs[1].datos.comision = dec!(5);
        docs[2].datos.agente_id = Some(7);
        let l = liquidacion_agentes(&docs);
        assert_eq!((l[0].agente_id, l[0].documentos, l[0].base, l[0].comision), (7, 2, dec!(55.00), dec!(4.00)), "sin el tique");
        let informe = informe_liquidacion("Liquidación de agentes", &l, |id| (id == 7).then(|| ("001".into(), "Ana".into())), None, None);
        assert_eq!(informe.filas[0], ["001", "Ana", "2", "55,00 €", "4,00 €"]);
        assert_eq!(informe_liquidacion("x", &l, |_| None, None, None).filas[0][1], "Agente 7");
    }

    #[test]
    fn liquidacion_de_vendedores_sobre_tiques() {
        let mut docs = muestra();
        docs[2].datos.agente_id = Some(3);
        docs[0].datos.agente_id = Some(3);
        let l = liquidacion_vendedores(&docs, |id| if id == 3 { dec!(10) } else { dec!(0) });
        assert_eq!((l[0].documentos, l[0].base, l[0].comision), (1, dec!(10.00), dec!(1.00)), "solo el tique, al % de la ficha");
        docs[2].datos.comision = dec!(20);
        assert_eq!(liquidacion_vendedores(&docs, |_| dec!(10))[0].comision, dec!(2.00), "el % guardado en el tique manda");
    }

    #[test]
    fn informe_en_csv_espanol() {
        let docs = muestra();
        let informe = listado_documentos("Facturas", &docs[..2], Some(fecha(1, 1)), Some(fecha(31, 3)));
        assert_eq!(informe.subtitulo, "Del 01/01/2026 al 31/03/2026");
        let csv = informe.csv();
        let lineas: Vec<_> = csv.lines().collect();
        assert_eq!(lineas[0], "Número;Fecha;Tercero;NIF;Base;Total;Pendiente");
        assert_eq!(lineas[1], "2600001;01/03/2026;Ana;NIF-Ana;25,00;30,25;30,25");
        assert_eq!(lineas[3], "2 documentos;;;;55,00;66,55;66,55");
    }
}
