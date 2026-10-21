//! Traducción de registros de FactuCont a datos de Factora: funciones puras, sin E/S.
//!
//! Formato de FactuCont (`docs/hallazgos-demo.md`):
//! - `CIUDAD` = "CP, Población (Provincia)".
//! - `NUMERO` (C10) = serie (3, a la izquierda) + número (7, a la derecha) = año (2) + contador (5).
//! - `CONTENI.RFALIN` = letra del tipo + `NUMERO` + nº de línea (4); `PLAZOS.REFERENCIA` = letra + `NUMERO`.
//! - `CONTENI.CTC` (talla y color), `LOTE` y `CADUCIDAD`: ver [`crate::variantes`].
//! - `PLAZOS.TIPO`: `1` fila de cargo (no es un plazo), `X` plazo pagado, vacío pendiente.
//! - `ARTICULO.IVA` = posición en la tabla de impuestos de `FactuCont.ini` (`[General] IVA y RE`).
//! - `EURO = F`: importes en pesetas (datos anteriores a 2002), que se convierten a euros.

use chrono::{Datelike, NaiveDate};
use factora_app::{
    ArticuloFactuCont, BaseFactuCont, ClaveDocumento, ClienteFactuCont, DocumentoFactuCont,
};
use factora_core::agente::DatosAgente;
use factora_core::articulo::{DatosArticulo, Tarifa, precio_con_margen};
use factora_core::calculo::Condiciones;
use factora_core::configuracion::{Configuracion, DestinoDescuento};
use factora_core::documento::{DatosDocumento, Linea, Tercero, TipoDocumento};
use factora_core::empresa::DatosEmpresa;
use factora_core::listas::interpretar;
use factora_core::plazos::{FormaPago, Plazo};
use factora_core::proveedor::DatosProveedor;
use factora_core::iban;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::dbf::Fila;
use crate::ini::Ini;
use crate::variantes::{Variantes, caducidad};

/// Pesetas por euro (tipo de conversión irrevocable).
const PESETAS_EURO: Decimal = Decimal::from_parts(166_386, 0, 0, false, 3);

/// Textos por omisión de los 10 epígrafes de gasto de FactuCont (se usan si la empresa los dejó
/// vacíos, para que las posiciones de los gastos sigan significando lo mismo).
pub const EPIGRAFES_FACTUCONT: [&str; 10] = [
    "Sueldos y salarios",
    "Seguridad Social",
    "Compras y servicios",
    "Suministros",
    "Alquileres",
    "Gastos financieros y seguros",
    "Tributos no estatales",
    "Reparaciones y conservación",
    "Trabajos de otras empresas",
    "Otros",
];

/// Tabla de impuestos de FactuCont: pares (IVA, RE) en el orden de sus posiciones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaIva(pub Vec<(Decimal, Decimal)>);

impl Default for TablaIva {
    /// La que trae FactuCont 5 instalado: 0/0, 4/0,5, 5/0,62, 10/1,4, 21/5,2.
    fn default() -> Self {
        Self::desde_lista(&["IVA", "RE", "0", "0", "4", "0,5", "5", "0,62", "10", "1,4", "21", "5,2"].map(String::from))
    }
}

impl TablaIva {
    /// Lista de `[General] IVA y RE`: los dos primeros son los nombres de los impuestos y luego
    /// van los pares de porcentajes con coma decimal.
    pub fn desde_lista(lista: &[String]) -> Self {
        let valores: Vec<Decimal> = lista.iter().skip(2).filter_map(|v| decimal_es(v)).collect();
        Self(valores.chunks_exact(2).map(|par| (par[0], par[1])).collect())
    }

    pub fn iva(&self, posicion: usize) -> Option<Decimal> {
        self.0.get(posicion).map(|(iva, _)| *iva)
    }

    /// Tipos para la empresa de Factora, del mayor al menor (el primero es el habitual).
    pub fn tipos(&self) -> Vec<Decimal> {
        let mut tipos: Vec<Decimal> = self.0.iter().map(|(iva, _)| iva.normalize()).collect();
        tipos.sort_by(|a, b| b.cmp(a));
        tipos.dedup();
        tipos
    }
}

fn decimal_es(texto: &str) -> Option<Decimal> {
    texto.trim().replace(',', ".").parse::<Decimal>().ok().map(|d| d.normalize())
}

/// CP, población y provincia de un campo `CIUDAD`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poblacion {
    pub codigo_postal: String,
    pub poblacion: String,
    pub provincia: String,
}

/// Parte `CIUDAD`: "21240, Aroche (Huelva)", "21240 Aroche", "21240" o "Aroche".
pub fn partir_ciudad(ciudad: &str) -> Poblacion {
    let ciudad = ciudad.trim();
    let cifras: String = ciudad.chars().take_while(char::is_ascii_digit).collect();
    let (codigo_postal, resto) = if cifras.len() == 5 {
        (cifras, ciudad[5..].trim_start_matches([',', ' ', '-']).trim())
    } else {
        (String::new(), ciudad)
    };
    let (poblacion, provincia) = match resto.strip_suffix(')').and_then(|r| r.rsplit_once('(')) {
        Some((poblacion, provincia)) if !poblacion.trim().is_empty() => (poblacion.trim(), provincia.trim()),
        _ => (resto, ""),
    };
    Poblacion { codigo_postal, poblacion: poblacion.into(), provincia: provincia.into() }
}

/// IBAN de un campo `CCC`: admite el IBAN (con o sin espacios) o un CCC antiguo de 20 cifras, al
/// que se le calculan los dígitos de control españoles. `None` si no es válido.
pub fn iban_de_ccc(ccc: &str) -> Option<String> {
    let limpio: String = ccc.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase();
    if limpio.is_empty() {
        return None;
    }
    if limpio.len() == 20 && limpio.bytes().all(|b| b.is_ascii_digit()) {
        // ISO 13616: control = 98 − (CCC + "ES00" con E=14, S=28) mod 97.
        let resto = format!("{limpio}142800").bytes().fold(0u32, |r, b| (r * 10 + u32::from(b - b'0')) % 97);
        return iban::validar(&format!("ES{:02}{limpio}", 98 - resto)).ok();
    }
    iban::validar(&limpio).ok()
}

/// Serie, ejercicio y número de un `NUMERO` de FactuCont (`"B  2600001"`). El ejercicio es el año
/// de las dos primeras cifras (del siglo de la fecha); un número de menos de 6 cifras no lleva año
/// y se toma el de la fecha.
pub fn numero_documento(numero: &str, fecha: NaiveDate) -> Result<(String, i32, u32), String> {
    let caracteres: Vec<char> = numero.chars().collect();
    let corte = caracteres.len().min(3);
    let serie: String = caracteres[..corte].iter().collect::<String>().trim().to_uppercase();
    let cifras: String = caracteres[corte..].iter().collect::<String>().trim().to_string();
    if !serie.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!("la serie «{serie}» no es válida"));
    }
    if cifras.is_empty() || !cifras.bytes().all(|b| b.is_ascii_digit()) || cifras.len() > 9 {
        return Err(format!("el número «{}» no es válido", numero.trim()));
    }
    let n: u32 = cifras.parse().map_err(|_| format!("el número «{}» no es válido", numero.trim()))?;
    if n < 100_000 {
        return Ok((serie, fecha.year(), n));
    }
    let siglo = fecha.year() - fecha.year().rem_euclid(100);
    let mut ejercicio = siglo + i32::try_from(n / 100_000).unwrap_or(0);
    if ejercicio > fecha.year() + 50 {
        ejercicio -= 100;
    }
    Ok((serie, ejercicio, n % 100_000))
}

/// Tipo de documento por la letra de `RFALIN` / `REFERENCIA`.
pub fn tipo_por_letra(letra: char) -> Option<TipoDocumento> {
    TipoDocumento::TODOS.into_iter().find(|t| t.letra() == letra.to_ascii_uppercase())
}

/// Precio o cantidad con los decimales justos (mínimo 2): `10.00000` → `10.00`, `0.00500` → `0.005`.
pub fn ajustar_escala(valor: Decimal) -> Decimal {
    let mut v = valor.normalize();
    if v.scale() < 2 {
        v.rescale(2);
    }
    v
}

fn euros(valor: Decimal, pesetas: bool, decimales: u32) -> Decimal {
    if pesetas {
        ajustar_escala((valor / PESETAS_EURO).round_dp_with_strategy(decimales, RoundingStrategy::MidpointAwayFromZero))
    } else {
        valor
    }
}

fn en_pesetas(fila: &Fila) -> bool {
    fila.crudo("EURO").trim().eq_ignore_ascii_case("F")
}

fn anotar(notas: &mut Vec<String>, etiqueta: &str, valor: &str) {
    if !valor.trim().is_empty() {
        notas.push(format!("{etiqueta}: {}", valor.trim()));
    }
}

/// Empresa (`EMPRESA.dbf`) con los tipos de IVA de la tabla de FactuCont. Avisa de lo que no
/// tiene equivalente.
pub fn empresa(fila: &Fila, tabla: &TablaIva, avisos: &mut Vec<String>) -> DatosEmpresa {
    let ciudad = partir_ciudad(&fila.texto("CIUDAD"));
    let epigrafes: Vec<String> = (1..=10).map(|i| fila.texto(&format!("EPIGRAFE{i}"))).collect();
    let epigrafes = if epigrafes.iter().all(String::is_empty) {
        EPIGRAFES_FACTUCONT.map(String::from).to_vec()
    } else {
        epigrafes.iter().zip(EPIGRAFES_FACTUCONT).map(|(e, defecto)| if e.is_empty() { defecto.into() } else { e.clone() }).collect()
    };
    if fila.logico("TIPORET") {
        avisos.push("FactuCont aplicaba la retención sobre el total; Factora la aplica sobre la base imponible".into());
    }
    if !fila.texto("CLAVE").is_empty() {
        avisos.push("La clave de acceso de la empresa no se importa".into());
    }
    let iban = fila.texto("CCC");
    let iban_valido = iban_de_ccc(&iban);
    if !iban.is_empty() && iban_valido.is_none() {
        avisos.push(format!("La cuenta de la empresa «{iban}» no es un IBAN válido y no se importa"));
    }
    let tipos = tabla.tipos();
    DatosEmpresa {
        codigo: fila.texto("CODIGO"),
        nombre: fila.texto("NOMBRE"),
        nif: fila.texto("CIF"),
        direccion: fila.texto("DIRECCION"),
        codigo_postal: ciudad.codigo_postal,
        poblacion: ciudad.poblacion,
        provincia: ciudad.provincia,
        bic: if iban_valido.is_some() { fila.texto("BIC") } else { String::new() },
        iban: iban_valido.unwrap_or_default(),
        recargo_equivalencia: fila.logico("RE"),
        retencion: fila.decimal("RETENCION"),
        tipos_iva: if tipos.is_empty() { DatosEmpresa::default().tipos_iva } else { tipos },
        epigrafes_gasto: epigrafes,
        ..Default::default()
    }
}

/// Configuración de funcionamiento (`Empresa.ini`, apartados `[Funcionamiento]` y `[Listas]`).
pub fn configuracion(ini: &Ini) -> Configuracion {
    let f = "Funcionamiento";
    let defecto = Configuracion::default();
    let si_no = |clave: &str, valor: bool| ini.si_no(f, clave).unwrap_or(valor);
    let texto = |clave: &str, valor: &str| ini.valor(f, clave).filter(|v| !v.is_empty()).unwrap_or(valor).to_string();
    let conceptos = ini.lista("Listas", "Conceptos");
    Configuracion {
        resumir_articulos: si_no("Resumir artículos", defecto.resumir_articulos),
        descuento_cliente: if si_no("Descuento en líneas", false) { DestinoDescuento::Lineas } else { DestinoDescuento::General },
        aviso_existencias: si_no("Aviso existencias", defecto.aviso_existencias),
        borrar_plazos_pagados: si_no("Borrar plazos", defecto.borrar_plazos_pagados),
        actualizar_precio_compra: si_no("Modificar compra", defecto.actualizar_precio_compra),
        ajustar_iva_tiques: si_no("Ajustar tiques", defecto.ajustar_iva_tiques),
        concatenar_comentarios: si_no("Permitir concatenar", defecto.concatenar_comentarios),
        limitar_tiques: si_no("Impedir tiques 3000", defecto.limitar_tiques),
        dias_aviso_albaranes: ini.valor(f, "Días aviso alb").and_then(|d| d.parse().ok()).unwrap_or(defecto.dias_aviso_albaranes),
        sufijo_recibos: texto("Sufijo en recibos", &defecto.sufijo_recibos),
        texto_copia: texto("Texto copia", &defecto.texto_copia),
        texto_duplicado: texto("Texto duplicado", &defecto.texto_duplicado),
        conceptos_bancarios: if conceptos.is_empty() { defecto.conceptos_bancarios.clone() } else { conceptos },
        ..defecto
    }
}

/// Formas de pago de `[Listas]`, con los vencimientos interpretados como en FactuCont.
pub fn formas_pago(ini: &Ini) -> Vec<FormaPago> {
    ini.lista("Listas", "Formas de pago").into_iter().map(|nombre| FormaPago { vencimientos: interpretar(&nombre), nombre }).collect()
}

pub fn agente(fila: &Fila) -> DatosAgente {
    DatosAgente { codigo: fila.texto("CODIGO"), nombre: fila.texto("NOMBRE"), comision: fila.decimal("COMISION"), ..Default::default() }
}

/// Dirección para la ficha: la fiscal si la hay; la comercial, si es distinta, va a las notas.
fn direcciones(fila: &Fila, notas: &mut Vec<String>) -> (String, Poblacion) {
    let (dir, ciudad) = (fila.texto("DIRECCION"), fila.texto("CIUDAD"));
    let (dir_f, ciudad_f) = (fila.texto("DIRECCIONF"), fila.texto("CIUDADF"));
    if dir_f.is_empty() && ciudad_f.is_empty() {
        return (dir, partir_ciudad(&ciudad));
    }
    if (dir.as_str(), ciudad.as_str()) != (dir_f.as_str(), ciudad_f.as_str()) && !(dir.is_empty() && ciudad.is_empty()) {
        notas.push(format!("Dirección comercial: {dir}, {ciudad}"));
    }
    (dir_f, partir_ciudad(&ciudad_f))
}

/// Nombre comercial y fiscal (este vacío si coincide).
fn nombres(fila: &Fila) -> (String, String) {
    let (nombre, fiscal) = (fila.texto("NOMBRE"), fila.texto("NOMBREF"));
    match (nombre.is_empty(), fiscal == nombre) {
        (true, _) => (fiscal, String::new()),
        (false, true) => (nombre, String::new()),
        (false, false) => (nombre, fiscal),
    }
}

/// Cliente. Lo que la ficha de Factora no tiene (móvil, fax, web, contacto, descuento, forma y
/// días de pago, domiciliación, IBAN, mandato SEPA, campos libres) se conserva en las notas.
pub fn cliente(fila: &Fila) -> ClienteFactuCont {
    let mut notas = Vec::new();
    let (nombre, nombre_fiscal) = nombres(fila);
    let (direccion, ciudad) = direcciones(fila, &mut notas);
    let telefono = fila.texto("TELEFONO");
    let movil = fila.texto("MOVIL");
    if !telefono.is_empty() {
        anotar(&mut notas, "Móvil", &movil);
    }
    anotar(&mut notas, "Fax", &fila.texto("FAX"));
    anotar(&mut notas, "Web", &fila.texto("URL"));
    anotar(&mut notas, "Contacto", &fila.texto("CONTACTO"));
    anotar(&mut notas, "Forma de pago", &fila.texto("FORMAPAGO"));
    anotar(&mut notas, "Días de pago", &fila.texto("DIASPAGO"));
    anotar(&mut notas, "Domiciliación", &fila.texto("DOMICILIA"));
    let ccc = fila.texto("CCC");
    if !ccc.is_empty() {
        let cuenta = iban_de_ccc(&ccc).map_or_else(|| format!("{ccc} (no válido)"), |i| iban::agrupado(&i));
        let bic = fila.texto("BIC");
        notas.push(if bic.is_empty() { format!("IBAN: {cuenta}") } else { format!("IBAN: {cuenta} · BIC: {bic}") });
    }
    anotar(&mut notas, "Mandato SEPA", &fila.texto("SEPA_MANDA"));
    for i in 1..=3 {
        anotar(&mut notas, &format!("Libre {i}"), &fila.texto(&format!("LIBRE{i}")));
    }
    let tarifa = fila.decimal("TARIFA").to_string().parse::<u8>().unwrap_or(1);
    ClienteFactuCont {
        datos: factora_core::cliente::DatosCliente {
            codigo: fila.texto("CODIGO"),
            nombre,
            nombre_fiscal,
            nif: fila.texto("CIF"),
            direccion,
            codigo_postal: ciudad.codigo_postal,
            poblacion: ciudad.poblacion,
            provincia: ciudad.provincia,
            telefono: if telefono.is_empty() { movil } else { telefono },
            email: fila.texto("CORREOE"),
            tarifa: if (1..=3).contains(&tarifa) { tarifa } else { 1 },
            recargo_equivalencia: fila.logico("RECARGO"),
            retiene: fila.logico("RETIENE"),
            exento_iva: fila.logico("EXENTO"),
            comision: fila.decimal("COMISION"),
            descuento: fila.decimal("DESCUENTO"),
            ruta: fila.texto("RUTA"),
            notas: notas.join("\n"),
            ..Default::default()
        },
        agente: fila.texto("AGENTE"),
    }
}

/// Posición de epígrafe de FactuCont (`EPIGRAFE` N1, 0 a 9) → posición en la lista de la empresa.
fn epigrafe(fila: &Fila) -> Option<usize> {
    fila.numero("EPIGRAFE").and_then(|n| n.to_string().parse::<usize>().ok()).filter(|n| *n < 10)
}

pub fn proveedor(fila: &Fila) -> DatosProveedor {
    let mut notas = Vec::new();
    let (nombre, nombre_fiscal) = nombres(fila);
    let (direccion, ciudad) = direcciones(fila, &mut notas);
    let telefono = fila.texto("TELEFONO");
    let movil = fila.texto("MOVIL");
    if !telefono.is_empty() {
        anotar(&mut notas, "Móvil", &movil);
    }
    anotar(&mut notas, "Fax", &fila.texto("FAX"));
    anotar(&mut notas, "Forma de pago", &fila.texto("FORMAPAGO"));
    anotar(&mut notas, "Días de pago", &fila.texto("DIASPAGO"));
    for i in 1..=3 {
        anotar(&mut notas, &format!("Libre {i}"), &fila.texto(&format!("LIBRE{i}")));
    }
    DatosProveedor {
        codigo: fila.texto("CODIGO"),
        nombre,
        nombre_fiscal,
        nif: fila.texto("CIF"),
        direccion,
        codigo_postal: ciudad.codigo_postal,
        poblacion: ciudad.poblacion,
        provincia: ciudad.provincia,
        telefono: if telefono.is_empty() { movil } else { telefono },
        email: fila.texto("CORREOE"),
        web: fila.texto("URL"),
        contacto: fila.texto("CONTACTO"),
        epigrafe: epigrafe(fila),
        retencion: fila.decimal("RETENCION"),
        exento_iva: fila.logico("EXENTO"),
        notas: notas.join("\n"),
        ..Default::default()
    }
}

/// Artículo. El IVA es la posición en la tabla de impuestos; un margen solo se conserva si da el
/// mismo precio que guardó FactuCont (si no, la tarifa queda como precio fijo).
pub fn articulo(fila: &Fila, tabla: &TablaIva) -> Result<ArticuloFactuCont, String> {
    let codigo = fila.texto("CODIGO");
    let posicion = fila.decimal("IVA").to_string().parse::<usize>().ok();
    let iva = posicion
        .and_then(|p| tabla.iva(p))
        .ok_or_else(|| format!("la posición de IVA {} no existe en la tabla de impuestos", fila.texto("IVA")))?;
    let compra = ajustar_escala(fila.decimal("COMPRA"));
    let tarifas = [1, 2, 3].map(|i| {
        let precio = ajustar_escala(fila.decimal(&format!("VENTA{i}")));
        let margen = fila.numero(&format!("MARGEN{i}")).filter(|m| precio_con_margen(compra, *m) == precio).map(|m| m.normalize());
        Tarifa { margen, precio }
    });
    let descripcion = fila.texto("DESCRIPCIO");
    Ok(ArticuloFactuCont {
        datos: DatosArticulo {
            descripcion: if descripcion.is_empty() { codigo.clone() } else { descripcion },
            codigo,
            familia: fila.texto("FAMILIA"),
            referencia_proveedor: fila.texto("RFAPROV"),
            precio_compra: compra,
            tarifas,
            iva,
            iva_incluido: fila.logico("IVAINCL"),
            descuento: fila.decimal("DESCUENTO"),
            sin_descuento: fila.logico("SINDTO"),
            comision: fila.decimal("COMISION"),
            existencias_minimas: fila.decimal("STOCKMIN").max(Decimal::ZERO),
            ..Default::default()
        },
        proveedor: fila.texto("PROVEEDOR"),
        existencias: fila.decimal("STOCK"),
    })
}

/// Clave de agrupación de líneas y plazos: letra del tipo + `NUMERO` tal cual (10 caracteres).
pub fn referencia(tipo: TipoDocumento, numero_crudo: &str) -> String {
    format!("{}{:<10}", tipo.letra(), numero_crudo)
}

/// Línea de `CONTENI`: (referencia del documento, nº de línea, línea). Las tallas y colores que
/// no estén en `variantes` se le añaden.
pub fn linea(fila: &Fila, variantes: &mut Variantes) -> Option<(String, u32, Linea)> {
    let rfalin = fila.crudo("RFALIN");
    let caracteres: Vec<char> = rfalin.chars().collect();
    if caracteres.len() < 12 {
        return None;
    }
    let referencia: String = caracteres[..11].iter().collect();
    let orden = caracteres[11..].iter().collect::<String>().trim().parse().unwrap_or(0);
    let pesetas = en_pesetas(fila);
    let concepto = fila.texto("CONCEPTO");
    let linea = if fila.logico("COMENTARIO") {
        Linea::comentario(concepto)
    } else {
        let codigo = fila.texto("CODIGO");
        let (_, talla, color) = variantes.partir(fila.crudo("CTC"));
        Linea {
            descripcion: if concepto.is_empty() && codigo.is_empty() { "(sin concepto)".into() } else { concepto },
            codigo,
            cantidad: ajustar_escala(fila.decimal("CANTIDAD")),
            precio: euros(ajustar_escala(fila.decimal("PRECIO")), pesetas, 5),
            descuento: fila.decimal("DESCUENTO"),
            iva: fila.decimal("IVA"),
            comentario: false,
            mueve_stock: fila.logico("VALESTOCK"),
            articulo_id: None,
            talla,
            color,
            lote: fila.texto("LOTE"),
            caducidad: caducidad(fila),
        }
    };
    Some((referencia, orden, linea))
}

/// Plazo de `PLAZOS`: (referencia del documento, plazo sin numerar). Las filas de cargo (`TIPO=1`)
/// no son plazos.
pub fn plazo(fila: &Fila, fecha_documento: Option<NaiveDate>) -> Option<(String, Plazo)> {
    let tipo = fila.texto("TIPO");
    if tipo == "1" {
        return None;
    }
    let vencimiento = fila.fecha("FECHA").or(fecha_documento).unwrap_or_default();
    Some((
        fila.crudo("REFERENCIA").to_string(),
        Plazo { numero: 0, vencimiento, importe: euros(fila.decimal("IMPORTE"), en_pesetas(fila), 2), pagado: tipo.eq_ignore_ascii_case("X") },
    ))
}

/// Documento de origen citado en una línea de comentario «===== albarán nº 2600001 de 20/10/2026 =====».
pub fn origen_de_comentario(texto: &str, fecha: NaiveDate) -> Option<ClaveDocumento> {
    let minusculas = texto.to_lowercase();
    let (antes, despues) = minusculas.split_once("nº")?;
    let tipo = match antes.trim_matches(|c: char| c == '=' || c.is_whitespace()).rsplit(' ').next()? {
        "albarán" | "albaran" => TipoDocumento::Albaran,
        "presupuesto" => TipoDocumento::Presupuesto,
        "pedido" => TipoDocumento::PedidoProveedor,
        "tique" | "venta" => TipoDocumento::Tique,
        _ => return None,
    };
    let numero = despues.split(" de ").next()?.trim().to_uppercase();
    let (serie, cifras) = match numero.split_once('/') {
        Some((serie, cifras)) => (serie.trim().to_string(), cifras.trim().to_string()),
        None => {
            let serie: String = numero.chars().take_while(char::is_ascii_alphabetic).collect();
            (serie.clone(), numero[serie.len()..].trim().to_string())
        }
    };
    let (serie, ejercicio, numero) = numero_documento(&format!("{serie:<3}{cifras:>7}"), fecha).ok()?;
    Some(ClaveDocumento { tipo, serie, ejercicio, numero })
}

/// Documento de cabecera (`INGRESO`, `ALBARAN`, `PRESUPU`, `MOSTRAD`, `GASTOS`, `PEDIDOS`) con
/// sus líneas (ya ordenadas) y plazos. Devuelve también los avisos.
pub fn documento(
    tipo: TipoDocumento,
    fila: &Fila,
    lineas: Vec<Linea>,
    plazos: Vec<Plazo>,
) -> Result<(DocumentoFactuCont, Vec<String>), String> {
    let fecha = fila.fecha("FECHA").ok_or("no tiene fecha")?;
    let (serie, ejercicio, numero) = numero_documento(fila.crudo("NUMERO"), fecha)?;
    let clave = ClaveDocumento { tipo, serie: serie.clone(), ejercicio, numero };
    let mut avisos = Vec::new();
    let pesetas = en_pesetas(fila);
    if pesetas {
        avisos.push(format!("{}: importes convertidos de pesetas a euros", clave.texto()));
    }
    if ejercicio != fecha.year() {
        avisos.push(format!("{}: el año del número no coincide con el de la fecha ({})", clave.texto(), fecha.format("%d/%m/%Y")));
    }
    let bases: Vec<BaseFactuCont> = (1..=5)
        .map(|i| BaseFactuCont { iva: fila.decimal(&format!("IVA{i}")), base: euros(fila.decimal(&format!("BASE{i}")), pesetas, 2) })
        .filter(|b| !b.base.is_zero())
        .collect();
    let exento = fila.logico("EXENTO");
    let recargo = !exento
        && (1..=5).any(|i| !fila.decimal(&format!("RE{i}")).is_zero() && !fila.decimal(&format!("BASE{i}")).is_zero());
    let ciudad = partir_ciudad(&fila.texto("CIUDADF"));
    let origenes = lineas.iter().filter(|l| l.comentario).filter_map(|l| origen_de_comentario(&l.descripcion, fecha)).collect();
    let forma = fila.texto("FORMAPAGO");
    let deducible = fila.numero("DEDUCIBLE").is_none_or(|d| d != Decimal::ONE);
    let datos = DatosDocumento {
        tipo,
        serie,
        fecha,
        fecha_operacion: fila.fecha("FECHAOPERA").filter(|f| *f != fecha && *f <= fecha),
        tercero: Tercero {
            id: None,
            nombre: fila.texto("NOMBREF"),
            nif: fila.texto("CIF"),
            direccion: fila.texto("DIRECCIONF"),
            codigo_postal: ciudad.codigo_postal,
            poblacion: ciudad.poblacion,
            provincia: ciudad.provincia,
            pais: String::new(),
        },
        condiciones: Condiciones {
            descuento_general: fila.decimal("DESCUENTO"),
            iva_incluido: fila.logico("IVAINCL"),
            recargo_equivalencia: recargo,
            retencion: fila.decimal("RETENCION"),
            exento,
            ..Default::default()
        },
        lineas,
        forma_pago: (!forma.is_empty()).then(|| FormaPago { vencimientos: interpretar(&forma), nombre: forma }),
        plazos: plazos.into_iter().enumerate().map(|(i, p)| Plazo { numero: u32::try_from(i + 1).unwrap_or(u32::MAX), ..p }).collect(),
        agente_id: None,
        comision: fila.decimal("COMISION"),
        notas: String::new(),
        referencia_externa: fila.texto("NUMFACTURA"),
        epigrafe: if tipo.lado() == factora_core::documento::Lado::Compra { epigrafe(fila) } else { None },
        deducible,
        recibido: fila.logico("RECIBIDO"),
    };
    let documento = DocumentoFactuCont {
        clave,
        datos,
        agente: fila.texto("AGENTE"),
        bases,
        retenido: euros(fila.decimal("RETENIDO"), pesetas, 2),
        pendiente: euros(fila.decimal("PENDIENTE"), pesetas, 2),
        convertido: fila.logico("FACTURADO"),
        origenes,
    };
    Ok((documento, avisos))
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::dbf::{Campo, Tabla};

    fn tabla(campos: &[(&str, &str)]) -> Tabla {
        Tabla::nueva(
            campos.iter().map(|(c, _)| Campo::c(c, 120)).collect(),
            vec![(false, campos.iter().map(|(_, v)| (*v).to_string()).collect())],
        )
    }

    fn fecha(a: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    #[test]
    fn parte_ciudad_en_cp_poblacion_y_provincia() {
        let p = partir_ciudad("21240, Aroche (Huelva)");
        assert_eq!((p.codigo_postal.as_str(), p.poblacion.as_str(), p.provincia.as_str()), ("21240", "Aroche", "Huelva"));
        assert_eq!(partir_ciudad("21240 Aroche").poblacion, "Aroche");
        assert_eq!(partir_ciudad(" 21240 "), Poblacion { codigo_postal: "21240".into(), ..Default::default() });
        assert_eq!(partir_ciudad("Granada"), Poblacion { poblacion: "Granada".into(), ..Default::default() });
        assert_eq!(partir_ciudad("1234, Lisboa").poblacion, "1234, Lisboa", "un CP que no tiene 5 cifras no se separa");
        assert_eq!(partir_ciudad("(Huelva)").poblacion, "(Huelva)");
    }

    #[test]
    fn iban_a_partir_del_ccc() {
        assert_eq!(iban_de_ccc("ES36 1563 8328 2478 8365 3330").as_deref(), Some("ES3615638328247883653330"));
        assert_eq!(iban_de_ccc("2100-0418-45-0200051332").as_deref(), Some("ES9121000418450200051332"), "CCC antiguo de 20 cifras");
        assert_eq!(iban_de_ccc("ES36 1563 8328 2478 8365 3331"), None);
        assert_eq!(iban_de_ccc("  "), None);
    }

    #[test]
    fn numero_con_serie_ejercicio_y_contador() {
        let f = fecha(2026, 10, 20);
        assert_eq!(numero_documento("   2600001", f), Ok((String::new(), 2026, 1)));
        assert_eq!(numero_documento("B  2600042", f), Ok(("B".into(), 2026, 42)));
        assert_eq!(numero_documento("ab12512345", f), Ok(("AB1".into(), 2025, 12345)));
        assert_eq!(numero_documento("   9900001", fecha(2001, 1, 2)), Ok((String::new(), 1999, 1)), "del siglo anterior");
        assert_eq!(numero_documento("        17", f), Ok((String::new(), 2026, 17)), "sin año en el número");
        assert!(numero_documento("   26A0001", f).is_err());
        assert!(numero_documento("Ñ  2600001", f).is_err());
        assert!(numero_documento("          ", f).is_err());
    }

    #[test]
    fn tabla_de_impuestos_por_posicion() {
        let t = TablaIva::default();
        assert_eq!(t.iva(4), Some(dec!(21)), "21 % es la posición 4 en la demo");
        assert_eq!(t.iva(0), Some(dec!(0)));
        assert_eq!(t.iva(9), None);
        assert_eq!(t.tipos(), [dec!(21), dec!(10), dec!(5), dec!(4), dec!(0)]);
        assert_eq!(t.0[1], (dec!(4), dec!(0.5)));
        assert_eq!(tipo_por_letra('m'), Some(TipoDocumento::Tique));
        assert_eq!(tipo_por_letra('D'), Some(TipoDocumento::PedidoProveedor));
        assert_eq!(tipo_por_letra('Z'), None);
    }

    #[test]
    fn empresa_con_sus_datos_y_avisos() {
        let t = tabla(&[
            ("CODIGO", "00001"),
            ("NOMBRE", "ACME"),
            ("DIRECCION", "Calle sin número"),
            ("CIUDAD", "21240, Aroche (Huelva)"),
            ("CIF", "12345671F"),
            ("RETENCION", "21.00"),
            ("TIPORET", "T"),
            ("EPIGRAFE2", "Nóminas"),
            ("RE", "T"),
            ("CCC", "ES36 1563 8328 2478 8365 3330"),
            ("BIC", "NTSBESM1XXX"),
            ("CLAVE", "secreta"),
        ]);
        let mut avisos = Vec::new();
        let e = empresa(&t.filas().next().unwrap(), &TablaIva::default(), &mut avisos);
        assert_eq!((e.codigo.as_str(), e.codigo_postal.as_str(), e.provincia.as_str()), ("00001", "21240", "Huelva"));
        assert_eq!((e.iban.as_str(), e.bic.as_str()), ("ES3615638328247883653330", "NTSBESM1XXX"));
        assert!(e.recargo_equivalencia);
        assert_eq!(e.retencion, dec!(21));
        assert_eq!(e.tipos_iva[0], dec!(21));
        assert_eq!(e.epigrafes_gasto[..3], ["Sueldos y salarios", "Nóminas", "Compras y servicios"]);
        assert_eq!(avisos.len(), 2, "{avisos:?}");
        let ok = DatosEmpresa { ejercicio: 2026, ..e }.validar();
        assert!(ok.is_ok(), "{ok:?}");
    }

    #[test]
    fn configuracion_y_listas_de_empresa_ini() {
        let ini = Ini::desde_texto(
            "[Funcionamiento]\nResumir artículos=Sí\nDescuento en líneas=Sí\nBorrar plazos=Sí\nImpedir tiques 3000=No\n\
             Días aviso alb=7\nTexto copia=\n[Listas]\nFormas de pago=(Contado,\"30/60 días\")\nConceptos=(Cheque,Recibo)\n",
        );
        let c = configuracion(&ini);
        assert!(c.resumir_articulos && c.borrar_plazos_pagados && !c.limitar_tiques);
        assert_eq!(c.descuento_cliente, DestinoDescuento::Lineas);
        assert_eq!((c.dias_aviso_albaranes, c.texto_copia.as_str()), (7, "COPIA"));
        assert_eq!(c.conceptos_bancarios, ["Cheque", "Recibo"]);
        assert!(c.clone().validar().is_ok());
        let f = formas_pago(&ini);
        assert_eq!(f[1].vencimientos.len(), 2);
    }

    #[test]
    fn cliente_con_direccion_fiscal_y_notas() {
        let t = tabla(&[
            ("CODIGO", "000001"),
            ("NOMBRE", "Cliente 1"),
            ("DIRECCION", "Tienda"),
            ("CIUDAD", "21240, Aroche (Huelva)"),
            ("NOMBREF", "Cliente Uno SL"),
            ("DIRECCIONF", "Oficina"),
            ("CIUDADF", "21001, Huelva"),
            ("CIF", "75546719E"),
            ("TARIFA", "2"),
            ("DESCUENTO", "5.00"),
            ("RETIENE", "T"),
            ("MOVIL", "64789098"),
            ("CORREOE", "correo@gmail.com"),
            ("AGENTE", "001"),
            ("FORMAPAGO", "30 días"),
            ("CCC", "2100 0418 45 0200051332"),
            ("BIC", "CAIXESBBXXX"),
            ("LIBRE2", "VIP"),
        ]);
        let c = cliente(&t.filas().next().unwrap());
        let d = &c.datos;
        assert_eq!((d.nombre.as_str(), d.nombre_fiscal.as_str(), d.direccion.as_str()), ("Cliente 1", "Cliente Uno SL", "Oficina"));
        assert_eq!((d.codigo_postal.as_str(), d.poblacion.as_str()), ("21001", "Huelva"));
        assert_eq!((d.telefono.as_str(), d.tarifa, d.retiene), ("64789098", 2, true));
        assert_eq!((c.agente.as_str(), d.descuento), ("001", dec!(5)));
        for texto in ["Dirección comercial: Tienda", "Forma de pago: 30 días", "IBAN: ES91 2100 0418 4502 0005 1332 · BIC: CAIXESBBXXX", "Libre 2: VIP"] {
            assert!(d.notas.contains(texto), "falta «{texto}» en {}", d.notas);
        }
        assert!(d.clone().validar().is_ok());
    }

    #[test]
    fn proveedor_con_epigrafe_y_retencion() {
        let t = tabla(&[("CODIGO", "000001"), ("NOMBRE", "Proveedor"), ("CIUDAD", "21240"), ("CIF", "12345671F"), ("URL", "x.es"), ("EPIGRAFE", "4"), ("RETENCION", "15.00")]);
        let p = proveedor(&t.filas().next().unwrap());
        assert_eq!((p.codigo_postal.as_str(), p.web.as_str(), p.epigrafe, p.retencion), ("21240", "x.es", Some(4), dec!(15)));
        assert!(p.validar().is_ok());
    }

    #[test]
    fn articulo_con_iva_por_posicion_y_margenes() {
        let t = tabla(&[
            ("CODIGO", "ART1"),
            ("DESCRIPCIO", "Tornillo"),
            ("COMPRA", "5.00000"),
            ("MARGEN1", "100.00"),
            ("VENTA1", "10.00000"),
            ("MARGEN2", "50.00"),
            ("VENTA2", "8.00000"),
            ("VENTA3", "0.00000"),
            ("IVA", "4"),
            ("STOCK", "90.000"),
            ("PROVEEDOR", "Proveedor de mentira"),
        ]);
        let a = articulo(&t.filas().next().unwrap(), &TablaIva::default()).unwrap();
        assert_eq!((a.datos.iva, a.existencias, a.proveedor.as_str()), (dec!(21), dec!(90), "Proveedor de mentira"));
        assert_eq!(a.datos.precio_compra.to_string(), "5.00");
        assert_eq!(a.datos.tarifas[0], Tarifa { margen: Some(dec!(100)), precio: dec!(10.00) });
        assert_eq!(a.datos.tarifas[1], Tarifa { margen: None, precio: dec!(8.00) }, "el margen no da ese precio: precio fijo");
        let mala = tabla(&[("CODIGO", "X"), ("IVA", "7")]);
        assert!(articulo(&mala.filas().next().unwrap(), &TablaIva::default()).unwrap_err().contains("posición de IVA 7"));
    }

    #[test]
    fn lineas_y_plazos() {
        let t = tabla(&[("RFALIN", "FB  26000010002"), ("CODIGO", "SB1"), ("CONCEPTO", "Servicio"), ("CANTIDAD", "2.000"), ("PRECIO", "0.00500"), ("DESCUENTO", "7.50"), ("IVA", "21.00"), ("VALESTOCK", "T")]);
        let v = &mut Variantes::default();
        let (referencia_, orden, l) = linea(&t.filas().next().unwrap(), v).unwrap();
        assert_eq!((referencia_.as_str(), orden), ("FB  2600001", 2));
        assert_eq!(referencia_, referencia(TipoDocumento::Factura, "B  2600001"));
        assert_eq!((l.cantidad.to_string().as_str(), l.precio, l.descuento, l.mueve_stock), ("2.00", dec!(0.005), dec!(7.5), true));
        assert_eq!((l.talla.as_str(), l.color.as_str(), l.lote.as_str(), l.caducidad), ("", "", "", None), "sin columnas de variantes");
        let c = tabla(&[("RFALIN", "M   26000030001"), ("COMENTARIO", "T"), ("VALESTOCK", "T")]);
        let (_, _, l) = linea(&c.filas().next().unwrap(), v).unwrap();
        assert!(l.comentario && !l.mueve_stock);
        let pesetas = tabla(&[("RFALIN", "A   01000010001"), ("CANTIDAD", "1"), ("PRECIO", "1000"), ("EURO", "F")]);
        assert_eq!(linea(&pesetas.filas().next().unwrap(), v).unwrap().2.precio, dec!(6.01012));
        // Con tallas y colores (CTC) o con trazabilidad (LOTE, CADUCIDAD).
        let moda = tabla(&[("RFALIN", "F   26000080001"), ("CODIGO", "ART1"), ("CANTIDAD", "2"), ("CTC", "ART1          01  0000000")]);
        let (_, _, l) = linea(&moda.filas().next().unwrap(), v).unwrap();
        assert_eq!((l.talla.as_str(), l.color.as_str()), ("01", "Negro"));
        let lote = tabla(&[("RFALIN", "F   26000080001"), ("CODIGO", "ART1"), ("LOTE", "AL-77"), ("CADUCIDAD", "20271231")]);
        let (_, _, l) = linea(&lote.filas().next().unwrap(), v).unwrap();
        assert_eq!((l.lote.as_str(), l.caducidad), ("AL-77", Some(fecha(2027, 12, 31))));
        let inicial = tabla(&[("RFALIN", "F   26000080001"), ("CODIGO", "X"), ("LOTE", "AA-0000"), ("CADUCIDAD", "10000101")]);
        assert_eq!(linea(&inicial.filas().next().unwrap(), v).unwrap().2.caducidad, None, "01/01/1000 = sin caducidad");

        let cargo = tabla(&[("REFERENCIA", "F   2600007"), ("TIPO", "1"), ("IMPORTE", "-121.00")]);
        assert!(plazo(&cargo.filas().next().unwrap(), None).is_none());
        let pagado = tabla(&[("REFERENCIA", "F   2600007"), ("TIPO", "X"), ("FECHA", "20261120"), ("IMPORTE", "40.33")]);
        let (r, p) = plazo(&pagado.filas().next().unwrap(), None).unwrap();
        assert_eq!((r.as_str(), p.vencimiento, p.importe, p.pagado), ("F   2600007", fecha(2026, 11, 20), dec!(40.33), true));
        let pendiente = tabla(&[("REFERENCIA", "F   2600007"), ("IMPORTE", "26.89")]);
        let (_, p) = plazo(&pendiente.filas().next().unwrap(), Some(fecha(2026, 10, 20))).unwrap();
        assert_eq!((p.vencimiento, p.pagado), (fecha(2026, 10, 20), false));
    }

    #[test]
    fn origen_en_las_cabeceras_de_albaran() {
        let f = fecha(2026, 10, 20);
        let o = origen_de_comentario("===== albarán nº 2600002 de 20/10/2026 =====", f).unwrap();
        assert_eq!(o, ClaveDocumento { tipo: TipoDocumento::Albaran, serie: String::new(), ejercicio: 2026, numero: 2 });
        let b = origen_de_comentario("===== Presupuesto nº B/2600003 de 01/10/2026 =====", f).unwrap();
        assert_eq!((b.tipo, b.serie.as_str(), b.numero), (TipoDocumento::Presupuesto, "B", 3));
        assert_eq!(origen_de_comentario("===== albarán nº B  2600004 de 1/1/2026 =====", f).unwrap().serie, "B");
        assert!(origen_de_comentario("Portes incluidos", f).is_none());
    }

    #[test]
    fn documento_completo() {
        let t = tabla(&[
            ("NUMERO", "B  2600007"),
            ("FECHA", "20261020"),
            ("NOMBREF", "Cliente 1"),
            ("CIUDADF", "21240, Aroche (Huelva)"),
            ("CIF", "75546719E"),
            ("BASE1", "27.26"),
            ("IVA1", "21.00"),
            ("RE1", "5.20"),
            ("BASE2", "0.00"),
            ("IVA2", "0.00"),
            ("RE2", "1.40"),
            ("DESCUENTO", "5.00"),
            ("RETENCION", "21.00"),
            ("RETENIDO", "5.72"),
            ("PENDIENTE", "80.67"),
            ("FECHAOPERA", "20261001"),
            ("FORMAPAGO", "30/60/90 días"),
            ("AGENTE", "Ana"),
            ("FACTURADO", "T"),
        ]);
        let lineas = vec![Linea::comentario("===== albarán nº 2600001 de 20/10/2026 =====")];
        let plazos = vec![Plazo { numero: 0, vencimiento: fecha(2026, 11, 20), importe: dec!(10), pagado: true }; 2];
        let (d, avisos) = documento(TipoDocumento::Factura, &t.filas().next().unwrap(), lineas, plazos).unwrap();
        assert!(avisos.is_empty());
        assert_eq!(d.clave.texto(), "factura B/2600007");
        assert_eq!(d.bases, [BaseFactuCont { iva: dec!(21), base: dec!(27.26) }]);
        assert!(d.datos.condiciones.recargo_equivalencia, "RE en un grupo con base");
        assert_eq!((d.datos.condiciones.descuento_general, d.datos.condiciones.retencion), (dec!(5), dec!(21)));
        assert_eq!((d.retenido, d.pendiente, d.agente.as_str(), d.convertido), (dec!(5.72), dec!(80.67), "Ana", true));
        assert_eq!(d.datos.fecha_operacion, Some(fecha(2026, 10, 1)));
        assert_eq!(d.datos.forma_pago.as_ref().unwrap().vencimientos.len(), 3);
        assert_eq!(d.datos.plazos.iter().map(|p| p.numero).collect::<Vec<_>>(), [1, 2], "plazos renumerados");
        assert_eq!(d.datos.tercero.poblacion, "Aroche");
        assert_eq!(d.origenes.len(), 1);

        let gasto = tabla(&[("NUMERO", "   2500001"), ("FECHA", "20260105"), ("NUMFACTURA", "F-77"), ("EPIGRAFE", "2"), ("DEDUCIBLE", "1"), ("EURO", "F"), ("BASE1", "1000"), ("IVA1", "16")]);
        let (g, avisos) = documento(TipoDocumento::Gasto, &gasto.filas().next().unwrap(), vec![], vec![]).unwrap();
        assert_eq!((g.datos.referencia_externa.as_str(), g.datos.epigrafe, g.datos.deducible), ("F-77", Some(2), false));
        assert_eq!(g.bases[0].base, dec!(6.01));
        assert_eq!(avisos.len(), 2, "pesetas y año distinto: {avisos:?}");
        let sin_fecha = tabla(&[("NUMERO", "   2600001")]);
        assert!(documento(TipoDocumento::Factura, &sin_fecha.filas().next().unwrap(), vec![], vec![]).is_err());
    }
}
