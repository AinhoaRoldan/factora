//! Etiquetas de correspondencia y de artículos en hojas A4 de etiquetas adhesivas.
//!
//! **Diferencia intencionada**: FactuCont define cada hoja en su editor de formatos; Factora la
//! describe con filas × columnas y márgenes (el tamaño de cada etiqueta se deduce) y permite
//! empezar en cualquier posición para aprovechar hojas ya empezadas.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::articulo::{Articulo, convertir_precio};
use crate::codigo_barras::{self, Simbologia};
use crate::dinero::euros;
use crate::validacion::{ErroresValidacion, Validador};

/// Medidas de una hoja A4 en mm.
pub const ANCHO_A4: f64 = 210.0;
pub const ALTO_A4: f64 = 297.0;
/// Etiqueta más pequeña admitida (mm).
const LADO_MINIMO: f64 = 10.0;

/// Hoja de etiquetas: rejilla de `filas` × `columnas` sobre un A4.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FormatoHoja {
    pub filas: u32,
    pub columnas: u32,
    pub margen_superior: f64,
    pub margen_inferior: f64,
    pub margen_izquierdo: f64,
    pub margen_derecho: f64,
    /// Separación entre columnas (mm).
    pub separacion_horizontal: f64,
    /// Separación entre filas (mm).
    pub separacion_vertical: f64,
    /// Posición (1 = arriba a la izquierda, por filas) de la primera etiqueta de la primera hoja.
    pub primera: u32,
}

impl Default for FormatoHoja {
    /// Hoja habitual de 3 × 8 etiquetas de 70 × 37 mm (A4 sin márgenes laterales).
    fn default() -> Self {
        Self {
            filas: 8,
            columnas: 3,
            margen_superior: 0.5,
            margen_inferior: 0.5,
            margen_izquierdo: 0.0,
            margen_derecho: 0.0,
            separacion_horizontal: 0.0,
            separacion_vertical: 0.0,
            primera: 1,
        }
    }
}

impl FormatoHoja {
    pub fn por_hoja(&self) -> u32 {
        self.filas * self.columnas
    }

    /// Ancho de cada etiqueta en mm.
    pub fn ancho(&self) -> f64 {
        let columnas = f64::from(self.columnas.max(1));
        (ANCHO_A4 - self.margen_izquierdo - self.margen_derecho - self.separacion_horizontal * (columnas - 1.0)) / columnas
    }

    /// Alto de cada etiqueta en mm.
    pub fn alto(&self) -> f64 {
        let filas = f64::from(self.filas.max(1));
        (ALTO_A4 - self.margen_superior - self.margen_inferior - self.separacion_vertical * (filas - 1.0)) / filas
    }

    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        if self.primera == 0 {
            self.primera = 1;
        }
        let mut v = Validador::default();
        v.exigir((1..=40).contains(&self.filas), "filas", "deben ser entre 1 y 40");
        v.exigir((1..=10).contains(&self.columnas), "columnas", "deben ser entre 1 y 10");
        let medidas = [
            ("margen_superior", self.margen_superior),
            ("margen_inferior", self.margen_inferior),
            ("margen_izquierdo", self.margen_izquierdo),
            ("margen_derecho", self.margen_derecho),
            ("separacion_horizontal", self.separacion_horizontal),
            ("separacion_vertical", self.separacion_vertical),
        ];
        for (campo, valor) in medidas {
            v.exigir(valor.is_finite() && (0.0..=100.0).contains(&valor), campo, "debe estar entre 0 y 100 mm");
        }
        v.exigir(self.ancho() >= LADO_MINIMO, "columnas", "las etiquetas quedarían de menos de 10 mm de ancho");
        v.exigir(self.alto() >= LADO_MINIMO, "filas", "las etiquetas quedarían de menos de 10 mm de alto");
        v.exigir(
            (1..=self.por_hoja().max(1)).contains(&self.primera),
            "primera",
            "debe ser una posición de la hoja (1 = arriba a la izquierda)",
        );
        v.resultado(self)
    }
}

/// Reparte las etiquetas (cada una con su número de copias) en hojas: cada hoja es una lista de
/// `por_hoja` huecos; los anteriores a `primera` en la primera hoja quedan vacíos.
pub fn repartir<T: Clone>(etiquetas: &[(T, u32)], formato: &FormatoHoja) -> Vec<Vec<Option<T>>> {
    let por_hoja = formato.por_hoja().max(1) as usize;
    let saltadas = (formato.primera.max(1) as usize - 1).min(por_hoja - 1);
    let huecos: Vec<Option<T>> = std::iter::repeat_n(None, saltadas)
        .chain(etiquetas.iter().flat_map(|(e, copias)| std::iter::repeat_n(Some(e.clone()), *copias as usize)))
        .collect();
    if huecos.iter().all(Option::is_none) {
        return Vec::new();
    }
    huecos
        .chunks(por_hoja)
        .map(|hoja| {
            let mut hoja = hoja.to_vec();
            hoja.resize(por_hoja, None);
            hoja
        })
        .collect()
}

/// Líneas de una etiqueta de dirección: nombre, «A/A contacto», dirección, «CP Población» y
/// provincia (si no coincide con la población) y país (si no es España). Se omiten las vacías.
pub fn direccion_postal(nombre: &str, contacto: &str, direccion: &str, codigo_postal: &str, poblacion: &str, provincia: &str, pais: &str) -> Vec<String> {
    let mut lineas = vec![nombre.trim().to_string()];
    if !contacto.trim().is_empty() {
        lineas.push(format!("A/A {}", contacto.trim()));
    }
    lineas.push(direccion.trim().to_string());
    lineas.push([codigo_postal.trim(), poblacion.trim()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" "));
    let provincia = provincia.trim();
    if !provincia.is_empty() && !provincia.eq_ignore_ascii_case(poblacion.trim()) {
        lineas.push(provincia.to_string());
    }
    if !pais.trim().is_empty() && !pais.trim().eq_ignore_ascii_case("ES") {
        lineas.push(pais.trim().to_uppercase());
    }
    lineas.retain(|l| !l.is_empty());
    lineas
}

/// Contenido de una etiqueta de artículo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EtiquetaArticulo {
    pub articulo_id: i64,
    pub codigo: String,
    pub descripcion: String,
    /// Precio de venta ya formateado («12,10 €»).
    pub precio: String,
    /// Código que se dibuja en barras (normalizado: EAN con su control), si se puede representar.
    pub codigo_barras: Option<String>,
    pub simbologia: Simbologia,
    /// Motivo por el que no lleva barras.
    pub aviso: Option<String>,
    /// Talla y color de la combinación (etiquetas por talla y color); vacíos si no.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub talla: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
}

impl EtiquetaArticulo {
    /// «Talla 40 · Granate» (vacío si no es de una combinación).
    pub fn variante(&self) -> String {
        let talla = (!self.talla.is_empty()).then(|| format!("Talla {}", self.talla));
        let color = (!self.color.is_empty()).then(|| self.color.clone());
        talla.into_iter().chain(color).collect::<Vec<_>>().join(" · ")
    }
}

/// Etiqueta de un artículo con el precio de la `tarifa` (1 a 3), con o sin IVA. Se dibuja en barras
/// el código de barras de la ficha o, si no tiene, el código del artículo. Si no se puede
/// representar en la simbología, la etiqueta sale sin barras y con el aviso.
pub fn etiqueta_articulo(articulo: &Articulo, tarifa: u8, con_iva: bool, simbologia: Simbologia) -> EtiquetaArticulo {
    let d = &articulo.datos;
    let codigo = if d.codigo_barras.trim().is_empty() { d.codigo.as_str() } else { d.codigo_barras.trim() };
    etiqueta_con_codigo(articulo, tarifa, con_iva, simbologia, codigo)
}

/// Etiqueta de una combinación talla × color: se dibuja en barras el código compuesto
/// (`compuesto`, p. ej. con el patrón Estándar `AAAAAAAATTCC`, que con 12 dígitos es un EAN-13).
/// Si el patrón no era aplicable y `compuesto` es el código del artículo, las barras son las de
/// la etiqueta normal.
pub fn etiqueta_variante(articulo: &Articulo, tarifa: u8, con_iva: bool, simbologia: Simbologia, talla: &str, color: &str, compuesto: &str) -> EtiquetaArticulo {
    let mut etiqueta = if compuesto.trim().is_empty() || compuesto.trim() == articulo.datos.codigo.trim() {
        etiqueta_articulo(articulo, tarifa, con_iva, simbologia)
    } else {
        // Un compuesto de 13 dígitos es un EAN-13 aunque se haya pedido otra simbología numérica.
        let simbologia = if compuesto.len() == 13 && compuesto.bytes().all(|b| b.is_ascii_digit()) && simbologia != Simbologia::Code39 {
            Simbologia::Ean13
        } else {
            simbologia
        };
        etiqueta_con_codigo(articulo, tarifa, con_iva, simbologia, compuesto.trim())
    };
    etiqueta.talla = talla.trim().to_string();
    etiqueta.color = color.trim().to_string();
    etiqueta
}

fn etiqueta_con_codigo(articulo: &Articulo, tarifa: u8, con_iva: bool, simbologia: Simbologia, codigo: &str) -> EtiquetaArticulo {
    let d = &articulo.datos;
    let indice = usize::from(tarifa.clamp(1, 3)) - 1;
    let precio = convertir_precio(d.tarifas[indice].precio, d.iva, d.iva_incluido, con_iva);
    let (codigo_barras, simbologia, aviso) = match codigo_barras::barras(simbologia, codigo) {
        Ok(b) => (Some(b.codigo), b.simbologia, None),
        Err(e) => (None, simbologia, Some(e.to_string())),
    };
    EtiquetaArticulo {
        articulo_id: articulo.id,
        codigo: d.codigo.clone(),
        descripcion: d.descripcion.clone(),
        precio: euros(crate::dinero::redondear(precio)),
        codigo_barras,
        simbologia,
        aviso,
        talla: String::new(),
        color: String::new(),
    }
}

/// Copias de cada artículo; cero copias se trata como una.
pub fn copias(copias: u32) -> u32 {
    copias.max(1)
}

/// Precio redondeado de la tarifa (utilidad para listados y pruebas).
pub fn precio_tarifa(articulo: &Articulo, tarifa: u8, con_iva: bool) -> Decimal {
    let d = &articulo.datos;
    let indice = usize::from(tarifa.clamp(1, 3)) - 1;
    crate::dinero::redondear(convertir_precio(d.tarifas[indice].precio, d.iva, d.iva_incluido, con_iva))
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::articulo::{DatosArticulo, Tarifa};

    #[test]
    fn medidas_de_la_hoja_por_omision() {
        let f = FormatoHoja::default().validar().unwrap();
        assert!((f.ancho() - 70.0).abs() < 1e-9);
        assert!((f.alto() - 37.0).abs() < 1e-9);
        assert_eq!(f.por_hoja(), 24);
    }

    #[test]
    fn valida_rejilla_y_posicion() {
        let errores = FormatoHoja { filas: 0, columnas: 30, margen_izquierdo: -1.0, primera: 99, ..Default::default() }.validar().unwrap_err();
        let campos: Vec<_> = errores.0.iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["filas", "columnas", "margen_izquierdo", "columnas", "primera"]);
        assert_eq!(FormatoHoja { primera: 0, ..Default::default() }.validar().unwrap().primera, 1);
    }

    #[test]
    fn reparte_con_copias_y_hoja_empezada() {
        let formato = FormatoHoja { filas: 2, columnas: 2, primera: 3, ..Default::default() };
        let hojas = repartir(&[("A", 2), ("B", 1)], &formato);
        assert_eq!(hojas, vec![vec![None, None, Some("A"), Some("A")], vec![Some("B"), None, None, None]]);
        assert!(repartir::<&str>(&[], &formato).is_empty());
        assert!(repartir(&[("A", 0)], &formato).is_empty());
    }

    #[test]
    fn direccion_de_correspondencia() {
        assert_eq!(
            direccion_postal("Ferretería Núñez", "Juan", "C/ Mayor, 1", "21240", "Aroche", "Huelva", "ES"),
            ["Ferretería Núñez", "A/A Juan", "C/ Mayor, 1", "21240 Aroche", "Huelva"]
        );
        assert_eq!(direccion_postal("Ana", "", "", "28001", "Madrid", "madrid", "fr"), ["Ana", "28001 Madrid", "FR"]);
    }

    #[test]
    fn etiqueta_de_articulo_con_y_sin_barras() {
        let mut datos = DatosArticulo { codigo: "2937".into(), descripcion: "Tornillo".into(), ..Default::default() };
        datos.tarifas[1] = Tarifa { margen: None, precio: dec!(10) };
        let articulo = Articulo { id: 7, datos, existencias: dec!(0) };
        let e = etiqueta_articulo(&articulo, 2, true, Simbologia::Ean13);
        assert_eq!((e.precio.as_str(), e.codigo_barras.as_deref(), e.aviso.as_deref()), ("12,10 €", Some("0000000029377"), None));
        assert_eq!(etiqueta_articulo(&articulo, 2, false, Simbologia::Ean13).precio, "10,00 €");

        let mut alfanumerico = articulo.clone();
        alfanumerico.datos.codigo = "tor-6".into();
        let e = etiqueta_articulo(&alfanumerico, 1, true, Simbologia::Ean13);
        assert!(e.codigo_barras.is_none() && e.aviso.is_some());
        alfanumerico.datos.codigo_barras = "TOR-6".into();
        assert_eq!(etiqueta_articulo(&alfanumerico, 1, true, Simbologia::Code39).codigo_barras.as_deref(), Some("TOR-6"));
        assert_eq!(precio_tarifa(&articulo, 2, true), dec!(12.10));
        assert_eq!(copias(0), 1);
    }

    #[test]
    fn etiqueta_de_una_combinacion() {
        let datos = DatosArticulo { codigo: "826710".into(), descripcion: "Camisa".into(), codigo_barras: "8412345678905".into(), ..Default::default() };
        let articulo = Articulo { id: 3, datos, existencias: dec!(0) };
        let e = etiqueta_variante(&articulo, 1, true, Simbologia::Ean8, "40", "Granate", "0082671040264");
        assert_eq!((e.codigo_barras.as_deref(), e.simbologia, e.variante().as_str()), (Some("0082671040264"), Simbologia::Ean13, "Talla 40 · Granate"));
        let sin_patron = etiqueta_variante(&articulo, 1, true, Simbologia::Ean13, "", "Azul", "826710");
        assert_eq!((sin_patron.codigo_barras.as_deref(), sin_patron.variante().as_str()), (Some("8412345678905"), "Azul"), "barras de la ficha");
        assert_eq!(etiqueta_articulo(&articulo, 1, true, Simbologia::Ean13).variante(), "");
    }
}
