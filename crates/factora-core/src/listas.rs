//! Listas de la empresa (familias, rutas) y catálogo de formas de pago.
//!
//! En FactuCont son listas de texto de `Empresa.ini`; las formas de pago se interpretan a partir
//! del texto («30/60/90», «3 meses»…). Factora guarda las formas de pago con sus vencimientos
//! estructurados y conserva el intérprete para proponerlos al escribir el nombre y para importar.

use serde::{Deserialize, Serialize};

use crate::plazos::{FormaPago, Vencimiento};
use crate::validacion::{ErroresValidacion, Validador};

/// Longitud máxima de un elemento de lista.
pub const LONGITUD_ELEMENTO: usize = 40;
const MAX_VENCIMIENTOS: usize = 24;

/// Listas de sugerencias editables de la empresa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Lista {
    /// Familias de artículos.
    Familias,
    /// Rutas comerciales de clientes y agentes.
    Rutas,
}

impl Lista {
    pub const TODAS: [Self; 2] = [Self::Familias, Self::Rutas];

    pub fn clave(self) -> &'static str {
        match self {
            Self::Familias => "familias",
            Self::Rutas => "rutas",
        }
    }
}

/// Recorta, quita vacíos y repetidos (sin distinguir mayúsculas), conservando el orden.
pub fn normalizar(valores: Vec<String>) -> Vec<String> {
    let mut resultado: Vec<String> = Vec::with_capacity(valores.len());
    for valor in valores {
        let valor = valor.trim().to_string();
        if !valor.is_empty() && !resultado.iter().any(|v| v.to_lowercase() == valor.to_lowercase()) {
            resultado.push(valor);
        }
    }
    resultado
}

/// Normaliza y valida los elementos de una lista.
pub fn validar_lista(valores: Vec<String>) -> Result<Vec<String>, ErroresValidacion> {
    let valores = normalizar(valores);
    let mut v = Validador::default();
    for valor in &valores {
        v.exigir(valor.chars().count() <= LONGITUD_ELEMENTO, "valores", &format!("«{valor}» supera los 40 caracteres"));
    }
    v.resultado(valores)
}

/// Forma de pago del catálogo de la empresa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FormaPagoGuardada {
    pub id: i64,
    #[serde(flatten)]
    pub forma: FormaPago,
}

/// Normaliza y valida una forma de pago. Sin vencimientos, se interpretan a partir del nombre
/// como en FactuCont («30/60» → a 1 y 2 meses; «Contado» → un plazo en la fecha del documento).
pub fn validar_forma_pago(mut forma: FormaPago) -> Result<FormaPago, ErroresValidacion> {
    forma.nombre = forma.nombre.trim().to_string();
    if forma.vencimientos.is_empty() {
        forma.vencimientos = interpretar(&forma.nombre);
    }
    let mut v = Validador::default();
    v.obligatorio(&forma.nombre, "nombre");
    v.exigir(forma.nombre.chars().count() <= LONGITUD_ELEMENTO, "nombre", "hasta 40 caracteres");
    v.exigir(forma.vencimientos.len() <= MAX_VENCIMIENTOS, "vencimientos", "como máximo 24 plazos");
    v.exigir(
        forma.vencimientos.iter().all(|venc| match venc {
            Vencimiento::Dias(d) => *d <= 3650,
            Vencimiento::Meses(m) => *m <= 120,
        }),
        "vencimientos",
        "como máximo 10 años",
    );
    v.resultado(forma)
}

/// Interpreta el texto de una forma de pago con las reglas de FactuCont:
/// sin cifras = contado; cada cifra es un plazo en días, y los múltiplos de 30 son meses
/// naturales; si el texto dice «mes», la cifra es el número de mensualidades («3 meses» = 30/60/90).
pub fn interpretar(texto: &str) -> Vec<Vencimiento> {
    let cifras: Vec<u32> = texto
        .split(|c: char| !c.is_ascii_digit())
        .filter(|t| !t.is_empty())
        .filter_map(|t| t.parse().ok())
        .collect();
    match cifras.as_slice() {
        [] => vec![Vencimiento::Dias(0)],
        [n] if texto.to_lowercase().contains("mes") => (1..=*n).map(Vencimiento::Meses).collect(),
        _ => cifras
            .iter()
            .map(|&n| if n > 0 && n % 30 == 0 { Vencimiento::Meses(n / 30) } else { Vencimiento::Dias(n) })
            .collect(),
    }
}

/// Formas de pago que FactuCont crea en cada empresa (las mismas que inserta la migración).
pub fn formas_pago_por_defecto() -> Vec<FormaPago> {
    ["Contado", "30 días", "60 días", "90 días", "30/60 días", "30/60/90 días", "4 meses", "5 meses", "6 meses"]
        .into_iter()
        .map(|nombre| FormaPago { nombre: nombre.into(), vencimientos: interpretar(nombre) })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Vencimiento::{Dias, Meses};

    #[test]
    fn interpreta_como_factucont() {
        assert_eq!(interpretar("Contado"), [Dias(0)]);
        assert_eq!(interpretar("30/60/90"), [Meses(1), Meses(2), Meses(3)]);
        assert_eq!(interpretar("30, 60, 90 días"), [Meses(1), Meses(2), Meses(3)]);
        assert_eq!(interpretar("3 meses"), [Meses(1), Meses(2), Meses(3)]);
        assert_eq!(interpretar("15 días"), [Dias(15)]);
        assert_eq!(interpretar("10/45"), [Dias(10), Dias(45)]);
    }

    #[test]
    fn valida_forma_de_pago() {
        let f = validar_forma_pago(FormaPago { nombre: " 30/60 ".into(), vencimientos: vec![] }).unwrap();
        assert_eq!((f.nombre.as_str(), f.vencimientos.as_slice()), ("30/60", &[Meses(1), Meses(2)][..]));
        let mal = FormaPago { nombre: String::new(), vencimientos: vec![Meses(200)] };
        let campos: Vec<_> = validar_forma_pago(mal).unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["nombre", "vencimientos"]);
    }

    #[test]
    fn listas_sin_vacios_ni_repetidos() {
        let l = validar_lista(vec![" Tornillería ".into(), "".into(), "tornillería".into(), "Pinturas".into()]).unwrap();
        assert_eq!(l, ["Tornillería", "Pinturas"]);
        assert!(validar_lista(vec!["x".repeat(41)]).is_err());
    }

    #[test]
    fn formas_por_defecto() {
        let f = formas_pago_por_defecto();
        assert_eq!(f.len(), 9);
        assert_eq!(f[5].vencimientos, [Meses(1), Meses(2), Meses(3)]);
        assert_eq!(f[8].vencimientos.len(), 6);
    }
}
