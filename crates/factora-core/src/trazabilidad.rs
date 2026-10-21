//! Trazabilidad: lotes y caducidades por artículo, existencias por lote, caducidad de lotes y
//! «trazar un lote» (de qué proveedor entró y a qué clientes salió).
//!
//! Diferencias intencionadas con FactuCont:
//! - Las existencias de un lote no se guardan: son sus iniciales (lotes dados de alta a mano,
//!   p. ej. por un fabricante) más los movimientos de las líneas con ese lote. Así un lote «se
//!   crea» en el artículo en cuanto una compra le da entrada, sin reestructurar nada.
//! - La caducidad de un lote es la de su alta manual o, si no la tiene, la de la última compra.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::articulo::Articulo;
use crate::documento::{Documento, Lado, TipoDocumento};
use crate::validacion::{ErroresValidacion, Validador};
use crate::dinero::formato_es;
use crate::informes::Informe;
use crate::variantes::{columnas, movimientos};

/// Longitud máxima de un lote (FactuCont: `LOTE C10`).
pub const LONGITUD_LOTE: usize = 10;
/// Lote propuesto cuando el artículo aún no tiene ninguno.
pub const LOTE_INICIAL: &str = "AA-0000";
/// Lote provisional de los pedidos pendientes de recibir.
pub const LOTE_PENDIENTE: &str = "***PDTE";

/// Lote dado de alta a mano en el artículo.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LoteDefinido {
    pub articulo_id: i64,
    pub lote: String,
    pub caducidad: Option<NaiveDate>,
    /// Existencias de partida del lote (se suman a las del artículo).
    pub existencias_iniciales: Decimal,
}

/// Comprueba el formato de un lote: letras, dígitos, espacio, `/` y `-`, hasta 10 caracteres.
pub fn comprobar_lote(lote: &str) -> Result<(), String> {
    if lote.trim().is_empty() {
        return Err("el lote es obligatorio".into());
    }
    if lote.chars().count() > LONGITUD_LOTE {
        return Err(format!("el lote «{lote}» tiene más de 10 caracteres"));
    }
    if lote == LOTE_PENDIENTE {
        return Ok(());
    }
    if !lote.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '/' | '-')) {
        return Err(format!("el lote «{lote}» solo admite letras, números, espacio, / y -"));
    }
    Ok(())
}

impl LoteDefinido {
    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        self.lote = self.lote.trim().to_uppercase();
        let mut v = Validador::default();
        if let Err(e) = comprobar_lote(&self.lote) {
            v.error("lote", e);
        }
        v.exigir(self.lote != LOTE_PENDIENTE, "lote", "***PDTE es el lote provisional de los pedidos");
        v.exigir(self.existencias_iniciales >= Decimal::ZERO, "existencias_iniciales", "no puede ser negativo");
        v.resultado(self)
    }
}

/// Lote siguiente al mayor de los existentes: incrementa la parte final de dígitos con acarreo
/// en las letras anteriores (`AA-0000` → `AA-0001`; `AA-9999` → `AB-0000`).
pub fn siguiente_lote<'a>(existentes: impl IntoIterator<Item = &'a str>) -> String {
    let Some(mayor) = existentes.into_iter().filter(|l| *l != LOTE_PENDIENTE && !l.is_empty()).max() else {
        return LOTE_INICIAL.into();
    };
    let mut caracteres: Vec<char> = mayor.chars().collect();
    for c in caracteres.iter_mut().rev() {
        match c {
            '0'..='8' | 'A'..='Y' | 'a'..='y' => {
                *c = char::from(*c as u8 + 1);
                return caracteres.into_iter().collect();
            }
            '9' => *c = '0',
            'Z' => *c = 'A',
            'z' => *c = 'a',
            _ => {}
        }
    }
    // Todo desbordó (p. ej. ZZ-9999): se antepone un dígito si cabe.
    let siguiente: String = std::iter::once('1').chain(caracteres).collect();
    if siguiente.chars().count() <= LONGITUD_LOTE { siguiente } else { LOTE_INICIAL.into() }
}

/// Situación de un lote respecto a su caducidad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum EstadoLote {
    Vigente,
    /// Caducado con existencias (anomalía: FactuCont lo muestra en rojo).
    Caducado,
    /// Caducado sin existencias (FactuCont lo muestra en azul y propone borrarlo).
    Obsoleto,
}

/// Existencias de un lote de un artículo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ExistenciaLote {
    pub articulo_id: i64,
    pub codigo: String,
    pub descripcion: String,
    pub familia: String,
    pub lote: String,
    pub caducidad: Option<NaiveDate>,
    pub iniciales: Decimal,
    pub entradas: Decimal,
    pub salidas: Decimal,
    pub existencias: Decimal,
    pub estado: EstadoLote,
    /// Dado de alta a mano (se puede modificar o borrar); si no, procede de los documentos.
    pub definido: bool,
}

#[derive(Default)]
struct Acumulado {
    lote: String,
    caducidad: Option<NaiveDate>,
    fecha_caducidad: Option<NaiveDate>,
    iniciales: Decimal,
    entradas: Decimal,
    salidas: Decimal,
    definido: bool,
}

/// Existencias por lote de los artículos (todos los lotes conocidos: dados de alta o con
/// movimientos), ordenados por artículo y lote. `hoy` decide si un lote está caducado.
pub fn existencias_lotes(articulos: &[Articulo], definidos: &[LoteDefinido], documentos: &[Documento], hoy: NaiveDate) -> Vec<ExistenciaLote> {
    let mut lotes: BTreeMap<(i64, String), Acumulado> = BTreeMap::new();
    for d in definidos {
        let a = lotes.entry((d.articulo_id, d.lote.to_uppercase())).or_default();
        a.lote = d.lote.clone();
        a.caducidad = d.caducidad;
        a.iniciales += d.existencias_iniciales;
        a.definido = true;
    }
    for m in movimientos(documentos).into_iter().filter(|m| !m.lote.is_empty() && m.lote != LOTE_PENDIENTE) {
        let a = lotes.entry((m.articulo_id, m.lote.to_uppercase())).or_default();
        if a.lote.is_empty() {
            a.lote = m.lote.to_string();
        }
        if m.cantidad >= Decimal::ZERO {
            a.entradas += m.cantidad;
            // La caducidad la fija la compra más reciente que la indica.
            if m.caducidad.is_some() && a.fecha_caducidad.is_none_or(|f| m.documento.datos.fecha >= f) {
                a.fecha_caducidad = Some(m.documento.datos.fecha);
                if !a.definido || a.caducidad.is_none() {
                    a.caducidad = m.caducidad;
                }
            }
        } else {
            a.salidas -= m.cantidad;
        }
    }
    lotes
        .into_iter()
        .filter_map(|((articulo_id, _), a)| {
            let articulo = articulos.iter().find(|x| x.id == articulo_id)?;
            let existencias = a.iniciales + a.entradas - a.salidas;
            let estado = match a.caducidad {
                Some(c) if c < hoy && existencias > Decimal::ZERO => EstadoLote::Caducado,
                Some(c) if c < hoy => EstadoLote::Obsoleto,
                _ => EstadoLote::Vigente,
            };
            Some(ExistenciaLote {
                articulo_id,
                codigo: articulo.datos.codigo.clone(),
                descripcion: articulo.datos.descripcion.clone(),
                familia: articulo.datos.familia.clone(),
                lote: a.lote,
                caducidad: a.caducidad,
                iniciales: a.iniciales,
                entradas: a.entradas,
                salidas: a.salidas,
                existencias,
                estado,
                definido: a.definido,
            })
        })
        .collect()
}

/// Lotes con existencias que caducan en `hasta` o antes (incluidos los ya caducados),
/// ordenados por caducidad. Se ignoran los lotes sin existencias o sin caducidad.
pub fn caducan_antes(lotes: Vec<ExistenciaLote>, hasta: NaiveDate) -> Vec<ExistenciaLote> {
    let mut filas: Vec<_> =
        lotes.into_iter().filter(|l| l.existencias > Decimal::ZERO && l.caducidad.is_some_and(|c| c <= hasta)).collect();
    filas.sort_by(|a, b| (a.caducidad, &a.codigo, &a.lote).cmp(&(b.caducidad, &b.codigo, &b.lote)));
    filas
}

/// Lotes con existencias para elegir en una venta, por orden FEFO (primero el que caduca antes):
/// los vigentes por caducidad (los que no caducan, al final) y después los ya caducados, que se
/// muestran para poder darles salida pero no deberían venderse.
pub fn disponibles_fefo(lotes: Vec<ExistenciaLote>) -> Vec<ExistenciaLote> {
    let mut filas: Vec<_> = lotes.into_iter().filter(|l| l.existencias > Decimal::ZERO).collect();
    filas.sort_by(|a, b| {
        let clave = |l: &ExistenciaLote| (l.estado == EstadoLote::Caducado, l.caducidad.is_none(), l.caducidad, l.lote.to_uppercase());
        clave(a).cmp(&clave(b))
    });
    filas
}

/// Un movimiento de un lote: el documento, su titular y la cantidad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct MovimientoLote {
    pub documento_id: i64,
    pub tipo: TipoDocumento,
    pub numero: String,
    pub fecha: NaiveDate,
    /// Compra (entrada, de un proveedor) o venta (salida, a un cliente).
    pub lado: Lado,
    pub tercero_id: Option<i64>,
    pub tercero: String,
    pub nif: String,
    /// Positiva = entrada; negativa = salida.
    pub cantidad: Decimal,
}

/// Resultado de trazar un lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct TrazaLote {
    pub articulo_id: Option<i64>,
    pub codigo: String,
    pub descripcion: String,
    pub lote: String,
    pub caducidad: Option<NaiveDate>,
    pub entradas: Decimal,
    pub salidas: Decimal,
    pub movimientos: Vec<MovimientoLote>,
}

/// Todos los movimientos del lote de un artículo (por id o, si la línea no tiene id, por código),
/// en orden de fecha.
pub fn trazar(articulo: Option<&Articulo>, codigo: &str, lote: &str, documentos: &[Documento]) -> TrazaLote {
    let es_del_articulo = |articulo_id: Option<i64>, codigo_linea: &str| match (articulo, articulo_id) {
        (Some(a), Some(id)) => a.id == id,
        _ => codigo_linea.eq_ignore_ascii_case(codigo.trim()),
    };
    let mut traza = TrazaLote {
        articulo_id: articulo.map(|a| a.id),
        codigo: articulo.map_or_else(|| codigo.trim().to_string(), |a| a.datos.codigo.clone()),
        descripcion: articulo.map(|a| a.datos.descripcion.clone()).unwrap_or_default(),
        lote: lote.trim().to_string(),
        caducidad: None,
        entradas: Decimal::ZERO,
        salidas: Decimal::ZERO,
        movimientos: Vec::new(),
    };
    for d in documentos {
        let signo = Decimal::from(d.signo_stock());
        if signo.is_zero() {
            continue;
        }
        for l in d.datos.lineas.iter().filter(|l| l.mueve_stock && !l.comentario && l.lote.eq_ignore_ascii_case(lote.trim())) {
            if !es_del_articulo(l.articulo_id, &l.codigo) {
                continue;
            }
            let cantidad = l.cantidad * signo;
            if cantidad >= Decimal::ZERO {
                traza.entradas += cantidad;
                traza.caducidad = l.caducidad.or(traza.caducidad);
            } else {
                traza.salidas -= cantidad;
            }
            traza.movimientos.push(MovimientoLote {
                documento_id: d.id,
                tipo: d.datos.tipo,
                numero: d.numero_visible(),
                fecha: d.datos.fecha,
                lado: d.datos.tipo.lado(),
                tercero_id: d.datos.tercero.id,
                tercero: d.datos.tercero.nombre.clone(),
                nif: d.datos.tercero.nif.clone(),
                cantidad,
            });
        }
    }
    traza.movimientos.sort_by(|a, b| (a.fecha, a.documento_id).cmp(&(b.fecha, b.documento_id)));
    traza
}

// ---------------------------------------------------------------- Informes

fn fecha_o_vacio(f: Option<NaiveDate>) -> String {
    f.map(|f| f.format("%d/%m/%Y").to_string()).unwrap_or_default()
}

fn nombre_estado(e: EstadoLote) -> &'static str {
    match e {
        EstadoLote::Vigente => "",
        EstadoLote::Caducado => "Caducado",
        EstadoLote::Obsoleto => "Obsoleto",
    }
}

fn informe_lotes(titulo: &str, subtitulo: String, filas: &[ExistenciaLote]) -> Informe {
    Informe {
        titulo: titulo.into(),
        subtitulo,
        columnas: columnas(&[
            ("Código", false),
            ("Descripción", false),
            ("Lote", false),
            ("Caducidad", false),
            ("Existencias", true),
            ("Situación", false),
        ]),
        filas: filas
            .iter()
            .map(|l| {
                vec![
                    l.codigo.clone(),
                    l.descripcion.clone(),
                    l.lote.clone(),
                    fecha_o_vacio(l.caducidad),
                    formato_es(l.existencias.normalize()),
                    nombre_estado(l.estado).into(),
                ]
            })
            .collect(),
        totales: Some(vec![
            format!("{} lotes", filas.len()),
            String::new(),
            String::new(),
            String::new(),
            formato_es(filas.iter().map(|l| l.existencias).sum::<Decimal>().normalize()),
            String::new(),
        ]),
    }
}

/// Listado de existencias por lote.
pub fn informe_existencias_lotes(filas: &[ExistenciaLote]) -> Informe {
    informe_lotes("Existencias por lote", "Todos los lotes conocidos".into(), filas)
}

/// Listado de caducidad de lotes (los que caducan hasta `hasta`, con existencias).
pub fn informe_caducidades(filas: &[ExistenciaLote], hasta: NaiveDate) -> Informe {
    informe_lotes("Caducidad de lotes", format!("Lotes con existencias que caducan hasta el {}", hasta.format("%d/%m/%Y")), filas)
}

/// Trazar un lote: entradas y salidas con documento, fecha, titular y cantidad.
pub fn informe_traza(traza: &TrazaLote) -> Informe {
    let mut subtitulo = format!("Artículo {} {} · lote {}", traza.codigo, traza.descripcion, traza.lote);
    if let Some(c) = traza.caducidad {
        subtitulo.push_str(&format!(" · caduca el {}", c.format("%d/%m/%Y")));
    }
    Informe {
        titulo: "Trazar un lote".into(),
        subtitulo,
        columnas: columnas(&[
            ("Fecha", false),
            ("Documento", false),
            ("Número", false),
            ("Titular", false),
            ("NIF", false),
            ("Entrada", true),
            ("Salida", true),
        ]),
        filas: traza
            .movimientos
            .iter()
            .map(|m| {
                let (entrada, salida) = if m.cantidad >= Decimal::ZERO {
                    (formato_es(m.cantidad.normalize()), String::new())
                } else {
                    (String::new(), formato_es((-m.cantidad).normalize()))
                };
                vec![
                    m.fecha.format("%d/%m/%Y").to_string(),
                    m.tipo.nombre().into(),
                    m.numero.clone(),
                    m.tercero.clone(),
                    m.nif.clone(),
                    entrada,
                    salida,
                ]
            })
            .collect(),
        totales: Some(vec![
            format!("{} movimientos", traza.movimientos.len()),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            formato_es(traza.entradas.normalize()),
            formato_es(traza.salidas.normalize()),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::articulo::DatosArticulo;
    use crate::documento::{DatosDocumento, Estado, Linea, Tercero};

    fn fecha(d: u32, m: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    #[test]
    fn formato_y_siguiente_lote() {
        assert!(comprobar_lote("AB-12/3 X").is_ok());
        assert!(comprobar_lote("AB_1").is_err());
        assert!(comprobar_lote("12345678901").is_err());
        assert_eq!(siguiente_lote([]), "AA-0000");
        assert_eq!(siguiente_lote(["AA-0000"]), "AA-0001");
        assert_eq!(siguiente_lote(["AA-0001", "AA-9999", "***PDTE"]), "AB-0000");
        assert_eq!(siguiente_lote(["L-7"]), "L-8");
        assert_eq!(siguiente_lote(["AZ-99"]), "BA-00");
        assert_eq!(LoteDefinido { lote: " ab-1 ".into(), ..Default::default() }.validar().unwrap().lote, "AB-1");
        assert!(LoteDefinido { lote: LOTE_PENDIENTE.into(), ..Default::default() }.validar().is_err());
    }

    fn articulo() -> Articulo {
        Articulo { id: 1, datos: DatosArticulo { codigo: "LECHE".into(), descripcion: "Leche".into(), ..Default::default() }, existencias: Decimal::ZERO }
    }

    fn doc(id: i64, tipo: TipoDocumento, f: NaiveDate, tercero: &str, lote: &str, caducidad: Option<NaiveDate>, cantidad: Decimal) -> Documento {
        let mut datos = DatosDocumento::nuevo(tipo, f);
        datos.tercero = Tercero { id: Some(id), nombre: tercero.into(), ..Default::default() };
        datos.lineas = vec![Linea { articulo_id: Some(1), codigo: "LECHE".into(), lote: lote.into(), caducidad, cantidad, ..Default::default() }];
        Documento {
            id,
            ejercicio: 2026,
            numero: Some(id as u32),
            estado: Estado::Emitido,
            datos,
            totales: crate::calculo::calcular(&[], &crate::calculo::Condiciones::default(), &crate::calculo::RecargoVigente),
            pendiente: Decimal::ZERO,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    fn documentos() -> Vec<Documento> {
        vec![
            doc(1, TipoDocumento::Gasto, fecha(1, 9), "Granja", "L1", Some(fecha(30, 10)), dec!(100)),
            doc(2, TipoDocumento::Gasto, fecha(5, 9), "Granja", "L2", Some(fecha(30, 11)), dec!(50)),
            doc(3, TipoDocumento::Factura, fecha(10, 9), "Bar Pepe", "l1", None, dec!(30)),
            doc(4, TipoDocumento::Albaran, fecha(11, 9), "Hotel Sol", "L1", None, dec!(70)),
            doc(5, TipoDocumento::Presupuesto, fecha(12, 9), "Nadie", "L2", None, dec!(5)),
        ]
    }

    #[test]
    fn existencias_y_caducidades() {
        let definidos = [LoteDefinido { articulo_id: 1, lote: "F-1".into(), caducidad: Some(fecha(1, 1)), existencias_iniciales: dec!(3) }];
        let lotes = existencias_lotes(&[articulo()], &definidos, &documentos(), fecha(20, 10));
        let resumen: Vec<_> = lotes.iter().map(|l| (l.lote.as_str(), l.existencias, l.estado, l.definido)).collect();
        assert_eq!(
            resumen,
            [("F-1", dec!(3), EstadoLote::Caducado, true), ("L1", dec!(0), EstadoLote::Vigente, false), ("L2", dec!(50), EstadoLote::Vigente, false)]
        );
        assert_eq!(lotes[2].caducidad, Some(fecha(30, 11)), "caducidad de la compra");

        let proximos = caducan_antes(lotes.clone(), fecha(30, 11));
        assert_eq!(proximos.iter().map(|l| l.lote.as_str()).collect::<Vec<_>>(), ["F-1", "L2"], "L1 no tiene existencias");
        assert!(caducan_antes(lotes.clone(), fecha(31, 10)).iter().all(|l| l.lote != "L2"));
        let pasado = existencias_lotes(&[articulo()], &[], &documentos(), fecha(1, 12));
        assert_eq!(pasado.iter().find(|l| l.lote == "L1").unwrap().estado, EstadoLote::Obsoleto);
    }

    #[test]
    fn disponibles_por_orden_fefo() {
        let definidos = [
            LoteDefinido { articulo_id: 1, lote: "F-1".into(), caducidad: Some(fecha(1, 1)), existencias_iniciales: dec!(3) },
            LoteDefinido { articulo_id: 1, lote: "SIN".into(), caducidad: None, existencias_iniciales: dec!(1) },
            LoteDefinido { articulo_id: 1, lote: "L3".into(), caducidad: Some(fecha(15, 11)), existencias_iniciales: dec!(2) },
        ];
        let lotes = existencias_lotes(&[articulo()], &definidos, &documentos(), fecha(20, 10));
        let orden: Vec<_> = disponibles_fefo(lotes).iter().map(|l| l.lote.clone()).collect();
        assert_eq!(orden, ["L3", "L2", "SIN", "F-1"], "L1 no tiene existencias; el caducado, al final");
    }

    #[test]
    fn trazar_un_lote() {
        let a = articulo();
        let traza = trazar(Some(&a), "LECHE", "L1", &documentos());
        assert_eq!((traza.entradas, traza.salidas, traza.caducidad), (dec!(100), dec!(100), Some(fecha(30, 10))));
        let quien: Vec<_> = traza.movimientos.iter().map(|m| (m.tercero.as_str(), m.lado, m.cantidad)).collect();
        assert_eq!(quien, [("Granja", Lado::Compra, dec!(100)), ("Bar Pepe", Lado::Venta, dec!(-30)), ("Hotel Sol", Lado::Venta, dec!(-70))]);
        assert!(trazar(None, "LECHE", "L2", &documentos()).movimientos.len() == 1, "el presupuesto no mueve existencias");
        assert!(trazar(None, "OTRO", "L1", &documentos()).movimientos.is_empty());
    }
}
