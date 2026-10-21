//! Tallas, colores y trazabilidad de FactuCont (comprobado con la demo, `docs/hallazgos-demo.md`):
//!
//! - `Empresa.ini`: `[Tallas y colores]` (`Usar tallas`, `Usar colores`, listas `Tallas` y
//!   `Colores`), `[Trazabilidad] Habilitar` y `[CB de tallas y colores]` (patrones de código de
//!   barras con sus equivalencias: `Nombre n`, `Patrón n`, `Tallas FC n`/`Tallas CB n`,
//!   `Colores FC n`/`Colores CB n`).
//! - Un color se identifica por 7 caracteres: patrón (0 liso, 1-4 listas, cuadros, estampado) y
//!   el color en BGR, los mismos con que empieza su entrada de `Colores=` (`00000FFRojo`).
//! - `TALLASYC` (`CTC` C25, `STOCK`, `STOCKMIN`): una fila por combinación del artículo, también
//!   las genéricas. `CTC` = código del artículo (14) + talla (4) + color (7); la talla genérica es
//!   `####` y el color genérico `#######`.
//! - Al usar tallas y colores, `CONTENI` gana la columna `CTC` (igual que la de `TALLASYC`).
//! - `TRAZABIL` (`CODIGO`, `LOTE` C10, `CADUCIDAD`, `STOCK`): existencias por lote. Al habilitar
//!   la trazabilidad se crea el lote `AA-0000` con caducidad 01/01/1000 (= sin caducidad) con las
//!   existencias que tenía cada artículo, y `CONTENI` gana `LOTE` y `CADUCIDAD`, con ese mismo lote
//!   en todas las líneas que ya había.
//! - FactuCont no deja usar a la vez tallas y colores y trazabilidad (Factora sí).

use std::collections::HashMap;

use chrono::NaiveDate;
use factora_app::{CombinacionFactuCont, LoteFactuCont};
use factora_core::variantes::{
    Color, ConfiguracionVariantes, PATRON_ESTANDAR, PatronCodigoBarras, PatronColor, Talla, color_factucont,
};

use crate::dbf::Fila;
use crate::ini::Ini;

/// Longitud del código de artículo dentro de `CTC`.
const ANCHO_ARTICULO: usize = 14;
const ANCHO_TALLA: usize = 4;
const ANCHO_COLOR: usize = 7;
/// Caducidad que FactuCont pone a los lotes sin caducidad.
const SIN_CADUCIDAD: Option<NaiveDate> = NaiveDate::from_ymd_opt(1000, 1, 1);
/// Longitud máxima del nombre de un color en Factora.
const LONGITUD_COLOR: usize = 20;

/// Configuración de tallas y colores que se va completando con lo que usan las tablas.
#[derive(Debug, Clone)]
pub struct Variantes {
    configuracion: ConfiguracionVariantes,
    /// Código de FactuCont de cada color (7 caracteres, en mayúsculas) → nombre.
    colores: HashMap<String, String>,
    usa_tallas: bool,
    usa_colores: bool,
    usa_trazabilidad: bool,
    /// Lo que no se ha podido traer tal cual.
    pub avisos: Vec<String>,
}

impl Default for Variantes {
    /// Las listas que trae FactuCont, sin usar nada.
    fn default() -> Self {
        Self::desde_ini(&Ini::default())
    }
}

/// Código de FactuCont de un color (inverso de [`color_factucont`]).
pub fn codigo_color(color: &Color) -> String {
    let rgb = |c: &str| c.trim_start_matches('#').to_uppercase();
    let (principal, secundario) = (rgb(&color.principal), rgb(&color.secundario));
    let parte = |c: &str, i: usize| c.get(i..i + 2).unwrap_or("00").to_string();
    let patron = match color.patron {
        PatronColor::Liso => '0',
        PatronColor::ListasHorizontales => '1',
        PatronColor::ListasVerticales => '2',
        PatronColor::Cuadros => '3',
        PatronColor::Estampado => '4',
    };
    if color.patron == PatronColor::Liso {
        format!("{patron}{}{}{}", parte(&principal, 4), parte(&principal, 2), parte(&principal, 0))
    } else {
        let corto = |c: &str| [4, 2, 0].map(|i| parte(c, i)[..1].to_string()).concat();
        format!("{patron}{}{}", corto(&principal), corto(&secundario))
    }
}

/// Lista de equivalencias de un patrón (`Tallas FC n` + `Tallas CB n`) sin la genérica (`####`).
fn equivalencias(ini: &Ini, que: &str, n: usize) -> HashMap<String, String> {
    let nombres = ini.lista("CB de tallas y colores", &format!("{que} FC {n}"));
    let codigos = ini.lista("CB de tallas y colores", &format!("{que} CB {n}"));
    nombres
        .into_iter()
        .zip(codigos)
        .filter(|(nombre, _)| !nombre.starts_with('#'))
        .map(|(nombre, codigo)| (nombre.trim().to_uppercase(), codigo.trim().to_string()))
        .collect()
}

impl Variantes {
    /// Lee `Empresa.ini`; sin listas, las de FactuCont recién instalado.
    pub fn desde_ini(ini: &Ini) -> Self {
        let mut v = Self {
            configuracion: ConfiguracionVariantes::default(),
            colores: HashMap::new(),
            usa_tallas: ini.si_no("Tallas y colores", "Usar tallas").unwrap_or(false),
            usa_colores: ini.si_no("Tallas y colores", "Usar colores").unwrap_or(false),
            usa_trazabilidad: ini.si_no("Trazabilidad", "Habilitar").unwrap_or(false),
            avisos: Vec::new(),
        };
        let tallas = ini.lista("Tallas y colores", "Tallas");
        let colores = ini.lista("Tallas y colores", "Colores");
        let con_cb = ini.valor("CB de tallas y colores", "Nombre 1").is_some();
        if !tallas.is_empty() {
            v.configuracion.tallas = Vec::new();
            for t in tallas {
                v.anadir_talla(&t);
            }
        }
        if !colores.is_empty() {
            v.configuracion.colores = Vec::new();
            for texto in colores {
                match color_factucont(&texto) {
                    Some(color) => {
                        let codigo = texto.get(..ANCHO_COLOR).unwrap_or_default().to_uppercase();
                        v.anadir_color(&codigo, color);
                    }
                    None => v.avisos.push(format!("Color de FactuCont no reconocido: «{texto}»")),
                }
            }
        }
        for c in &v.configuracion.colores {
            v.colores.entry(codigo_color(c)).or_insert_with(|| c.nombre.clone());
        }
        if con_cb {
            v.patrones(ini);
        }
        v
    }

    fn anadir_talla(&mut self, nombre: &str) -> String {
        let nombre: String = nombre.trim().to_uppercase().chars().take(ANCHO_TALLA).collect();
        if !nombre.is_empty() && self.configuracion.talla(&nombre).is_none() {
            let codigo = if nombre.bytes().all(|b| b.is_ascii_digit()) { nombre.clone() } else { String::new() };
            self.configuracion.tallas.push(Talla { nombre: nombre.clone(), codigo });
        }
        nombre
    }

    /// Añade el color (si no hay otro con el mismo nombre) y devuelve su nombre.
    fn anadir_color(&mut self, codigo: &str, mut color: Color) -> String {
        color.nombre = color.nombre.chars().take(LONGITUD_COLOR).collect::<String>().trim().to_string();
        let nombre = match self.configuracion.color(&color.nombre) {
            Some(existente) => existente.nombre.clone(),
            None => {
                color.codigo.clear();
                self.configuracion.colores.push(color.clone());
                color.nombre
            }
        };
        self.colores.entry(codigo.to_uppercase()).or_insert_with(|| nombre.clone());
        nombre
    }

    /// Patrones de códigos de barras y equivalencias del primero (el Estándar); Factora tiene una
    /// sola equivalencia por talla y por color.
    fn patrones(&mut self, ini: &Ini) {
        let mut patrones = Vec::new();
        for n in 1.. {
            let Some(nombre) = ini.valor("CB de tallas y colores", &format!("Nombre {n}")) else { break };
            let nombre = if n == 1 { PATRON_ESTANDAR.to_string() } else { nombre.trim().to_string() };
            let plantilla = ini.valor("CB de tallas y colores", &format!("Patrón {n}")).unwrap_or_default().trim().to_uppercase();
            let patron = PatronCodigoBarras { nombre, plantilla };
            match patron.comprobar() {
                Ok(()) => patrones.push(patron),
                Err(e) if n == 1 => self.avisos.push(format!("Patrón de códigos de barras Estándar: {e}; se usa el de omisión")),
                Err(e) => self.avisos.push(format!("Patrón de códigos de barras {}: {e}; no se importa", patron.nombre)),
            }
        }
        if patrones.first().is_none_or(|p| p.nombre != PATRON_ESTANDAR) {
            patrones.insert(0, PatronCodigoBarras::default());
        }
        if patrones.len() > 1 {
            self.avisos.push("Códigos de barras: solo se importan las equivalencias de tallas y colores del patrón Estándar".into());
        }
        self.configuracion.patrones = patrones;
        let tallas = equivalencias(ini, "Tallas", 1);
        for t in &mut self.configuracion.tallas {
            if let Some(codigo) = tallas.get(&t.nombre.to_uppercase()) {
                t.codigo.clone_from(codigo);
            }
        }
        let colores = equivalencias(ini, "Colores", 1);
        for c in &mut self.configuracion.colores {
            c.codigo = colores.get(&codigo_color(c)).cloned().unwrap_or_default();
        }
    }

    /// (artículo, talla, color) de un `CTC`; vacíos los genéricos. Las tallas y los colores que no
    /// están en las listas de la empresa (borrados después de usarlos) se añaden.
    pub fn partir(&mut self, ctc: &str) -> (String, String, String) {
        let caracteres: Vec<char> = ctc.chars().collect();
        let tramo = |desde: usize, ancho: usize| -> String { caracteres.iter().skip(desde).take(ancho).collect() };
        let articulo = tramo(0, ANCHO_ARTICULO).trim().to_string();
        let talla_cruda = tramo(ANCHO_ARTICULO, ANCHO_TALLA);
        let color_crudo = tramo(ANCHO_ARTICULO + ANCHO_TALLA, ANCHO_COLOR).trim().to_uppercase();
        let talla = if talla_cruda.trim().is_empty() || talla_cruda.starts_with('#') {
            String::new()
        } else {
            self.usa_tallas = true;
            self.anadir_talla(&talla_cruda)
        };
        let color = if color_crudo.is_empty() || color_crudo.starts_with('#') {
            String::new()
        } else {
            self.usa_colores = true;
            match self.colores.get(&color_crudo) {
                Some(nombre) => nombre.clone(),
                None => {
                    let nombre = format!("Color {color_crudo}");
                    self.avisos.push(format!("El color {color_crudo} no está en la lista de FactuCont: se añade como «{nombre}»"));
                    let color = color_factucont(&format!("{color_crudo}{nombre}"))
                        .unwrap_or(Color { nombre: nombre.clone(), principal: "#000000".into(), ..Default::default() });
                    self.anadir_color(&color_crudo, color)
                }
            }
        };
        (articulo, talla, color)
    }

    /// Hay lotes en `TRAZABIL`.
    pub fn usar_trazabilidad(&mut self) {
        self.usa_trazabilidad = true;
    }

    /// Algo de la empresa usa tallas, colores o trazabilidad.
    pub fn en_uso(&self) -> bool {
        self.usa_tallas || self.usa_colores || self.usa_trazabilidad
    }

    /// Configuración final. Si las equivalencias de códigos de barras no son válidas en Factora
    /// (repetidas, demasiado largas) se descartan y se avisa.
    pub fn configuracion(&mut self) -> ConfiguracionVariantes {
        let mut c = self.configuracion.clone();
        c.usar_tallas = self.usa_tallas;
        c.usar_colores = self.usa_colores;
        c.usar_trazabilidad = self.usa_trazabilidad;
        if c.clone().validar().is_err() {
            c.tallas.iter_mut().for_each(|t| t.codigo.clear());
            c.colores.iter_mut().for_each(|x| x.codigo.clear());
            c.patrones.truncate(1);
            self.avisos.push("Las equivalencias de códigos de barras de tallas y colores no son válidas en Factora: no se importan".into());
        }
        c
    }
}

/// Fila de `TALLASYC`.
pub fn combinacion(fila: &Fila, variantes: &mut Variantes) -> Option<CombinacionFactuCont> {
    let (articulo, talla, color) = variantes.partir(fila.crudo("CTC"));
    (!articulo.is_empty()).then(|| CombinacionFactuCont {
        articulo,
        talla,
        color,
        existencias: fila.decimal("STOCK"),
        minimas: fila.decimal("STOCKMIN"),
    })
}

/// Caducidad de una fila (`TRAZABIL` o `CONTENI`); la de los lotes sin caducidad es `None`.
pub fn caducidad(fila: &Fila) -> Option<chrono::NaiveDate> {
    fila.fecha("CADUCIDAD").filter(|f| Some(*f) != SIN_CADUCIDAD)
}

/// Fila de `TRAZABIL`.
pub fn lote(fila: &Fila) -> Option<LoteFactuCont> {
    let (articulo, lote) = (fila.texto("CODIGO"), fila.texto("LOTE"));
    (!articulo.is_empty() && !lote.is_empty()).then(|| LoteFactuCont { articulo, lote, caducidad: caducidad(fila), existencias: fila.decimal("STOCK") })
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::dbf::{Campo, Tabla};

    const INI: &str = "[Tallas y colores]\nUsar tallas=Sí\nUsar colores=No\nTallas=(S,M,L,\"XXXL\")\n\
        Colores=(0000000Negro,00000FFRojo,1FFF00FListas rojas,9ZZZZZZRaro)\n[Trazabilidad]\nHabilitar=No\n\
        [CB de tallas y colores]\nNombre 1=Mi patrón\nPatrón 1=AAAAAAAATTCC\nTallas FC 1=(\"S   \",\"M   \",####)\n\
        Tallas CB 1=(94,95,99)\nColores FC 1=(0000000,00000FF,#######)\nColores CB 1=(04,40,99)\n\
        Nombre 2=Corto\nPatrón 2=AAAATC\nNombre 3=Malo\nPatrón 3=XYZ\n";

    fn fila(campos: &[(&str, &str)]) -> Tabla {
        Tabla::nueva(campos.iter().map(|(c, _)| Campo::c(c, 30)).collect(), vec![(false, campos.iter().map(|(_, v)| (*v).to_string()).collect())])
    }

    #[test]
    fn configuracion_de_empresa_ini_con_equivalencias() {
        let mut v = Variantes::desde_ini(&Ini::desde_texto(INI));
        let c = v.configuracion();
        assert!(c.usar_tallas && !c.usar_colores && !c.usar_trazabilidad);
        assert_eq!(c.tallas.iter().map(|t| (t.nombre.as_str(), t.codigo.as_str())).collect::<Vec<_>>(), [("S", "94"), ("M", "95"), ("L", ""), ("XXXL", "")]);
        assert_eq!(c.colores.iter().map(|x| (x.nombre.as_str(), x.codigo.as_str())).collect::<Vec<_>>(), [("Negro", "04"), ("Rojo", "40"), ("Listas rojas", "")]);
        assert_eq!(c.colores[1].principal, "#FF0000", "BGR → RGB");
        assert_eq!(c.patrones.iter().map(|p| p.nombre.as_str()).collect::<Vec<_>>(), [PATRON_ESTANDAR, "Corto"]);
        assert!(c.clone().validar().is_ok());
        assert!(v.avisos.iter().any(|a| a.contains("«9ZZZZZZRaro»")));
        assert!(v.avisos.iter().any(|a| a.starts_with("Patrón de códigos de barras Malo")));
    }

    #[test]
    fn sin_empresa_ini_las_listas_de_factucont() {
        let mut v = Variantes::default();
        assert_eq!(v.partir("ART1          ###########"), ("ART1".into(), String::new(), String::new()));
        assert!(!v.en_uso(), "las genéricas no cuentan");
        let c = v.configuracion();
        assert_eq!(c, ConfiguracionVariantes::default());
        // Los códigos de color de las listas por omisión se reconocen.
        assert_eq!(v.partir("CAMISA        S   00000FF"), ("CAMISA".into(), "S".into(), "Rojo".into()));
        assert_eq!(v.partir("CAMISA        S   1FFF00F").2, "Listas rojas");
        assert!(v.en_uso());
    }

    #[test]
    fn partir_el_ctc_y_completar_las_listas() {
        let mut v = Variantes::desde_ini(&Ini::desde_texto(INI));
        assert_eq!(v.partir("ART1          ###########"), ("ART1".into(), String::new(), String::new()));
        assert_eq!(v.partir(""), (String::new(), String::new(), String::new()));
        assert_eq!(v.partir("ART1          01  0000000"), ("ART1".into(), "01".into(), "Negro".into()));
        // Un color que ya no está en la lista se añade con un nombre provisional.
        assert_eq!(v.partir("ÑU            XL  0A0B0C0").2, "Color 0A0B0C0");
        let c = v.configuracion();
        assert!(c.usar_tallas && c.usar_colores);
        assert_eq!(c.talla("01").map(|t| t.codigo.as_str()), Some("01"), "numérica: su número");
        assert!(c.talla("XL").is_some());
        assert_eq!(c.color("Color 0A0B0C0").map(|x| x.principal.as_str()), Some("#C0B0A0"));
        assert!(v.avisos.iter().any(|a| a.starts_with("El color 0A0B0C0")));
    }

    #[test]
    fn codigos_de_color_ida_y_vuelta() {
        for texto in ["0EAEAEAPerla", "00000FFRojo", "1FFF00FListas rojas", "3FFF840Cuadros azules", "400F8FFEstampado"] {
            assert_eq!(codigo_color(&color_factucont(texto).unwrap()), texto[..7]);
        }
    }

    #[test]
    fn combinaciones_y_lotes() {
        let mut v = Variantes::default();
        let t = fila(&[("CTC", "ART1          02  00000FF"), ("STOCK", "7.000"), ("STOCKMIN", "1.000")]);
        let c = combinacion(&t.filas().next().unwrap(), &mut v).unwrap();
        assert_eq!((c.articulo.as_str(), c.talla.as_str(), c.color.as_str(), c.existencias, c.minimas), ("ART1", "02", "Rojo", dec!(7), dec!(1)));
        assert!(combinacion(&fila(&[("CTC", "")]).filas().next().unwrap(), &mut v).is_none());

        let inicial = fila(&[("CODIGO", "ART1"), ("LOTE", "AA-0000"), ("CADUCIDAD", "10000101"), ("STOCK", "90.000")]);
        let l = lote(&inicial.filas().next().unwrap()).unwrap();
        assert_eq!((l.lote.as_str(), l.caducidad, l.existencias), ("AA-0000", None, dec!(90)));
        let con_fecha = fila(&[("CODIGO", "ART1"), ("LOTE", "AL-77"), ("CADUCIDAD", "20271231"), ("STOCK", "7.000")]);
        assert_eq!(lote(&con_fecha.filas().next().unwrap()).unwrap().caducidad, NaiveDate::from_ymd_opt(2027, 12, 31));
        assert!(lote(&fila(&[("CODIGO", "ART1"), ("LOTE", "")]).filas().next().unwrap()).is_none());
    }
}
