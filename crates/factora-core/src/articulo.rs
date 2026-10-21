//! Artículos: precio de compra, tres tarifas de venta con margen, IVA, descuento, comisión y
//! existencias.
//!
//! Diferencias intencionadas con FactuCont:
//! - El IVA se guarda como **porcentaje** (debe ser uno de los tipos de la empresa), no como
//!   posición en la tabla de tipos: cambiar la tabla no cambia el IVA de los artículos.
//! - El proveedor se referencia por `id`, no por nombre.
//! - Las existencias no se guardan: son las iniciales más los movimientos de los documentos.
//! - Escribir el precio de una tarifa con margen recalcula el margen (FactuCont obliga a borrar
//!   el margen para fijar un precio). Una tarifa sin margen es un precio fijo, como en FactuCont.

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use crate::dinero::con_descuento;
use crate::documento::Linea;
use crate::validacion::{ErroresValidacion, Validador, porcentaje, recortar};

/// Número de tarifas de venta.
pub const TARIFAS: usize = 3;
/// Decimales máximos de un precio (los de FactuCont: `F12,5`).
pub const DECIMALES_PRECIO_MAX: u32 = 5;
/// Decimales con que se guarda un margen calculado a partir de un precio.
const DECIMALES_MARGEN: u32 = 4;
const LONGITUD_CODIGO: usize = 20;
const LONGITUD_DESCRIPCION: usize = 100;
const LONGITUD_FAMILIA: usize = 40;

/// Una tarifa de venta.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Tarifa {
    /// % de beneficio sobre la compra. Con margen, el precio se calcula y sigue a la compra;
    /// sin margen (`null`), el precio es fijo.
    pub margen: Option<Decimal>,
    /// Precio de venta (con o sin IVA según `iva_incluido` del artículo).
    pub precio: Decimal,
}

/// Datos editables de un artículo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosArticulo {
    /// Código único (hasta 20 caracteres); no se autonumera.
    pub codigo: String,
    /// Texto de las líneas de los documentos (una sola línea, hasta 100 caracteres).
    pub descripcion: String,
    /// Familia (de la lista de familias de la empresa).
    pub familia: String,
    /// Proveedor habitual.
    pub proveedor_id: Option<i64>,
    /// Código del artículo en el catálogo del proveedor.
    pub referencia_proveedor: String,
    /// Coste unitario. Sus decimales fijan los de los precios calculados con margen.
    pub precio_compra: Decimal,
    /// Tarifas de venta 1, 2 y 3.
    pub tarifas: [Tarifa; TARIFAS],
    /// Tipo de IVA en % (uno de los tipos de la empresa). Por omisión, 21.
    pub iva: Decimal,
    /// La compra y las tres tarifas incluyen el IVA.
    pub iva_incluido: bool,
    /// Descuento propio en %, aplicado en cada línea donde aparece.
    pub descuento: Decimal,
    /// El descuento del cliente no se aplica a este artículo (p. ej. portes).
    pub sin_descuento: bool,
    /// % de comisión para la liquidación de agentes por artículos.
    pub comision: Decimal,
    /// Existencias de partida; las actuales se calculan sumando los documentos.
    pub existencias_iniciales: Decimal,
    /// Umbral del listado de artículos bajo mínimos.
    pub existencias_minimas: Decimal,
    /// Código de barras (EAN-13 u otro), separado del código interno.
    pub codigo_barras: String,
    pub notas: String,
}

impl Default for DatosArticulo {
    fn default() -> Self {
        Self {
            codigo: String::new(),
            descripcion: String::new(),
            familia: String::new(),
            proveedor_id: None,
            referencia_proveedor: String::new(),
            precio_compra: Decimal::ZERO,
            tarifas: Default::default(),
            iva: Decimal::from(21),
            iva_incluido: false,
            descuento: Decimal::ZERO,
            sin_descuento: false,
            comision: Decimal::ZERO,
            existencias_iniciales: Decimal::ZERO,
            existencias_minimas: Decimal::ZERO,
            codigo_barras: String::new(),
            notas: String::new(),
        }
    }
}

/// Artículo guardado, con sus existencias actuales.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Articulo {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosArticulo,
    /// Existencias iniciales + entradas − salidas de los documentos (solo lectura).
    pub existencias: Decimal,
}

impl Articulo {
    /// Existencias por debajo del mínimo (listado de bajo mínimos).
    pub fn bajo_minimos(&self) -> bool {
        self.existencias < self.datos.existencias_minimas
    }

    /// Línea de documento con este artículo: código, descripción, precio de la tarifa (0 = precio
    /// de compra, para gastos y pedidos), IVA y descuento propios. Si el documento y el artículo
    /// difieren en «IVA incluido», el precio se convierte.
    pub fn linea(&self, tarifa: u8, iva_incluido_documento: bool) -> Result<Linea, String> {
        let d = &self.datos;
        let precio = match tarifa {
            0 => d.precio_compra,
            1..=3 => d.tarifas[usize::from(tarifa) - 1].precio,
            _ => return Err(format!("la tarifa {tarifa} no existe: usa 1, 2 o 3 (0 = precio de compra)")),
        };
        Ok(Linea {
            articulo_id: Some(self.id),
            codigo: d.codigo.clone(),
            descripcion: d.descripcion.clone(),
            precio: convertir_precio(precio, d.iva, d.iva_incluido, iva_incluido_documento),
            descuento: d.descuento,
            iva: d.iva,
            ..Default::default()
        })
    }
}

/// Decimales de los precios calculados a partir de la compra: los mismos con que se escribió
/// la compra (30,05 → 2; 30,0543 → 4), con un mínimo de 2 (céntimos) y un máximo de 5.
pub fn decimales_precio(compra: Decimal) -> u32 {
    compra.scale().clamp(2, DECIMALES_PRECIO_MAX)
}

/// Redondea un precio a `decimales`, con los medios alejándose de cero, y fija esa escala.
pub fn redondear_precio(precio: Decimal, decimales: u32) -> Decimal {
    let mut redondeado = precio.round_dp_with_strategy(decimales, RoundingStrategy::MidpointAwayFromZero);
    redondeado.rescale(decimales);
    redondeado
}

/// Precio de venta = compra × (1 + margen/100), con los decimales de la compra.
/// 30,05 al 30 % ⇒ 39,07; 30,0543 al 30 % ⇒ 39,0706; 10,00 al 25 % ⇒ 12,50.
pub fn precio_con_margen(compra: Decimal, margen: Decimal) -> Decimal {
    redondear_precio(compra * (Decimal::ONE + margen / Decimal::ONE_HUNDRED), decimales_precio(compra))
}

/// Margen que corresponde a un precio de venta; `None` si la compra es cero.
pub fn margen_de(compra: Decimal, precio: Decimal) -> Option<Decimal> {
    if compra.is_zero() {
        return None;
    }
    let margen = ((precio / compra) - Decimal::ONE) * Decimal::ONE_HUNDRED;
    Some(margen.round_dp_with_strategy(DECIMALES_MARGEN, RoundingStrategy::MidpointAwayFromZero).normalize())
}

/// Convierte un precio entre «con IVA» y «sin IVA». Se conservan hasta 5 decimales para que el
/// importe de la línea con IVA vuelva a dar el precio original (10,00 € con IVA ⇒ 8,26446 sin IVA).
pub fn convertir_precio(precio: Decimal, iva: Decimal, de_incluido: bool, a_incluido: bool) -> Decimal {
    let factor = Decimal::ONE + iva / Decimal::ONE_HUNDRED;
    let convertido = match (de_incluido, a_incluido) {
        (true, false) => precio / factor,
        (false, true) => precio * factor,
        _ => return precio,
    };
    let redondeado = convertido.round_dp_with_strategy(DECIMALES_PRECIO_MAX, RoundingStrategy::MidpointAwayFromZero).normalize();
    if redondeado.scale() < 2 { redondear_precio(redondeado, 2) } else { redondeado }
}

/// Coste unitario que una línea de compra (gasto o pedido recibido) fija como precio de compra
/// del artículo: el precio con el descuento de la línea (con los decimales del precio, entre 2 y
/// 5), pasado a «con IVA» o «sin IVA» según cómo guarde el artículo sus precios (normalmente sin
/// IVA). `None` si la línea no da un coste: comentarios, devoluciones (cantidad no positiva) y
/// líneas sin importe (regalos, descuento del 100 %).
pub fn coste_de_linea(linea: &Linea, iva_incluido_documento: bool, iva_incluido_articulo: bool) -> Option<Decimal> {
    if linea.comentario || linea.cantidad <= Decimal::ZERO || linea.precio <= Decimal::ZERO {
        return None;
    }
    let neto = redondear_precio(con_descuento(linea.precio, linea.descuento), decimales_precio(linea.precio));
    (neto > Decimal::ZERO).then(|| convertir_precio(neto, linea.iva, iva_incluido_documento, iva_incluido_articulo))
}

impl DatosArticulo {
    /// Recalcula el precio de las tarifas que tienen margen.
    pub fn aplicar_margenes(&mut self) {
        for tarifa in &mut self.tarifas {
            if let Some(margen) = tarifa.margen {
                tarifa.precio = precio_con_margen(self.precio_compra, margen);
            }
        }
    }

    /// Cambia el precio de compra; las tarifas con margen lo siguen.
    pub fn fijar_compra(&mut self, compra: Decimal) {
        self.precio_compra = compra;
        self.aplicar_margenes();
    }

    /// Cambia el precio de una tarifa (0, 1 o 2). Si tenía margen, el margen pasa a ser el que
    /// corresponde al nuevo precio (y sigue a la compra); si la compra es cero, se quita el margen.
    pub fn fijar_precio(&mut self, indice: usize, precio: Decimal) {
        let compra = self.precio_compra;
        let tarifa = &mut self.tarifas[indice];
        tarifa.precio = precio;
        if tarifa.margen.is_some() {
            tarifa.margen = margen_de(compra, precio);
            if let Some(margen) = tarifa.margen {
                tarifa.precio = precio_con_margen(compra, margen);
            }
        }
    }

    /// Normaliza y valida. `tipos_iva` son los tipos de la empresa (vacío = no se comprueba).
    pub fn validar(mut self, tipos_iva: &[Decimal]) -> Result<Self, ErroresValidacion> {
        recortar(&mut [
            &mut self.codigo,
            &mut self.descripcion,
            &mut self.familia,
            &mut self.referencia_proveedor,
            &mut self.codigo_barras,
        ]);
        let mut v = Validador::default();
        v.obligatorio(&self.codigo, "codigo");
        v.exigir(self.codigo.chars().count() <= LONGITUD_CODIGO, "codigo", "hasta 20 caracteres");
        v.exigir(!self.codigo.chars().any(char::is_control), "codigo", "no admite caracteres de control");
        v.obligatorio(&self.descripcion, "descripcion");
        v.exigir(self.descripcion.chars().count() <= LONGITUD_DESCRIPCION, "descripcion", "hasta 100 caracteres");
        v.exigir(!self.descripcion.contains(['\n', '\r']), "descripcion", "debe ocupar una sola línea");
        v.exigir(self.familia.chars().count() <= LONGITUD_FAMILIA, "familia", "hasta 40 caracteres");

        v.exigir(self.precio_compra >= Decimal::ZERO, "precio_compra", "no puede ser negativo");
        self.precio_compra = recortar_decimales(self.precio_compra);
        for tarifa in &mut self.tarifas {
            tarifa.precio = recortar_decimales(tarifa.precio);
            v.exigir(tarifa.precio >= Decimal::ZERO, "tarifas", "los precios de venta no pueden ser negativos");
            v.exigir(
                tarifa.margen.is_none_or(|m| m > -Decimal::ONE_HUNDRED),
                "tarifas",
                "el margen debe ser mayor que -100 %",
            );
        }
        v.exigir(
            tipos_iva.is_empty() || tipos_iva.contains(&self.iva),
            "iva",
            &format!("debe ser uno de los tipos de la empresa ({})", lista_tipos(tipos_iva)),
        );
        porcentaje(&mut v, self.descuento, "descuento");
        porcentaje(&mut v, self.comision, "comision");
        v.exigir(self.existencias_minimas >= Decimal::ZERO, "existencias_minimas", "no puede ser negativo");
        v.exigir(
            !es_ean13(&self.codigo_barras) || ean13_valido(&self.codigo_barras),
            "codigo_barras",
            "el dígito de control del EAN-13 no es correcto",
        );
        self.aplicar_margenes();
        v.resultado(self)
    }
}

fn recortar_decimales(precio: Decimal) -> Decimal {
    if precio.scale() > DECIMALES_PRECIO_MAX { redondear_precio(precio, DECIMALES_PRECIO_MAX) } else { precio }
}

fn lista_tipos(tipos: &[Decimal]) -> String {
    tipos.iter().map(|t| format!("{t} %")).collect::<Vec<_>>().join(", ")
}

fn es_ean13(codigo: &str) -> bool {
    codigo.len() == 13 && codigo.bytes().all(|b| b.is_ascii_digit())
}

/// Dígito de control EAN-13: pesos 1 y 3 alternos sobre las 12 primeras cifras.
pub fn ean13_valido(codigo: &str) -> bool {
    if !es_ean13(codigo) {
        return false;
    }
    let cifras: Vec<u32> = codigo.bytes().map(|b| u32::from(b - b'0')).collect();
    let suma: u32 = cifras[..12].iter().enumerate().map(|(i, c)| if i % 2 == 0 { *c } else { c * 3 }).sum();
    (10 - suma % 10) % 10 == cifras[12]
}

/// Criterios del fichero de artículos; los vacíos no filtran.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FiltroArticulos {
    /// Texto en código, descripción, referencia del proveedor o código de barras.
    pub texto: String,
    pub familia: Option<String>,
    pub proveedor_id: Option<i64>,
    /// Solo los que tienen existencias por debajo del mínimo.
    pub bajo_minimos: bool,
}

impl FiltroArticulos {
    /// Comprueba los criterios estructurados (el texto lo filtra el repositorio).
    pub fn admite(&self, a: &Articulo) -> bool {
        self.familia.as_deref().is_none_or(|f| misma_familia(f, &a.datos.familia))
            && self.proveedor_id.is_none_or(|p| a.datos.proveedor_id == Some(p))
            && (!self.bajo_minimos || a.bajo_minimos())
    }
}

/// Las familias se comparan sin distinguir mayúsculas ni espacios sobrantes.
pub fn misma_familia(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn valido() -> DatosArticulo {
        DatosArticulo { codigo: "TOR-6".into(), descripcion: "Tornillo 6 mm".into(), precio_compra: dec!(10.00), ..Default::default() }
    }

    fn tipos() -> Vec<Decimal> {
        vec![dec!(21), dec!(10), dec!(4), dec!(0)]
    }

    #[test]
    fn precio_con_los_decimales_de_la_compra() {
        assert_eq!(precio_con_margen(dec!(30.05), dec!(30)), dec!(39.07));
        assert_eq!(precio_con_margen(dec!(30.0543), dec!(30)), dec!(39.0706));
        assert_eq!(precio_con_margen(dec!(10.00), dec!(25)).to_string(), "12.50");
        assert_eq!(precio_con_margen(dec!(10), dec!(25)).to_string(), "12.50", "mínimo dos decimales");
        assert_eq!(precio_con_margen(dec!(1.1234567), dec!(10)), dec!(1.23580), "máximo cinco decimales");
    }

    #[test]
    fn las_tarifas_con_margen_siguen_a_la_compra() {
        let mut d = valido();
        d.tarifas[0] = Tarifa { margen: Some(dec!(25)), precio: Decimal::ZERO };
        d.tarifas[1] = Tarifa { margen: None, precio: dec!(15) };
        let mut d = d.validar(&tipos()).unwrap();
        assert_eq!(d.tarifas[0].precio, dec!(12.50));
        d.fijar_compra(dec!(20.00));
        assert_eq!((d.tarifas[0].precio, d.tarifas[1].precio), (dec!(25.00), dec!(15)), "la tarifa sin margen es fija");
    }

    #[test]
    fn escribir_el_precio_recalcula_el_margen() {
        let mut d = valido();
        d.tarifas[0].margen = Some(dec!(25));
        d.fijar_precio(0, dec!(13.00));
        assert_eq!(d.tarifas[0].margen, Some(dec!(30)));
        assert_eq!(d.tarifas[0].precio, dec!(13.00));
        d.precio_compra = dec!(3);
        d.fijar_precio(0, dec!(10.00));
        assert_eq!(d.tarifas[0].margen, Some(dec!(233.3333)));
        assert_eq!(d.tarifas[0].precio, dec!(10.00), "el precio escrito se conserva");
        d.precio_compra = Decimal::ZERO;
        d.fijar_precio(0, dec!(5));
        assert_eq!(d.tarifas[0], Tarifa { margen: None, precio: dec!(5) }, "sin compra no hay margen");
        d.fijar_precio(1, dec!(7));
        assert_eq!(d.tarifas[1], Tarifa { margen: None, precio: dec!(7) });
    }

    #[test]
    fn margen_implicito() {
        assert_eq!(margen_de(dec!(10), dec!(12.5)), Some(dec!(25)));
        assert_eq!(margen_de(dec!(0), dec!(12.5)), None);
    }

    #[test]
    fn valida_iva_de_la_empresa_y_limites() {
        let d = DatosArticulo { iva: dec!(7), descuento: dec!(120), descripcion: "a\nb".into(), ..valido() };
        let campos: Vec<_> = d.validar(&tipos()).unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["descripcion", "iva", "descuento"]);
        let errores = DatosArticulo::default().validar(&[]).unwrap_err().0;
        assert_eq!(errores.iter().map(|e| e.campo).collect::<Vec<_>>(), ["codigo", "descripcion"]);
        let negativo = DatosArticulo { precio_compra: dec!(-1), ..valido() };
        assert_eq!(negativo.validar(&tipos()).unwrap_err().0[0].campo, "precio_compra");
    }

    #[test]
    fn ean13() {
        assert!(ean13_valido("4006381333931"));
        assert!(!ean13_valido("4006381333932"));
        let mal = DatosArticulo { codigo_barras: "4006381333932".into(), ..valido() };
        assert_eq!(mal.validar(&tipos()).unwrap_err().0[0].campo, "codigo_barras");
        let libre = DatosArticulo { codigo_barras: "ABC-123".into(), ..valido() };
        assert!(libre.validar(&tipos()).is_ok(), "otros códigos de barras no se comprueban");
    }

    fn articulo(datos: DatosArticulo, existencias: Decimal) -> Articulo {
        Articulo { id: 7, datos, existencias }
    }

    #[test]
    fn linea_de_documento_con_conversion_de_iva() {
        let mut d = valido();
        d.tarifas[0].precio = dec!(12.10);
        d.descuento = dec!(5);
        let a = articulo(d.clone(), Decimal::ZERO);
        let l = a.linea(1, false).unwrap();
        assert_eq!((l.articulo_id, l.codigo.as_str(), l.precio, l.descuento, l.iva), (Some(7), "TOR-6", dec!(12.10), dec!(5), dec!(21)));
        assert_eq!(a.linea(1, true).unwrap().precio, dec!(14.641));
        assert_eq!(a.linea(0, false).unwrap().precio, dec!(10.00), "tarifa 0 = precio de compra");
        assert!(a.linea(4, false).is_err());

        d.iva_incluido = true;
        d.tarifas[0].precio = dec!(10.00);
        let con_iva = articulo(d, Decimal::ZERO);
        assert_eq!(con_iva.linea(1, false).unwrap().precio, dec!(8.26446));
        assert_eq!(con_iva.linea(1, true).unwrap().precio, dec!(10.00));
        assert_eq!(convertir_precio(dec!(12.10), dec!(21), true, false).to_string(), "10.00");
    }

    #[test]
    fn coste_de_una_linea_de_compra() {
        let linea = |precio, descuento, iva| Linea { precio, descuento, iva, cantidad: dec!(2), ..Default::default() };
        assert_eq!(coste_de_linea(&linea(dec!(10.00), dec!(0), dec!(21)), false, false), Some(dec!(10.00)));
        assert_eq!(coste_de_linea(&linea(dec!(10.333), dec!(7.5), dec!(21)), false, false), Some(dec!(9.558)), "con el descuento de la línea");
        assert_eq!(coste_de_linea(&linea(dec!(12.10), dec!(0), dec!(21)), true, false), Some(dec!(10.00)), "el coste del artículo va sin IVA");
        assert_eq!(coste_de_linea(&linea(dec!(10.00), dec!(0), dec!(21)), false, true), Some(dec!(12.10)), "salvo que el artículo lo incluya");
        assert_eq!(coste_de_linea(&linea(dec!(5), dec!(100), dec!(21)), false, false), None, "regalo");
        assert_eq!(coste_de_linea(&Linea { cantidad: dec!(-1), ..linea(dec!(5), dec!(0), dec!(21)) }, false, false), None, "devolución");
        assert_eq!(coste_de_linea(&Linea::comentario("Portes"), false, false), None);
    }

    #[test]
    fn filtro_y_bajo_minimos() {
        let d = DatosArticulo { familia: "Tornillería".into(), proveedor_id: Some(2), existencias_minimas: dec!(5), ..valido() };
        let a = articulo(d, dec!(4.5));
        assert!(a.bajo_minimos());
        assert!(FiltroArticulos { familia: Some(" tornillería".into()), bajo_minimos: true, ..Default::default() }.admite(&a));
        assert!(!FiltroArticulos { proveedor_id: Some(3), ..Default::default() }.admite(&a));
        assert!(!articulo(valido(), Decimal::ZERO).bajo_minimos());
    }
}
