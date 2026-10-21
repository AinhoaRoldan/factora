//! Tallas y colores (Otros → Configurar → Tallas y colores de FactuCont): catálogo de la
//! empresa, combinaciones de cada artículo, existencias por combinación y códigos de barras
//! compuestos artículo + talla + color.
//!
//! Diferencias intencionadas con FactuCont:
//! - Activar o desactivar tallas, colores o trazabilidad es un indicador reversible: las tablas
//!   existen siempre y no se reestructura la base de datos (ni se pierden datos al desactivar).
//! - Tallas y colores son compatibles con la trazabilidad en la misma empresa.
//! - Un color o una talla en uso por algún artículo no se puede borrar (FactuCont lo permite y
//!   luego muestra un «código de recuperación»).
//! - La talla o el color genéricos son el texto vacío.

use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::articulo::Articulo;
use crate::codigo_barras::digito_control;
use crate::dinero::formato_es;
use crate::informes::{Columna, Informe};
use crate::documento::Documento;
use crate::validacion::{ErroresValidacion, Validador};

/// Longitud máxima del nombre de una talla (como FactuCont).
pub const LONGITUD_TALLA: usize = 4;
const LONGITUD_COLOR: usize = 20;
const LONGITUD_EQUIVALENCIA: usize = 6;
/// Nombre del patrón de códigos de barras que siempre existe y se usa al imprimir.
pub const PATRON_ESTANDAR: &str = "Estándar";

/// Tallas predefinidas de FactuCont (`Empresa.ini`, `[Tallas y colores] Tallas=`).
const TALLAS_FACTUCONT: &str = "00,01,02,03,04,05,06,07,08,09,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,\
28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,48,50,52,54,56,58,60,62,64,S,M,L,XL,XXL";

/// Colores predefinidos de FactuCont (`Colores=`): patrón (0 liso, 1 listas horizontales,
/// 2 listas verticales, 3 cuadros, 4 estampado) + color en BGR (`BBGGRR` si es liso, `BGR` + `BGR`
/// abreviados si es bicolor) + nombre.
const COLORES_FACTUCONT: &[&str] = &[
    "0FFFFFFBlanco", "0EAEAEAPerla", "0C0C0C0Gris", "08F8F8FMarengo", "0000000Negro", "0E9FAFECrudo",
    "0C9EEFCMarfil", "0A5E4F8Beis", "02AC8F5Ocre", "04AA2F0Marrón claro", "00061C1Marrón", "0FFFFA8Celeste",
    "0F1D345Turquesa", "0FF0000Azul", "0B60315Marino", "0FFB0FFRosa claro", "0FF00FFRosa", "0BB00BBVioleta",
    "05A39A8Berenjena", "0693AA3Vino", "08000FFFucsia", "00080FFNaranja", "00000FFRojo", "0485FF7Teja",
    "03358ECCaldera", "00505DAGranate", "000FFFFAmarillo", "035F7EDLimón", "078FEE0Pistacho", "0DEEFC7Verde agua",
    "079FF94Lima", "000FF00Verde", "009A630Verde billar", "0008400Verde oscuro", "1FFF00FListas rojas",
    "1FFF0B0Listas verdes", "1FFF840Listas azules", "3FFF00FCuadros rojos", "3FFF0B0Cuadros verdes",
    "3FFF840Cuadros azules", "400F8FFEstampado",
];

/// Muestra de un color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum PatronColor {
    #[default]
    Liso,
    ListasHorizontales,
    ListasVerticales,
    Cuadros,
    Estampado,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Talla {
    /// Hasta 4 caracteres (S, XL, 38…).
    pub nombre: String,
    /// Equivalencia en los códigos de barras compuestos (p. ej. «38» o «91» para S).
    pub codigo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Color {
    pub nombre: String,
    /// Color principal en `#RRGGBB`.
    pub principal: String,
    /// Segundo color de las muestras bicolores (`#RRGGBB`); vacío en las lisas.
    pub secundario: String,
    pub patron: PatronColor,
    /// Equivalencia en los códigos de barras compuestos (p. ej. «25»).
    pub codigo: String,
}

/// Plantilla de código de barras compuesto: `A` = dígito del código del artículo, `T` = de la
/// talla, `C` = del color; cualquier dígito es un literal fijo. Ejemplo: `AAAAAAAATTCC`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct PatronCodigoBarras {
    pub nombre: String,
    pub plantilla: String,
}

impl Default for PatronCodigoBarras {
    fn default() -> Self {
        Self { nombre: PATRON_ESTANDAR.into(), plantilla: "AAAAAAAATTCC".into() }
    }
}

/// Configuración de tallas, colores y trazabilidad de la empresa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ConfiguracionVariantes {
    pub usar_tallas: bool,
    pub usar_colores: bool,
    /// Lotes y caducidades (alimentación, medicamentos).
    pub usar_trazabilidad: bool,
    /// Tallas de la empresa, en el orden en que se muestran.
    pub tallas: Vec<Talla>,
    pub colores: Vec<Color>,
    /// Patrones de código de barras compuesto, en orden de evaluación; el primero es el Estándar.
    pub patrones: Vec<PatronCodigoBarras>,
}

impl Default for ConfiguracionVariantes {
    fn default() -> Self {
        Self {
            usar_tallas: false,
            usar_colores: false,
            usar_trazabilidad: false,
            tallas: tallas_factucont(),
            colores: colores_factucont(),
            patrones: vec![PatronCodigoBarras::default()],
        }
    }
}

/// Tallas predefinidas: las numéricas se codifican con su número; las de letras, 91, 92…
pub fn tallas_factucont() -> Vec<Talla> {
    let mut letras = 90;
    TALLAS_FACTUCONT
        .split(',')
        .map(|nombre| {
            let codigo = if nombre.bytes().all(|b| b.is_ascii_digit()) {
                nombre.to_string()
            } else {
                letras += 1;
                letras.to_string()
            };
            Talla { nombre: nombre.into(), codigo }
        })
        .collect()
}

/// Colores predefinidos, codificados 01, 02… en su orden.
pub fn colores_factucont() -> Vec<Color> {
    COLORES_FACTUCONT
        .iter()
        .enumerate()
        .filter_map(|(i, texto)| {
            let mut color = color_factucont(texto)?;
            color.codigo = format!("{:02}", i + 1);
            Some(color)
        })
        .collect()
}

/// Interpreta una entrada `Colores=` de `Empresa.ini` (ver [`COLORES_FACTUCONT`]).
pub fn color_factucont(texto: &str) -> Option<Color> {
    let patron = match texto.get(..1)? {
        "0" => PatronColor::Liso,
        "1" => PatronColor::ListasHorizontales,
        "2" => PatronColor::ListasVerticales,
        "3" => PatronColor::Cuadros,
        "4" => PatronColor::Estampado,
        _ => return None,
    };
    let hex = texto.get(1..7)?;
    let nombre = texto.get(7..)?.trim().to_string();
    let bgr = |b: &str, g: &str, r: &str| format!("#{r}{g}{b}");
    let (principal, secundario) = if patron == PatronColor::Liso {
        (bgr(&hex[0..2], &hex[2..4], &hex[4..6]), String::new())
    } else {
        let doble = |c: &str| c.repeat(2);
        let corto = |s: &str| bgr(&doble(&s[0..1]), &doble(&s[1..2]), &doble(&s[2..3]));
        (corto(&hex[0..3]), corto(&hex[3..6]))
    };
    Some(Color { nombre, principal, secundario, patron, codigo: String::new() })
}

fn es_rgb(texto: &str) -> bool {
    texto.len() == 7 && texto.starts_with('#') && texto[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

impl ConfiguracionVariantes {
    /// Normaliza (recorta, pasa a mayúsculas tallas y colores RGB) y valida.
    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        for t in &mut self.tallas {
            t.nombre = t.nombre.trim().to_uppercase();
            t.codigo = t.codigo.trim().to_uppercase();
        }
        for c in &mut self.colores {
            c.nombre = c.nombre.trim().to_string();
            c.codigo = c.codigo.trim().to_uppercase();
            c.principal = c.principal.trim().to_uppercase();
            c.secundario = c.secundario.trim().to_uppercase();
            if c.patron == PatronColor::Liso {
                c.secundario.clear();
            }
        }
        for p in &mut self.patrones {
            p.nombre = p.nombre.trim().to_string();
            p.plantilla = p.plantilla.trim().to_uppercase();
        }

        let mut v = Validador::default();
        let tallas: Vec<&str> = self.tallas.iter().map(|t| t.nombre.as_str()).collect();
        v.exigir(tallas.iter().all(|t| !t.is_empty()), "tallas", "hay tallas sin nombre");
        v.exigir(tallas.iter().all(|t| t.chars().count() <= LONGITUD_TALLA), "tallas", "una talla tiene como máximo 4 caracteres");
        v.exigir(sin_repetidos(tallas.iter().copied()), "tallas", "hay tallas repetidas");
        let colores: Vec<&str> = self.colores.iter().map(|c| c.nombre.as_str()).collect();
        v.exigir(colores.iter().all(|c| !c.is_empty()), "colores", "hay colores sin nombre");
        v.exigir(colores.iter().all(|c| c.chars().count() <= LONGITUD_COLOR), "colores", "un color tiene como máximo 20 caracteres");
        v.exigir(sin_repetidos(colores.iter().map(|c| c.to_lowercase())), "colores", "hay colores repetidos");
        v.exigir(
            self.colores.iter().all(|c| es_rgb(&c.principal) && (c.secundario.is_empty() || es_rgb(&c.secundario))),
            "colores",
            "las muestras se escriben #RRGGBB",
        );
        v.exigir(
            self.colores.iter().all(|c| c.patron == PatronColor::Liso || !c.secundario.is_empty()),
            "colores",
            "un color con listas, cuadros o estampado necesita el segundo color",
        );
        let equivalencia_valida = |c: &str| c.chars().count() <= LONGITUD_EQUIVALENCIA && c.chars().all(|c| c.is_ascii_alphanumeric());
        v.exigir(
            self.tallas.iter().all(|t| equivalencia_valida(&t.codigo)) && self.colores.iter().all(|c| equivalencia_valida(&c.codigo)),
            "equivalencias",
            "las equivalencias de códigos de barras tienen hasta 6 letras o números",
        );
        v.exigir(
            sin_repetidos(self.tallas.iter().map(|t| t.codigo.as_str()).filter(|c| !c.is_empty()))
                && sin_repetidos(self.colores.iter().map(|c| c.codigo.as_str()).filter(|c| !c.is_empty())),
            "equivalencias",
            "hay equivalencias de códigos de barras repetidas",
        );
        v.exigir(
            self.patrones.first().is_some_and(|p| p.nombre == PATRON_ESTANDAR),
            "patrones",
            "el primer patrón es siempre el Estándar",
        );
        v.exigir(sin_repetidos(self.patrones.iter().map(|p| p.nombre.as_str())), "patrones", "hay patrones repetidos");
        for p in &self.patrones {
            if let Err(e) = p.comprobar() {
                v.error("patrones", format!("patrón {}: {e}", p.nombre));
            }
        }
        v.resultado(self)
    }

    pub fn talla(&self, nombre: &str) -> Option<&Talla> {
        self.tallas.iter().find(|t| t.nombre.eq_ignore_ascii_case(nombre))
    }

    pub fn color(&self, nombre: &str) -> Option<&Color> {
        self.colores.iter().find(|c| c.nombre.eq_ignore_ascii_case(nombre))
    }

    /// Usa tallas o colores.
    pub fn usa_variantes(&self) -> bool {
        self.usar_tallas || self.usar_colores
    }

    /// Código de barras compuesto de una combinación con el patrón Estándar. Si el patrón no es
    /// aplicable (el código o las equivalencias no caben), el código del artículo.
    pub fn codigo_compuesto(&self, codigo_articulo: &str, talla: &str, color: &str) -> String {
        let equivalencia_talla = self.talla(talla.trim()).map(|t| t.codigo.as_str()).unwrap_or_default();
        let equivalencia_color = self.color(color.trim()).map(|c| c.codigo.as_str()).unwrap_or_default();
        let estandar = self.patrones.first().cloned().unwrap_or_default();
        estandar.componer(codigo_articulo, equivalencia_talla, equivalencia_color).unwrap_or_else(|_| codigo_articulo.to_string())
    }
}

fn sin_repetidos<T: std::hash::Hash + Eq>(valores: impl Iterator<Item = T>) -> bool {
    let mut vistos = HashSet::new();
    valores.into_iter().all(|v| vistos.insert(v))
}

// ---------------------------------------------------------------- Códigos de barras compuestos

/// Partes leídas de un código de barras compuesto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LecturaPatron {
    pub patron: String,
    /// Dígitos del artículo tal como van en el código (con los ceros de relleno).
    pub articulo: String,
    pub talla: String,
    pub color: String,
}

impl PatronCodigoBarras {
    fn posiciones(&self, letra: char) -> usize {
        self.plantilla.chars().filter(|c| *c == letra).count()
    }

    /// La plantilla solo lleva A, T, C o dígitos, con al menos una A.
    pub fn comprobar(&self) -> Result<(), String> {
        if self.nombre.is_empty() {
            return Err("falta el nombre".into());
        }
        if !self.plantilla.chars().all(|c| matches!(c, 'A' | 'T' | 'C') || c.is_ascii_digit()) {
            return Err("la plantilla solo admite A (artículo), T (talla), C (color) y dígitos fijos".into());
        }
        if self.posiciones('A') == 0 {
            return Err("la plantilla necesita alguna A para el código del artículo".into());
        }
        if self.plantilla.chars().count() > 20 {
            return Err("la plantilla tiene como máximo 20 posiciones".into());
        }
        Ok(())
    }

    /// Compone el código: el artículo y las equivalencias se rellenan con ceros a la izquierda
    /// hasta sus posiciones. Si queda en 12 dígitos se añade el control y es un EAN-13.
    pub fn componer(&self, articulo: &str, talla: &str, color: &str) -> Result<String, String> {
        let rellenar = |valor: &str, letra: char, que: &str| {
            let ancho = self.posiciones(letra);
            if valor.chars().count() > ancho {
                Err(format!("{que} «{valor}» no cabe en {ancho} posiciones del patrón {}", self.nombre))
            } else {
                Ok(format!("{valor:0>ancho$}").chars().collect::<Vec<_>>())
            }
        };
        let partes = [
            ('A', rellenar(articulo.trim(), 'A', "el código del artículo")?),
            ('T', rellenar(talla, 'T', "la equivalencia de la talla")?),
            ('C', rellenar(color, 'C', "la equivalencia del color")?),
        ];
        let mut indices = [0usize; 3];
        let codigo: String = self
            .plantilla
            .chars()
            .map(|c| match partes.iter().position(|(l, _)| *l == c) {
                Some(p) => {
                    indices[p] += 1;
                    partes[p].1[indices[p] - 1]
                }
                None => c,
            })
            .collect();
        Ok(if codigo.len() == 12 && codigo.bytes().all(|b| b.is_ascii_digit()) {
            format!("{codigo}{}", digito_control(&codigo))
        } else {
            codigo
        })
    }

    /// Separa un código leído según la plantilla (admite el dígito de control EAN-13 de más).
    pub fn leer(&self, codigo: &str) -> Option<LecturaPatron> {
        let codigo = codigo.trim();
        let largo = self.plantilla.chars().count();
        let codigo = if codigo.len() == largo + 1 && largo == 12 && codigo.bytes().all(|b| b.is_ascii_digit()) {
            let (datos, control) = codigo.split_at(12);
            if control.as_bytes()[0] - b'0' != digito_control(datos) {
                return None;
            }
            datos
        } else {
            codigo
        };
        if codigo.chars().count() != largo {
            return None;
        }
        let mut partes = [String::new(), String::new(), String::new()];
        for (p, c) in self.plantilla.chars().zip(codigo.chars()) {
            match p {
                'A' => partes[0].push(c),
                'T' => partes[1].push(c),
                'C' => partes[2].push(c),
                fijo if fijo != c => return None,
                _ => {}
            }
        }
        let [articulo, talla, color] = partes;
        Some(LecturaPatron { patron: self.nombre.clone(), articulo, talla, color })
    }
}

/// Compara una equivalencia leída (con ceros de relleno) con la configurada.
pub fn misma_equivalencia(leida: &str, configurada: &str) -> bool {
    if configurada.is_empty() {
        return leida.chars().all(|c| c == '0');
    }
    leida.eq_ignore_ascii_case(configurada)
        || (leida.len() > configurada.len()
            && leida[..leida.len() - configurada.len()].chars().all(|c| c == '0')
            && leida[leida.len() - configurada.len()..].eq_ignore_ascii_case(configurada))
}

/// Candidatos a código de artículo para los dígitos leídos: tal cual y sin los ceros de relleno.
pub fn candidatos_articulo(leido: &str) -> Vec<String> {
    let mut candidatos = vec![leido.to_string()];
    let sin_ceros = leido.trim_start_matches('0');
    if !sin_ceros.is_empty() && sin_ceros != leido {
        candidatos.push(sin_ceros.to_string());
    }
    candidatos
}

// ---------------------------------------------------------------- Combinaciones de un artículo

/// Existencias iniciales y mínimas de una combinación talla × color.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Combinacion {
    /// Vacía = talla genérica.
    pub talla: String,
    /// Vacío = color genérico.
    pub color: String,
    pub existencias_iniciales: Decimal,
    pub existencias_minimas: Decimal,
}

/// Tallas y colores en uso de un artículo y sus combinaciones.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct VariantesArticulo {
    /// Tallas en uso (vacío = solo la genérica).
    pub tallas: Vec<String>,
    /// Colores en uso (vacío = solo el genérico).
    pub colores: Vec<String>,
    /// Una por cada talla × color en uso (las genéricas cuentan como una); se completan al validar.
    pub combinaciones: Vec<Combinacion>,
}

impl VariantesArticulo {
    /// El artículo usa tallas o colores (solo con las genéricas equivale a no usarlos).
    pub fn activas(&self) -> bool {
        !self.tallas.is_empty() || !self.colores.is_empty()
    }

    /// Combinación (talla, color) en uso.
    pub fn admite(&self, talla: &str, color: &str) -> bool {
        let en = |lista: &[String], valor: &str| {
            if lista.is_empty() { valor.is_empty() } else { lista.iter().any(|v| v.eq_ignore_ascii_case(valor)) }
        };
        en(&self.tallas, talla) && en(&self.colores, color)
    }

    /// Normaliza con los nombres de la configuración, genera todas las combinaciones (conservando
    /// las existencias de las que ya había) y valida.
    pub fn validar(mut self, config: &ConfiguracionVariantes) -> Result<Self, ErroresValidacion> {
        let mut v = Validador::default();
        let mut tallas = Vec::new();
        for t in self.tallas.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
            match config.talla(t) {
                Some(talla) if !tallas.contains(&talla.nombre) => tallas.push(talla.nombre.clone()),
                Some(_) => {}
                None => v.error("tallas", format!("la talla «{t}» no está en la lista de la empresa")),
            }
        }
        let mut colores = Vec::new();
        for c in self.colores.iter().map(|c| c.trim()).filter(|c| !c.is_empty()) {
            match config.color(c) {
                Some(color) if !colores.contains(&color.nombre) => colores.push(color.nombre.clone()),
                Some(_) => {}
                None => v.error("colores", format!("el color «{c}» no está en la lista de la empresa")),
            }
        }
        // Las tallas y colores van en el orden de la configuración.
        tallas.sort_by_key(|t| config.tallas.iter().position(|x| &x.nombre == t));
        colores.sort_by_key(|c| config.colores.iter().position(|x| &x.nombre == c));
        v.exigir(
            self.combinaciones.iter().all(|c| c.existencias_minimas >= Decimal::ZERO),
            "combinaciones",
            "las existencias mínimas no pueden ser negativas",
        );
        let anteriores = std::mem::take(&mut self.combinaciones);
        let ejes = |lista: &[String]| if lista.is_empty() { vec![String::new()] } else { lista.to_vec() };
        for talla in ejes(&tallas) {
            for color in ejes(&colores) {
                let previa = anteriores
                    .iter()
                    .find(|c| c.talla.trim().eq_ignore_ascii_case(&talla) && c.color.trim().eq_ignore_ascii_case(&color));
                self.combinaciones.push(Combinacion {
                    talla: talla.clone(),
                    color: color.clone(),
                    existencias_iniciales: previa.map(|c| c.existencias_iniciales).unwrap_or_default(),
                    existencias_minimas: previa.map(|c| c.existencias_minimas).unwrap_or_default(),
                });
            }
        }
        self.tallas = tallas;
        self.colores = colores;
        v.resultado(self)
    }

    pub fn total_iniciales(&self) -> Decimal {
        self.combinaciones.iter().map(|c| c.existencias_iniciales).sum()
    }

    pub fn total_minimas(&self) -> Decimal {
        self.combinaciones.iter().map(|c| c.existencias_minimas).sum()
    }
}

// ---------------------------------------------------------------- Existencias y consumo por variante

/// Movimiento de almacén de una línea: artículo, talla, color, lote y cantidad con signo.
#[derive(Debug, Clone, PartialEq)]
pub struct MovimientoLinea<'a> {
    pub documento: &'a Documento,
    pub articulo_id: i64,
    pub talla: &'a str,
    pub color: &'a str,
    pub lote: &'a str,
    pub caducidad: Option<NaiveDate>,
    pub cantidad: Decimal,
}

/// Movimientos de almacén de los documentos (las mismas líneas que `Documento::movimientos_stock`).
pub fn movimientos(documentos: &[Documento]) -> Vec<MovimientoLinea<'_>> {
    documentos
        .iter()
        .flat_map(|d| {
            let signo = Decimal::from(d.signo_stock());
            d.datos.lineas.iter().filter(move |l| !signo.is_zero() && l.mueve_stock && !l.comentario).filter_map(move |l| {
                Some(MovimientoLinea {
                    documento: d,
                    articulo_id: l.articulo_id?,
                    talla: &l.talla,
                    color: &l.color,
                    lote: &l.lote,
                    caducidad: l.caducidad,
                    cantidad: l.cantidad * signo,
                })
            })
        })
        .collect()
}

/// Existencias de una combinación de un artículo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ExistenciaVariante {
    pub articulo_id: i64,
    pub codigo: String,
    pub descripcion: String,
    pub familia: String,
    pub talla: String,
    pub color: String,
    pub iniciales: Decimal,
    pub entradas: Decimal,
    pub salidas: Decimal,
    pub existencias: Decimal,
    pub minimas: Decimal,
    /// La combinación no está en uso en el artículo (movimientos de líneas sin talla o color, o
    /// de combinaciones que se quitaron).
    pub fuera_de_uso: bool,
}

impl ExistenciaVariante {
    pub fn bajo_minimos(&self) -> bool {
        self.existencias < self.minimas
    }
}

fn clave(texto: &str) -> String {
    texto.trim().to_lowercase()
}

/// Existencias por combinación de los artículos con tallas o colores: las iniciales de cada
/// combinación más los movimientos de las líneas con esa talla y color. Los movimientos de
/// combinaciones que no están en uso salen en filas propias para que el total cuadre.
pub fn existencias_variantes(articulos: &[(Articulo, VariantesArticulo)], documentos: &[Documento]) -> Vec<ExistenciaVariante> {
    /// Entradas y salidas de una combinación, con la talla y el color tal como se escribieron.
    #[derive(Default)]
    struct Suma {
        entradas: Decimal,
        salidas: Decimal,
        talla: String,
        color: String,
    }
    let mut sumas: BTreeMap<(i64, String, String), Suma> = BTreeMap::new();
    for m in movimientos(documentos) {
        let e = sumas.entry((m.articulo_id, clave(m.talla), clave(m.color))).or_insert_with(|| Suma {
            talla: m.talla.trim().to_string(),
            color: m.color.trim().to_string(),
            ..Default::default()
        });
        if m.cantidad >= Decimal::ZERO { e.entradas += m.cantidad } else { e.salidas -= m.cantidad }
    }
    let mut filas = Vec::new();
    for (articulo, variantes) in articulos.iter().filter(|(_, v)| v.activas()) {
        let fila = |talla: &str, color: &str, iniciales, minimas, fuera_de_uso| {
            let (entradas, salidas) = sumas
                .get(&(articulo.id, clave(talla), clave(color)))
                .map(|s| (s.entradas, s.salidas))
                .unwrap_or_default();
            ExistenciaVariante {
                articulo_id: articulo.id,
                codigo: articulo.datos.codigo.clone(),
                descripcion: articulo.datos.descripcion.clone(),
                familia: articulo.datos.familia.clone(),
                talla: talla.into(),
                color: color.into(),
                iniciales,
                entradas,
                salidas,
                existencias: iniciales + entradas - salidas,
                minimas,
                fuera_de_uso,
            }
        };
        for c in &variantes.combinaciones {
            filas.push(fila(&c.talla, &c.color, c.existencias_iniciales, c.existencias_minimas, false));
        }
        for ((id, _, _), suma) in sumas.range((articulo.id, String::new(), String::new())..) {
            if *id != articulo.id {
                break;
            }
            let (talla, color) = (&suma.talla, &suma.color);
            if !variantes.combinaciones.iter().any(|c| clave(&c.talla) == clave(talla) && clave(&c.color) == clave(color)) {
                filas.push(fila(talla, color, Decimal::ZERO, Decimal::ZERO, true));
            }
        }
    }
    filas
}

/// Texto de una talla o color en listados internos (la genérica se nombra).
pub fn nombre_variante(valor: &str, generico: &str) -> String {
    if valor.is_empty() { generico.into() } else { valor.into() }
}

// ---------------------------------------------------------------- Informes

pub(crate) fn columnas(definicion: &[(&str, bool)]) -> Vec<Columna> {
    definicion.iter().map(|(t, n)| Columna { titulo: (*t).into(), numerica: *n }).collect()
}

pub(crate) fn periodo(desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> String {
    let f = |d: NaiveDate| d.format("%d/%m/%Y").to_string();
    match (desde, hasta) {
        (Some(d), Some(h)) => format!("Del {} al {}", f(d), f(h)),
        (Some(d), None) => format!("Desde el {}", f(d)),
        (None, Some(h)) => format!("Hasta el {}", f(h)),
        (None, None) => "Todas las fechas".into(),
    }
}

/// Listado de existencias con desglose por talla y color (cada combinación como un artículo).
pub fn informe_existencias_variantes(filas: &[ExistenciaVariante], subtitulo: &str) -> Informe {
    Informe {
        titulo: "Existencias por talla y color".into(),
        subtitulo: subtitulo.into(),
        columnas: columnas(&[
            ("Código", false),
            ("Descripción", false),
            ("Talla", false),
            ("Color", false),
            ("Existencias", true),
            ("Mínimo", true),
        ]),
        filas: filas
            .iter()
            .map(|f| {
                vec![
                    f.codigo.clone(),
                    f.descripcion.clone(),
                    nombre_variante(&f.talla, "Genérica"),
                    nombre_variante(&f.color, "Genérico"),
                    formato_es(f.existencias.normalize()),
                    formato_es(f.minimas.normalize()),
                ]
            })
            .collect(),
        totales: Some(vec![
            format!("{} combinaciones", filas.len()),
            String::new(),
            String::new(),
            String::new(),
            formato_es(filas.iter().map(|f| f.existencias).sum::<Decimal>().normalize()),
            String::new(),
        ]),
    }
}

/// Consumo de artículos con desglose por talla y color: entradas, salidas y balance del periodo.
pub fn informe_consumo_variantes(filas: &[ExistenciaVariante], desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Informe {
    let filas: Vec<_> = filas.iter().filter(|f| !f.entradas.is_zero() || !f.salidas.is_zero()).collect();
    let suma = |f: fn(&ExistenciaVariante) -> Decimal| formato_es(filas.iter().map(|x| f(x)).sum::<Decimal>().normalize());
    Informe {
        titulo: "Consumo por talla y color".into(),
        subtitulo: periodo(desde, hasta),
        columnas: columnas(&[
            ("Código", false),
            ("Descripción", false),
            ("Talla", false),
            ("Color", false),
            ("Entradas", true),
            ("Salidas", true),
            ("Balance", true),
        ]),
        filas: filas
            .iter()
            .map(|f| {
                vec![
                    f.codigo.clone(),
                    f.descripcion.clone(),
                    nombre_variante(&f.talla, "Genérica"),
                    nombre_variante(&f.color, "Genérico"),
                    formato_es(f.entradas.normalize()),
                    formato_es(f.salidas.normalize()),
                    formato_es((f.entradas - f.salidas).normalize()),
                ]
            })
            .collect(),
        totales: Some(vec![
            "Total".into(),
            String::new(),
            String::new(),
            String::new(),
            suma(|f| f.entradas),
            suma(|f| f.salidas),
            suma(|f| f.entradas - f.salidas),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::articulo::DatosArticulo;
    use crate::documento::{DatosDocumento, Estado, Linea, TipoDocumento};

    #[test]
    fn listas_predefinidas_de_factucont() {
        let c = ConfiguracionVariantes::default();
        assert!(!c.usar_tallas && !c.usar_colores && !c.usar_trazabilidad, "por omisión no se usan");
        assert_eq!(c.tallas.len(), 61);
        assert_eq!(c.talla("38").unwrap().codigo, "38");
        assert_eq!(c.talla("s").unwrap().codigo, "91");
        assert_eq!(c.talla("XXL").unwrap().codigo, "95");
        assert_eq!(c.colores.len(), 41);
        let azul = c.color("azul").unwrap();
        assert_eq!((azul.principal.as_str(), azul.patron), ("#0000FF", PatronColor::Liso));
        assert_eq!(c.color("Granate").unwrap().codigo, "26");
        let listas = c.color("Listas rojas").unwrap();
        assert_eq!((listas.principal.as_str(), listas.secundario.as_str(), listas.patron), ("#FFFFFF", "#FF0000", PatronColor::ListasHorizontales));
        assert_eq!(c.color("Estampado").unwrap().patron, PatronColor::Estampado);
        assert!(c.clone().validar().is_ok());
    }

    #[test]
    fn valida_tallas_colores_y_patrones() {
        let mut c = ConfiguracionVariantes::default();
        c.tallas.push(Talla { nombre: "XXXXL".into(), codigo: "99".into() });
        c.tallas.push(Talla { nombre: "s".into(), codigo: "".into() });
        c.colores.push(Color { nombre: "azul".into(), principal: "rojo".into(), ..Default::default() });
        c.patrones.insert(0, PatronCodigoBarras { nombre: "Otro".into(), plantilla: "AAXX".into() });
        let campos: Vec<_> = c.validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["tallas", "tallas", "colores", "colores", "patrones", "patrones"]);
    }

    #[test]
    fn compone_y_lee_el_codigo_de_ejemplo_de_la_ayuda() {
        let p = PatronCodigoBarras::default();
        let codigo = p.componer("826710", "38", "25").unwrap();
        assert_eq!(&codigo[..12], "008267103825", "ejemplo de la ayuda de FactuCont");
        assert_eq!(codigo.len(), 13, "12 dígitos: se añade el control EAN-13");
        let leido = p.leer(&codigo).unwrap();
        assert_eq!((leido.articulo.as_str(), leido.talla.as_str(), leido.color.as_str()), ("00826710", "38", "25"));
        assert_eq!(p.leer("008267103825").unwrap().articulo, "00826710", "sin control también");
        let mut malo = codigo.clone();
        malo.replace_range(12.., "0");
        assert!(codigo.ends_with('0') || p.leer(&malo).is_none(), "control incorrecto");
        assert!(p.componer("123456789", "38", "25").is_err(), "no cabe");
        assert_eq!(candidatos_articulo("00826710"), ["00826710", "826710"]);
        assert!(misma_equivalencia("05", "5") && misma_equivalencia("91", "91") && !misma_equivalencia("15", "5"));
        assert!(misma_equivalencia("00", ""), "la genérica va con ceros");
    }

    #[test]
    fn plantilla_con_literales_y_letras() {
        let p = PatronCodigoBarras { nombre: "Tienda".into(), plantilla: "9AAAATC".into() };
        assert_eq!(p.componer("AB", "S", "1").unwrap(), "900ABS1");
        assert_eq!(p.leer("900ABS1").unwrap().articulo, "00AB");
        assert!(p.leer("800ABS1").is_none(), "el literal no coincide");
        assert!(PatronCodigoBarras { nombre: "x".into(), plantilla: "TTCC".into() }.comprobar().is_err());
    }

    #[test]
    fn combinaciones_del_articulo() {
        let config = ConfiguracionVariantes { usar_tallas: true, usar_colores: true, ..Default::default() };
        let v = VariantesArticulo {
            tallas: vec!["m".into(), "S".into()],
            colores: vec!["azul".into()],
            combinaciones: vec![Combinacion { talla: "S".into(), color: "Azul".into(), existencias_iniciales: dec!(5), existencias_minimas: dec!(2) }],
        };
        let v = v.validar(&config).unwrap();
        assert_eq!(v.tallas, ["S", "M"], "en el orden de la empresa");
        assert_eq!(v.combinaciones.len(), 2);
        assert_eq!(v.combinaciones[0].existencias_iniciales, dec!(5), "conserva las existencias");
        assert_eq!(v.total_iniciales(), dec!(5));
        assert!(v.admite("s", "AZUL") && !v.admite("S", "") && !v.admite("L", "Azul"));

        let solo_tallas = VariantesArticulo { tallas: vec!["38".into(), "39".into()], ..Default::default() }.validar(&config).unwrap();
        assert_eq!(solo_tallas.combinaciones.iter().map(|c| c.color.as_str()).collect::<Vec<_>>(), ["", ""], "color genérico");
        assert!(solo_tallas.admite("38", ""));
        assert!(!VariantesArticulo::default().activas());

        let mal = VariantesArticulo { tallas: vec!["ZZ".into()], ..Default::default() };
        assert_eq!(mal.validar(&config).unwrap_err().0[0].campo, "tallas");
    }

    fn documento(tipo: TipoDocumento, lineas: Vec<Linea>) -> Documento {
        let mut datos = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 10, 1).unwrap());
        datos.lineas = lineas;
        Documento {
            id: 1,
            ejercicio: 2026,
            numero: Some(1),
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

    fn linea(talla: &str, color: &str, cantidad: Decimal) -> Linea {
        Linea { articulo_id: Some(1), talla: talla.into(), color: color.into(), cantidad, ..Default::default() }
    }

    #[test]
    fn existencias_por_combinacion() {
        let config = ConfiguracionVariantes { usar_tallas: true, ..Default::default() };
        let articulo = Articulo {
            id: 1,
            datos: DatosArticulo { codigo: "CAM".into(), descripcion: "Camisa".into(), ..Default::default() },
            existencias: Decimal::ZERO,
        };
        let variantes = VariantesArticulo {
            tallas: vec!["S".into(), "M".into()],
            combinaciones: vec![Combinacion { talla: "S".into(), existencias_iniciales: dec!(10), existencias_minimas: dec!(4), ..Default::default() }],
            ..Default::default()
        }
        .validar(&config)
        .unwrap();
        let docs = [
            documento(TipoDocumento::Gasto, vec![linea("M", "", dec!(6))]),
            documento(TipoDocumento::Factura, vec![linea("s", "", dec!(7)), linea("", "", dec!(1))]),
            documento(TipoDocumento::Presupuesto, vec![linea("S", "", dec!(100))]),
        ];
        let filas = existencias_variantes(&[(articulo, variantes)], &docs);
        let resumen: Vec<_> = filas.iter().map(|f| (f.talla.as_str(), f.existencias, f.bajo_minimos(), f.fuera_de_uso)).collect();
        assert_eq!(resumen, [("S", dec!(3), true, false), ("M", dec!(6), false, false), ("", dec!(-1), true, true)]);
        assert_eq!(filas[0].salidas, dec!(7));
    }
}
