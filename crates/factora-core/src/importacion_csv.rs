//! Importación de maestros desde un fichero CSV (hoja de cálculo, otro programa, FactuCont…):
//! lectura del texto (UTF-8 o Windows-1252; separador `;`, `,` o tabulador), campos de Factora
//! que admite cada destino, reconocimiento de las columnas por su nombre (con sinónimos, también
//! los nombres de campo de los ficheros de FactuCont: `DESCRIPCIO`, `CORREOE`, `VENTA1`…) y
//! traducción de cada fila a los datos de un cliente, proveedor, artículo o forma de pago.
//!
//! Funciones puras: qué hacer con cada fila (crear, actualizar o saltar) lo decide el caso de uso.

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::articulo::DatosArticulo;
use crate::cliente::DatosCliente;
use crate::listas::interpretar;
use crate::plazos::FormaPago;
use crate::proveedor::DatosProveedor;

/// Qué se importa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum DestinoCsv {
    Clientes,
    Proveedores,
    Articulos,
    FormasPago,
}

impl DestinoCsv {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Clientes => "clientes",
            Self::Proveedores => "proveedores",
            Self::Articulos => "artículos",
            Self::FormasPago => "formas de pago",
        }
    }

    /// Campo que identifica un registro existente: el código, o el nombre en las formas de pago.
    pub fn campo_clave(self) -> &'static str {
        if self == Self::FormasPago { "nombre" } else { "codigo" }
    }
}

/// Codificación del texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Codificacion {
    Utf8,
    /// La de Windows en español (también llamada ANSI o Latin-1), la de FactuCont y Excel.
    Windows1252,
}

/// Campo de Factora al que puede ir una columna.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CampoCsv {
    /// Identificador (`codigo`, `nif`, `precio1`…).
    pub campo: String,
    /// Nombre visible.
    pub nombre: String,
    /// Sin él no se puede dar de alta (el código se asigna solo en clientes y proveedores).
    pub obligatorio: bool,
}

/// (campo, nombre visible, obligatorio, sinónimos ya normalizados).
type Definicion = (&'static str, &'static str, bool, &'static [&'static str]);

const CODIGO: Definicion = ("codigo", "Código", false, &["codigo", "cod", "code", "codcliente", "codproveedor", "codigocliente", "codigoproveedor", "numero", "num", "id"]);
const NIF: Definicion = ("nif", "NIF", false, &["nif", "cif", "dni", "nie", "nifcif", "cifnif", "dninif", "vat", "taxid", "identificacionfiscal"]);
const PAIS: Definicion = ("pais", "País", false, &["pais", "country", "codigopais"]);
const DIRECCION: Definicion = ("direccion", "Dirección", false, &["direccion", "domicilio", "calle", "address", "direccionfiscal"]);
const CODIGO_POSTAL: Definicion = ("codigo_postal", "Código postal", false, &["codigopostal", "cp", "codpostal", "postal", "zip", "zipcode"]);
const POBLACION: Definicion = ("poblacion", "Población", false, &["poblacion", "localidad", "municipio", "city", "town"]);
const CP_POBLACION: Definicion =
    ("cp_poblacion", "CP y población (21240, Aroche (Huelva))", false, &["cpypoblacion", "cppoblacion", "ciudad", "cpylocalidad"]);
const PROVINCIA: Definicion = ("provincia", "Provincia", false, &["provincia", "state", "region"]);
const TELEFONO: Definicion = ("telefono", "Teléfono", false, &["telefono", "tel", "telf", "tfno", "phone", "movil", "celular", "telefono1"]);
const EMAIL: Definicion = ("email", "Correo electrónico", false, &["email", "correo", "correoe", "mail", "correoelectronico", "emails"]);
const IBAN: Definicion = ("iban", "IBAN", false, &["iban", "cuenta", "ccc", "cuentabancaria", "numerocuenta"]);
const BIC: Definicion = ("bic", "BIC", false, &["bic", "swift", "bicswift"]);
const EXENTO: Definicion = ("exento_iva", "Exento de IVA", false, &["exento", "exentoiva", "exentodeiva"]);
const NOTAS: Definicion = ("notas", "Notas", false, &["notas", "nota", "observaciones", "comentarios", "comentario"]);
const NOMBRE_FISCAL: Definicion =
    ("nombre_fiscal", "Nombre fiscal", false, &["nombrefiscal", "razonsocial", "nombref", "denominacionsocial", "empresa"]);

const CLIENTES: &[Definicion] = &[
    CODIGO,
    ("nombre", "Nombre", true, &["nombre", "nombrecomercial", "name", "cliente", "nombrecliente"]),
    NOMBRE_FISCAL,
    NIF,
    PAIS,
    DIRECCION,
    CODIGO_POSTAL,
    POBLACION,
    CP_POBLACION,
    PROVINCIA,
    TELEFONO,
    EMAIL,
    ("tarifa", "Tarifa (1 a 3)", false, &["tarifa"]),
    ("recargo_equivalencia", "Recargo de equivalencia", false, &["recargo", "recargoequivalencia", "recargodeequivalencia", "re"]),
    ("retiene", "Retiene IRPF", false, &["retiene", "retencion", "irpf"]),
    EXENTO,
    ("descuento", "Descuento %", false, &["descuento", "dto", "dcto"]),
    ("comision", "Comisión del agente %", false, &["comision"]),
    ("ruta", "Ruta", false, &["ruta"]),
    IBAN,
    BIC,
    ("mandato_referencia", "Referencia del mandato SEPA", false, &["mandato", "referenciamandato", "sepamanda", "mandatosepa"]),
    ("mandato_fecha", "Fecha del mandato SEPA", false, &["fechamandato", "sepafirma", "fechafirmamandato"]),
    NOTAS,
];

const PROVEEDORES: &[Definicion] = &[
    CODIGO,
    ("nombre", "Nombre", true, &["nombre", "nombrecomercial", "name", "proveedor", "nombreproveedor"]),
    NOMBRE_FISCAL,
    NIF,
    PAIS,
    DIRECCION,
    CODIGO_POSTAL,
    POBLACION,
    CP_POBLACION,
    PROVINCIA,
    TELEFONO,
    EMAIL,
    ("web", "Web", false, &["web", "url", "paginaweb", "sitioweb"]),
    ("contacto", "Persona de contacto", false, &["contacto", "personacontacto", "personadecontacto"]),
    IBAN,
    BIC,
    ("retencion", "Retención IRPF %", false, &["retencion", "irpf"]),
    EXENTO,
    NOTAS,
];

const ARTICULOS: &[Definicion] = &[
    ("codigo", "Código", true, &["codigo", "cod", "code", "referencia", "ref", "sku", "codarticulo", "codigoarticulo"]),
    ("descripcion", "Descripción", true, &["descripcion", "descripcio", "nombre", "articulo", "producto", "concepto", "denominacion"]),
    ("familia", "Familia", false, &["familia", "categoria", "grupo", "seccion"]),
    ("proveedor", "Proveedor (código o nombre)", false, &["proveedor", "proveedorhabitual", "codproveedor"]),
    ("referencia_proveedor", "Referencia del proveedor", false, &["referenciaproveedor", "refproveedor", "rfaprov", "refprov"]),
    ("precio_compra", "Precio de compra", false, &["preciocompra", "preciodecompra", "compra", "coste", "costo", "pcompra"]),
    ("margen1", "Margen 1 %", false, &["margen1", "margen"]),
    ("precio1", "Precio de venta (tarifa 1)", false, &["precio", "precio1", "pvp", "precioventa", "preciodeventa", "venta", "venta1", "tarifa1"]),
    ("margen2", "Margen 2 %", false, &["margen2"]),
    ("precio2", "Tarifa 2", false, &["precio2", "venta2", "tarifa2", "pvp2"]),
    ("margen3", "Margen 3 %", false, &["margen3"]),
    ("precio3", "Tarifa 3", false, &["precio3", "venta3", "tarifa3", "pvp3"]),
    ("iva", "IVA %", false, &["iva", "tipoiva", "porcentajeiva", "impuesto"]),
    ("iva_incluido", "Precios con IVA incluido", false, &["ivaincluido", "ivaincl", "coniva", "preciosconiva"]),
    ("descuento", "Descuento %", false, &["descuento", "dto", "dcto"]),
    ("sin_descuento", "Sin descuento del cliente", false, &["sindescuento", "sindto"]),
    ("comision", "Comisión %", false, &["comision"]),
    ("existencias", "Existencias iniciales", false, &["existencias", "stock", "unidades", "cantidad", "existenciasiniciales"]),
    ("existencias_minimas", "Existencias mínimas", false, &["existenciasminimas", "stockmin", "stockminimo", "minimo", "minimas"]),
    ("codigo_barras", "Código de barras", false, &["codigobarras", "codigodebarras", "ean", "ean13", "barras", "cb"]),
    NOTAS,
];

const FORMAS_PAGO: &[Definicion] = &[
    ("nombre", "Nombre", true, &["nombre", "formapago", "formadepago", "forma", "descripcion"]),
    ("vencimientos", "Vencimientos en días (30/60/90)", false, &["vencimientos", "plazos", "dias", "vencimiento"]),
];

fn definiciones(destino: DestinoCsv) -> &'static [Definicion] {
    match destino {
        DestinoCsv::Clientes => CLIENTES,
        DestinoCsv::Proveedores => PROVEEDORES,
        DestinoCsv::Articulos => ARTICULOS,
        DestinoCsv::FormasPago => FORMAS_PAGO,
    }
}

/// Campos a los que puede ir una columna, en el orden en que se muestran.
pub fn campos(destino: DestinoCsv) -> Vec<CampoCsv> {
    definiciones(destino).iter().map(|(campo, nombre, obligatorio, _)| CampoCsv { campo: (*campo).into(), nombre: (*nombre).into(), obligatorio: *obligatorio }).collect()
}

// ---------------------------------------------------------------- Lectura del texto

/// Caracteres de Windows-1252 en 0x80..=0x9F (el resto coincide con Latin-1).
const CP1252_80: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž', '\u{8F}', '\u{90}', '‘', '’',
    '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}', 'ž', 'Ÿ',
];

/// Texto del fichero. Sin codificación indicada: UTF-8 si lo es (con o sin BOM), si no Windows-1252.
pub fn decodificar(bytes: &[u8], codificacion: Option<Codificacion>) -> (String, Codificacion) {
    let sin_bom = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let utf8 = std::str::from_utf8(sin_bom).ok();
    match (codificacion, utf8) {
        (Some(Codificacion::Utf8) | None, Some(texto)) => (texto.to_string(), Codificacion::Utf8),
        (Some(Codificacion::Utf8), None) => (String::from_utf8_lossy(sin_bom).into_owned(), Codificacion::Utf8),
        (Some(Codificacion::Windows1252) | None, _) => {
            let texto = bytes
                .iter()
                .map(|&b| match b {
                    0x80..=0x9F => CP1252_80[usize::from(b - 0x80)],
                    _ => char::from(b),
                })
                .collect();
            (texto, Codificacion::Windows1252)
        }
    }
}

/// Separador más probable según la primera línea (fuera de comillas): `;`, `,` o tabulador.
pub fn detectar_separador(texto: &str) -> char {
    let primera = texto.lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
    let mut cuentas = [(';', 0), (',', 0), ('\t', 0)];
    let mut entre_comillas = false;
    for c in primera.chars() {
        if c == '"' {
            entre_comillas = !entre_comillas;
        } else if !entre_comillas && let Some(n) = cuentas.iter_mut().find(|(s, _)| *s == c) {
            n.1 += 1;
        }
    }
    cuentas.iter().max_by_key(|(_, n)| *n).filter(|(_, n)| *n > 0).map_or(';', |(s, _)| *s)
}

/// Filas del CSV (comillas dobles para los valores con separadores o saltos de línea, `""` dentro
/// de ellas). Se saltan las filas vacías.
pub fn leer(texto: &str, separador: char) -> Vec<Vec<String>> {
    let mut filas = Vec::new();
    let mut fila = Vec::new();
    let mut valor = String::new();
    let mut entre_comillas = false;
    let mut caracteres = texto.chars().peekable();
    let cerrar_fila = |fila: &mut Vec<String>, valor: &mut String, filas: &mut Vec<Vec<String>>| {
        fila.push(std::mem::take(valor));
        let fila = std::mem::take(fila);
        if fila.iter().any(|v| !v.trim().is_empty()) {
            filas.push(fila);
        }
    };
    while let Some(c) = caracteres.next() {
        match c {
            '"' if entre_comillas && caracteres.peek() == Some(&'"') => {
                caracteres.next();
                valor.push('"');
            }
            '"' => entre_comillas = !entre_comillas,
            c if c == separador && !entre_comillas => fila.push(std::mem::take(&mut valor)),
            '\r' if !entre_comillas => {}
            '\n' if !entre_comillas => cerrar_fila(&mut fila, &mut valor, &mut filas),
            c => valor.push(c),
        }
    }
    cerrar_fila(&mut fila, &mut valor, &mut filas);
    filas
}

/// Nombre de columna comparable: minúsculas, sin tildes ni nada que no sea letra o número.
pub fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

/// Campo de Factora de cada columna según su nombre (vacío = no se importa). Cada campo se asigna
/// a una sola columna, la primera que lo nombra; el nombre exacto del campo gana a un sinónimo.
pub fn mapeo_automatico(destino: DestinoCsv, cabeceras: &[String]) -> Vec<String> {
    let defs = definiciones(destino);
    let normalizadas: Vec<String> = cabeceras.iter().map(|c| normalizar(c)).collect();
    let mut mapeo = vec![String::new(); cabeceras.len()];
    let mut usados: Vec<&str> = Vec::new();
    // Primero los nombres exactos (campo o nombre visible), luego los sinónimos en su orden.
    for pasada in 0..2 {
        for (i, columna) in normalizadas.iter().enumerate() {
            if !mapeo[i].is_empty() || columna.is_empty() {
                continue;
            }
            let encontrado = defs.iter().find(|(campo, nombre, _, sinonimos)| {
                !usados.contains(campo)
                    && if pasada == 0 {
                        normalizar(campo) == *columna || normalizar(nombre) == *columna
                    } else {
                        sinonimos.contains(&columna.as_str())
                    }
            });
            if let Some((campo, ..)) = encontrado {
                mapeo[i] = (*campo).to_string();
                usados.push(campo);
            }
        }
    }
    mapeo
}

/// Comprueba un mapeo indicado a mano: campos existentes y sin repetir.
pub fn comprobar_mapeo(destino: DestinoCsv, mapeo: &[String]) -> Result<(), String> {
    let defs = definiciones(destino);
    let mut vistos: Vec<&str> = Vec::new();
    for campo in mapeo.iter().map(|c| c.trim()).filter(|c| !c.is_empty()) {
        if !defs.iter().any(|(c, ..)| *c == campo) {
            return Err(format!("«{campo}» no es un campo de {}", destino.nombre()));
        }
        if vistos.contains(&campo) {
            return Err(format!("el campo «{campo}» está asignado a dos columnas"));
        }
        vistos.push(campo);
    }
    Ok(())
}

/// Valores de una fila por campo, según el mapeo (las columnas sin campo se ignoran).
pub fn registro(fila: &[String], mapeo: &[String]) -> HashMap<String, String> {
    mapeo
        .iter()
        .zip(fila.iter().map(String::as_str).chain(std::iter::repeat("")))
        .filter(|(campo, _)| !campo.is_empty())
        .map(|(campo, valor)| (campo.clone(), valor.trim().to_string()))
        .collect()
}

// ---------------------------------------------------------------- Valores

/// Número con coma o punto decimal y separador de miles opcional («1.234,5», «1,234.5», «12,5 %»).
pub fn decimal(texto: &str) -> Result<Decimal, String> {
    let limpio: String = texto.chars().filter(|c| !matches!(c, ' ' | '\u{a0}' | '%' | '€')).collect();
    if limpio.is_empty() {
        return Ok(Decimal::ZERO);
    }
    let normalizado = match (limpio.rfind(','), limpio.rfind('.')) {
        (Some(coma), Some(punto)) if coma > punto => limpio.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => limpio.replace(',', ""),
        (Some(_), None) if limpio.matches(',').count() == 1 => limpio.replace(',', "."),
        (Some(_), None) => limpio.replace(',', ""),
        (None, Some(_)) if limpio.matches('.').count() > 1 => limpio.replace('.', ""),
        _ => limpio,
    };
    normalizado.parse::<Decimal>().map(|d| d.normalize()).map_err(|_| format!("«{texto}» no es un número"))
}

/// Sí / no: «sí», «s», «x», «1», «verdadero», «true», «T»… (vacío = no).
pub fn logico(texto: &str) -> Result<bool, String> {
    match normalizar(texto).as_str() {
        "si" | "s" | "x" | "1" | "true" | "verdadero" | "t" | "y" | "yes" | "v" => Ok(true),
        "" | "no" | "n" | "0" | "false" | "falso" | "f" => Ok(false),
        _ => Err(format!("«{texto}» no es sí ni no")),
    }
}

/// Fecha `dd/mm/aaaa`, `dd-mm-aaaa`, `aaaa-mm-dd` o `aaaammdd` (vacío = sin fecha).
pub fn fecha(texto: &str) -> Result<Option<NaiveDate>, String> {
    let t = texto.trim();
    if t.is_empty() {
        return Ok(None);
    }
    ["%d/%m/%Y", "%d-%m-%Y", "%Y-%m-%d", "%Y%m%d", "%d/%m/%y"]
        .iter()
        .find_map(|f| NaiveDate::parse_from_str(t, f).ok())
        .map(Some)
        .ok_or_else(|| format!("«{texto}» no es una fecha (dd/mm/aaaa)"))
}

/// «21240, Aroche (Huelva)» o «21240 Aroche» → (código postal, población, provincia).
pub fn partir_cp_poblacion(texto: &str) -> (String, String, String) {
    let texto = texto.trim();
    let (resto, provincia) = match (texto.rfind('('), texto.ends_with(')')) {
        (Some(i), true) => (texto[..i].trim(), texto[i + 1..texto.len() - 1].trim().to_string()),
        _ => (texto, String::new()),
    };
    let cp: String = resto.chars().take_while(char::is_ascii_digit).collect();
    let poblacion = resto[cp.len()..].trim_start_matches([',', ' ', '-']).trim().to_string();
    (cp, poblacion, provincia)
}

type Aplicar<T> = fn(&mut T, &str, &str) -> Result<(), String>;

/// Aplica los valores del registro (los campos vacíos no cambian nada) sobre `base`; devuelve los
/// errores de valores ilegibles juntos.
fn aplicar<T>(mut base: T, registro: &HashMap<String, String>, defs: &[Definicion], campo: Aplicar<T>) -> Result<T, String> {
    let mut errores = Vec::new();
    // En el orden de las definiciones, para que «CP y población» no pise un CP explícito.
    let mut ordenados: Vec<(&String, &String)> = registro.iter().filter(|(_, v)| !v.is_empty()).collect();
    ordenados.sort_by_key(|(c, _)| {
        let i = defs.iter().position(|(d, ..)| d == c).unwrap_or(usize::MAX);
        if c.as_str() == "cp_poblacion" { 0 } else { i + 1 }
    });
    for (nombre, valor) in ordenados {
        if let Err(e) = campo(&mut base, nombre, valor) {
            let visible = defs.iter().find(|(d, ..)| d == nombre).map_or(nombre.as_str(), |(_, n, ..)| *n);
            errores.push(format!("{visible}: {e}"));
        }
    }
    if errores.is_empty() { Ok(base) } else { Err(errores.join("; ")) }
}

fn texto(destino: &mut String, valor: &str) {
    *destino = valor.trim().to_string();
}

fn anadir_nota(notas: &mut String, valor: &str) {
    if !notas.contains(valor) {
        if !notas.is_empty() {
            notas.push('\n');
        }
        notas.push_str(valor);
    }
}

fn campo_cliente(d: &mut DatosCliente, campo: &str, v: &str) -> Result<(), String> {
    match campo {
        "codigo" => texto(&mut d.codigo, v),
        "nombre" => texto(&mut d.nombre, v),
        "nombre_fiscal" => texto(&mut d.nombre_fiscal, v),
        "nif" => texto(&mut d.nif, v),
        "pais" => texto(&mut d.pais, v),
        "direccion" => texto(&mut d.direccion, v),
        "codigo_postal" => texto(&mut d.codigo_postal, v),
        "poblacion" => texto(&mut d.poblacion, v),
        "provincia" => texto(&mut d.provincia, v),
        "cp_poblacion" => (d.codigo_postal, d.poblacion, d.provincia) = partir_cp_poblacion(v),
        "telefono" => texto(&mut d.telefono, v),
        "email" => texto(&mut d.email, v),
        "tarifa" => d.tarifa = v.trim().parse().map_err(|_| format!("«{v}» no es 1, 2 ni 3"))?,
        "recargo_equivalencia" => d.recargo_equivalencia = logico(v)?,
        "retiene" => d.retiene = logico(v)?,
        "exento_iva" => d.exento_iva = logico(v)?,
        "descuento" => d.descuento = decimal(v)?,
        "comision" => d.comision = decimal(v)?,
        "ruta" => texto(&mut d.ruta, v),
        "iban" => texto(&mut d.iban, v),
        "bic" => texto(&mut d.bic, v),
        "mandato_referencia" => texto(&mut d.mandato_referencia, v),
        "mandato_fecha" => d.mandato_fecha = fecha(v)?,
        "notas" => anadir_nota(&mut d.notas, v),
        _ => {}
    }
    Ok(())
}

fn campo_proveedor(d: &mut DatosProveedor, campo: &str, v: &str) -> Result<(), String> {
    match campo {
        "codigo" => texto(&mut d.codigo, v),
        "nombre" => texto(&mut d.nombre, v),
        "nombre_fiscal" => texto(&mut d.nombre_fiscal, v),
        "nif" => texto(&mut d.nif, v),
        "pais" => texto(&mut d.pais, v),
        "direccion" => texto(&mut d.direccion, v),
        "codigo_postal" => texto(&mut d.codigo_postal, v),
        "poblacion" => texto(&mut d.poblacion, v),
        "provincia" => texto(&mut d.provincia, v),
        "cp_poblacion" => (d.codigo_postal, d.poblacion, d.provincia) = partir_cp_poblacion(v),
        "telefono" => texto(&mut d.telefono, v),
        "email" => texto(&mut d.email, v),
        "web" => texto(&mut d.web, v),
        "contacto" => texto(&mut d.contacto, v),
        "iban" => texto(&mut d.iban, v),
        "bic" => texto(&mut d.bic, v),
        "retencion" => d.retencion = decimal(v)?,
        "exento_iva" => d.exento_iva = logico(v)?,
        "notas" => anadir_nota(&mut d.notas, v),
        _ => {}
    }
    Ok(())
}

fn campo_articulo(d: &mut DatosArticulo, campo: &str, v: &str) -> Result<(), String> {
    let tarifa = |campo: &str| campo[campo.len() - 1..].parse::<usize>().unwrap_or(1) - 1;
    match campo {
        "codigo" => texto(&mut d.codigo, v),
        "descripcion" => texto(&mut d.descripcion, v),
        "familia" => texto(&mut d.familia, v),
        "referencia_proveedor" => texto(&mut d.referencia_proveedor, v),
        "precio_compra" => d.precio_compra = decimal(v)?,
        "precio1" | "precio2" | "precio3" => {
            let t = &mut d.tarifas[tarifa(campo)];
            t.precio = decimal(v)?;
            t.margen = None;
        }
        "margen1" | "margen2" | "margen3" => d.tarifas[tarifa(campo)].margen = Some(decimal(v)?),
        "iva" => d.iva = decimal(v)?,
        "iva_incluido" => d.iva_incluido = logico(v)?,
        "descuento" => d.descuento = decimal(v)?,
        "sin_descuento" => d.sin_descuento = logico(v)?,
        "comision" => d.comision = decimal(v)?,
        "existencias" => d.existencias_iniciales = decimal(v)?,
        "existencias_minimas" => d.existencias_minimas = decimal(v)?,
        "codigo_barras" => texto(&mut d.codigo_barras, v),
        "notas" => anadir_nota(&mut d.notas, v),
        // El proveedor lo enlaza el caso de uso (por código o nombre).
        _ => {}
    }
    Ok(())
}

fn campo_forma_pago(d: &mut FormaPago, campo: &str, v: &str) -> Result<(), String> {
    match campo {
        "nombre" => texto(&mut d.nombre, v),
        "vencimientos" => d.vencimientos = interpretar(v),
        _ => {}
    }
    Ok(())
}

/// Cliente con los valores del registro sobre `base` (uno nuevo o el existente que se actualiza).
pub fn cliente(base: DatosCliente, registro: &HashMap<String, String>) -> Result<DatosCliente, String> {
    aplicar(base, registro, CLIENTES, campo_cliente)
}

pub fn proveedor(base: DatosProveedor, registro: &HashMap<String, String>) -> Result<DatosProveedor, String> {
    aplicar(base, registro, PROVEEDORES, campo_proveedor)
}

/// Artículo y, si la fila lo trae, el proveedor (código o nombre) que hay que enlazar. Un precio
/// con margen se recalcula al validar; un precio sin margen es un precio fijo.
pub fn articulo(base: DatosArticulo, registro: &HashMap<String, String>) -> Result<(DatosArticulo, Option<String>), String> {
    let proveedor = registro.get("proveedor").filter(|p| !p.is_empty()).cloned();
    Ok((aplicar(base, registro, ARTICULOS, campo_articulo)?, proveedor))
}

/// Forma de pago; sin vencimientos se deducen del nombre («30/60 días»).
pub fn forma_pago(base: FormaPago, registro: &HashMap<String, String>) -> Result<FormaPago, String> {
    let mut forma = aplicar(base, registro, FORMAS_PAGO, campo_forma_pago)?;
    if registro.get("vencimientos").is_none_or(|v| v.is_empty()) && forma.vencimientos.is_empty() {
        forma.vencimientos = interpretar(&forma.nombre);
    }
    Ok(forma)
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::plazos::Vencimiento;

    fn cabeceras(texto: &str) -> Vec<String> {
        texto.split(';').map(String::from).collect()
    }

    fn reg(pares: &[(&str, &str)]) -> HashMap<String, String> {
        pares.iter().map(|(c, v)| ((*c).to_string(), (*v).to_string())).collect()
    }

    #[test]
    fn codificacion_utf8_o_windows_1252() {
        assert_eq!(decodificar("Año;Niño".as_bytes(), None), ("Año;Niño".into(), Codificacion::Utf8));
        assert_eq!(decodificar(b"\xEF\xBB\xBFC\xC3\xB3digo", None).0, "Código", "sin BOM");
        assert_eq!(decodificar(b"C\xF3digo;\x80", None), ("Código;€".into(), Codificacion::Windows1252));
        assert_eq!(decodificar("Año".as_bytes(), Some(Codificacion::Windows1252)).0, "AÃ±o", "se respeta la elegida");
        assert_eq!(decodificar(b"A\xF1o", Some(Codificacion::Utf8)), ("A\u{FFFD}o".into(), Codificacion::Utf8));
    }

    #[test]
    fn separador_y_comillas() {
        assert_eq!(detectar_separador("Código;Nombre;\"Dirección, piso\"\r\n1;Ana;x"), ';');
        assert_eq!(detectar_separador("codigo,nombre,nif\n"), ',');
        assert_eq!(detectar_separador("a\tb\tc"), '\t');
        assert_eq!(detectar_separador("solo"), ';');
        let filas = leer("a;b;c\r\n\"1;2\";\"dice \"\"hola\"\"\";\"dos\r\nlíneas\"\r\n\r\n;;\r\nx;y", ';');
        assert_eq!(filas, [vec!["a", "b", "c"], vec!["1;2", "dice \"hola\"", "dos\r\nlíneas"], vec!["x", "y"]]);
    }

    #[test]
    fn columnas_por_nombre_y_sinonimos() {
        let m = mapeo_automatico(DestinoCsv::Clientes, &cabeceras("Código;Razón social;CIF;E-mail;Teléfono;Móvil;Ciudad;Columna rara;Nombre"));
        assert_eq!(m, ["codigo", "nombre_fiscal", "nif", "email", "telefono", "", "cp_poblacion", "", "nombre"]);
        // Los nombres de campo de FactuCont.
        let fc = mapeo_automatico(DestinoCsv::Articulos, &cabeceras("CODIGO;DESCRIPCIO;FAMILIA;RFAPROV;COMPRA;MARGEN1;VENTA1;VENTA2;IVAINCL;STOCK;STOCKMIN"));
        assert_eq!(fc, ["codigo", "descripcion", "familia", "referencia_proveedor", "precio_compra", "margen1", "precio1", "precio2", "iva_incluido", "existencias", "existencias_minimas"]);
        let cl = mapeo_automatico(DestinoCsv::Clientes, &cabeceras("CODIGO;NOMBRE;NOMBREF;CIF;CORREOE;CCC;SEPA_MANDA;SEPA_FIRMA"));
        assert_eq!(cl, ["codigo", "nombre", "nombre_fiscal", "nif", "email", "iban", "mandato_referencia", "mandato_fecha"]);
        // El nombre exacto del campo gana al sinónimo aunque vaya después.
        let p = mapeo_automatico(DestinoCsv::Articulos, &cabeceras("Precio;Precio1"));
        assert_eq!(p, ["", "precio1"]);
        assert_eq!(mapeo_automatico(DestinoCsv::FormasPago, &cabeceras("Forma de pago;Días")), ["nombre", "vencimientos"]);
        assert!(comprobar_mapeo(DestinoCsv::Clientes, &["codigo".into(), String::new(), "nif".into()]).is_ok());
        assert!(comprobar_mapeo(DestinoCsv::Clientes, &["codigo".into(), "codigo".into()]).unwrap_err().contains("dos columnas"));
        assert!(comprobar_mapeo(DestinoCsv::Clientes, &["web".into()]).unwrap_err().contains("no es un campo"));
    }

    #[test]
    fn valores() {
        assert_eq!(decimal("1.234,50").unwrap(), dec!(1234.5));
        assert_eq!(decimal("1,234.50").unwrap(), dec!(1234.5));
        assert_eq!(decimal("12,5 %").unwrap(), dec!(12.5));
        assert_eq!(decimal("10.333").unwrap(), dec!(10.333));
        assert_eq!(decimal("1.000.000").unwrap(), dec!(1000000));
        assert_eq!(decimal("9,99 €").unwrap(), dec!(9.99));
        assert_eq!(decimal("").unwrap(), dec!(0));
        assert!(decimal("doce").is_err());
        assert!(logico("Sí").unwrap() && logico("X").unwrap() && logico("T").unwrap() && !logico("no").unwrap() && !logico("").unwrap());
        assert!(logico("quizá").is_err());
        let d = NaiveDate::from_ymd_opt(2026, 10, 21);
        assert_eq!((fecha("21/10/2026").unwrap(), fecha("2026-10-21").unwrap(), fecha("20261021").unwrap()), (d, d, d));
        assert_eq!(fecha("").unwrap(), None);
        assert!(fecha("ayer").is_err());
        assert_eq!(partir_cp_poblacion("21240, Aroche (Huelva)"), ("21240".into(), "Aroche".into(), "Huelva".into()));
        assert_eq!(partir_cp_poblacion("28001 Madrid"), ("28001".into(), "Madrid".into(), String::new()));
        assert_eq!(partir_cp_poblacion("Sevilla"), (String::new(), "Sevilla".into(), String::new()));
    }

    #[test]
    fn filas_a_datos() {
        let fila: Vec<String> = ["000007", "Ana", "21240, Aroche (Huelva)", "29000", "sí", "5,5", "nota"].map(String::from).to_vec();
        let mapeo: Vec<String> = ["codigo", "nombre", "cp_poblacion", "codigo_postal", "recargo_equivalencia", "descuento", "notas"].map(String::from).to_vec();
        let c = cliente(DatosCliente { notas: "anterior".into(), ..Default::default() }, &registro(&fila, &mapeo)).unwrap();
        assert_eq!((c.codigo.as_str(), c.codigo_postal.as_str(), c.poblacion.as_str(), c.provincia.as_str()), ("000007", "29000", "Aroche", "Huelva"));
        assert!(c.recargo_equivalencia);
        assert_eq!((c.descuento, c.notas.as_str()), (dec!(5.5), "anterior\nnota"));
        // Una fila más corta que la cabecera: lo que falta queda vacío y no cambia nada.
        let corta = registro(&["000008".into()], &mapeo);
        assert_eq!(cliente(DatosCliente { nombre: "Previo".into(), ..Default::default() }, &corta).unwrap().nombre, "Previo");
        let mala = cliente(DatosCliente::default(), &reg(&[("tarifa", "cuatro"), ("retiene", "a veces")])).unwrap_err();
        assert!(mala.contains("Tarifa (1 a 3): «cuatro»") && mala.contains("Retiene IRPF"), "{mala}");

        let p = proveedor(DatosProveedor::default(), &reg(&[("nombre", "Sur"), ("retencion", "15"), ("web", "sur.es")])).unwrap();
        assert_eq!((p.retencion, p.web.as_str()), (dec!(15), "sur.es"));

        let (a, prov) = articulo(DatosArticulo::default(), &reg(&[("codigo", "A1"), ("descripcion", "Uno"), ("precio_compra", "5"), ("margen1", "100"), ("precio2", "8,00"), ("proveedor", "Sur"), ("iva", "10")])).unwrap();
        assert_eq!((a.tarifas[0].margen, a.tarifas[1].precio, a.iva, prov.as_deref()), (Some(dec!(100)), dec!(8), dec!(10), Some("Sur")));
        assert_eq!(a.clone().validar(&[dec!(21), dec!(10)]).unwrap().tarifas[0].precio, dec!(10), "el margen fija el precio");

        let f = forma_pago(FormaPago { nombre: String::new(), vencimientos: vec![] }, &reg(&[("nombre", "30/60 días")])).unwrap();
        assert_eq!(f.vencimientos, [Vencimiento::Meses(1), Vencimiento::Meses(2)]);
        let g = forma_pago(FormaPago { nombre: String::new(), vencimientos: vec![] }, &reg(&[("nombre", "Giro"), ("vencimientos", "15/45")])).unwrap();
        assert_eq!(g.vencimientos, [Vencimiento::Dias(15), Vencimiento::Dias(45)]);
        assert_eq!(campos(DestinoCsv::FormasPago).len(), 2);
        assert!(campos(DestinoCsv::Articulos).iter().any(|c| c.campo == "descripcion" && c.obligatorio));
    }
}
