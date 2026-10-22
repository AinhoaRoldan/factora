//! Ficheros de presentación de las declaraciones informativas anuales 347, 180 y 190 con el
//! diseño de registro de la AEAT: un registro de declarante (tipo 1) y uno por declarado o
//! perceptor (tipo 2), todos de 500 posiciones, en ISO-8859-1.
//!
//! Fuentes (Sede electrónica de la AEAT, «Diseños de registro»):
//! - 347: `static_files/Sede/Disenyo_registro/DR_300_399/archivos/347.pdf` («Ejercicio 2025 y siguientes»).
//! - 180: `static_files/Sede/Disenyo_registro/DR_100_199/archivos_23/DR_Mod_180_2023.pdf` (ejercicio 2023,
//!   el último publicado).
//! - 190: `static_files/Sede/Disenyo_registro/DR_100_199/archivos_25/DISENOS_LOGICOS_190_2025.pdf`.
//!
//! Lo que Factora no sabe (y por eso avisa en vez de inventar):
//! - 190, clave A (nóminas): año de nacimiento, situación familiar, contrato… del trabajador. Se
//!   dejan a cero y hay que completarlos antes de presentar.
//! - 180: datos catastrales del inmueble. Se toma el domicilio de la empresa como inmueble
//!   arrendado (el caso habitual: el local donde trabaja) y la referencia catastral de las
//!   opciones; sin ella, situación 4 («sin referencia catastral»). Tipo de vía, numeración y
//!   código INE del municipio se dejan en blanco.
//! - Los diseños no dicen cómo se separan los registros en el fichero: se usa CR LF, como los
//!   ficheros de texto que admite la presentación por fichero (no contrastado).
//! - Isla de La Palma (código 53 del 180) no se distingue: se usa la provincia del código postal.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::aeat::{Registro, alfanumerico, cifras, importe, importe_con_signo, latin1, nif, numerico, provincia_de_codigo_postal};
use super::retenciones::{Perceptor, Renta, ResumenAnualRetenciones};
use super::terceros::Modelo347;
use crate::empresa::DatosEmpresa;
use crate::nif as validacion_nif;

/// Longitud de los registros de 347, 180 y 190.
pub const LONGITUD_REGISTRO: usize = 500;

/// Datos de la presentación que no están en la ficha de la empresa (todos opcionales).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesPresentacion {
    /// Teléfono de la persona de contacto; por defecto el de la empresa.
    pub telefono: String,
    /// Apellidos y nombre de la persona de contacto; por defecto la razón social.
    pub contacto: String,
    /// Número identificativo de la declaración (13 cifras que empiezan por el código del modelo);
    /// por defecto modelo + ejercicio + 000001.
    pub numero_justificante: String,
    /// 180: referencia catastral del inmueble arrendado.
    pub referencia_catastral: String,
    /// 303: opciones del cálculo (las mismas que en pantalla); por defecto, las de siempre.
    pub iva: Option<super::iva::OpcionesIva>,
    /// 130: opciones del cálculo; por defecto, las de siempre.
    pub irpf: Option<super::irpf::OpcionesIrpf>,
}

/// Fichero listo para presentar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FicheroAeat {
    /// "347", "180", "190" o "390".
    pub modelo: String,
    /// Nombre de fichero propuesto.
    pub nombre: String,
    /// Registros (o páginas, en el 390) del fichero.
    pub registros: usize,
    /// Contenido como texto; se guarda en ISO-8859-1 con [`FicheroAeat::bytes`].
    pub contenido: String,
    /// Datos que faltan o que conviene revisar antes de presentar.
    pub avisos: Vec<String>,
}

impl FicheroAeat {
    /// Bytes del fichero en ISO-8859-1.
    pub fn bytes(&self) -> Vec<u8> {
        latin1(&self.contenido)
    }

    pub(crate) fn nombre_de(modelo: &str, ejercicio: i32) -> String {
        format!("modelo-{modelo}-{ejercicio}.txt")
    }

    fn de_registros(modelo: &str, ejercicio: i32, registros: &[Registro], avisos: Vec<String>) -> Self {
        let contenido = registros.iter().map(|r| r.texto() + "\r\n").collect();
        Self { modelo: modelo.into(), nombre: Self::nombre_de(modelo, ejercicio), registros: registros.len(), contenido, avisos }
    }
}

/// Datos identificativos del declarante (la empresa) y de la persona de contacto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declarante {
    pub nif: String,
    pub nombre: String,
    pub telefono: String,
    pub contacto: String,
    pub email: String,
    pub direccion: String,
    pub poblacion: String,
    pub codigo_postal: String,
}

impl Declarante {
    pub fn de(empresa: &DatosEmpresa, opciones: &OpcionesPresentacion) -> Self {
        let elegir = |propio: &str, defecto: &str| if propio.trim().is_empty() { defecto.trim().to_string() } else { propio.trim().to_string() };
        Self {
            nif: empresa.nif.clone(),
            nombre: empresa.nombre_facturacion().to_string(),
            telefono: elegir(&opciones.telefono, &empresa.telefono),
            contacto: elegir(&opciones.contacto, empresa.nombre_facturacion()),
            email: empresa.email.trim().to_string(),
            direccion: empresa.direccion.clone(),
            poblacion: empresa.poblacion.clone(),
            codigo_postal: empresa.codigo_postal.clone(),
        }
    }

    fn avisos(&self, avisos: &mut Vec<String>) {
        if validacion_nif::validar(&self.nif).is_err() {
            avisos.push(format!("El NIF de la empresa («{}») no es válido: corríjalo en los datos de la empresa.", self.nif));
        }
        if cifras(&self.telefono, 9) == "000000000" {
            avisos.push("Falta el teléfono de contacto.".into());
        }
    }
}

/// Número identificativo de la declaración: el dado si son 13 cifras que empiezan por el
/// modelo; si no, modelo + ejercicio + 000001.
fn numero_identificativo(modelo: &str, ejercicio: i32, opciones: &OpcionesPresentacion, avisos: &mut Vec<String>) -> String {
    let dado = opciones.numero_justificante.trim();
    if dado.len() == 13 && dado.chars().all(|c| c.is_ascii_digit()) && dado.starts_with(modelo) {
        return dado.to_string();
    }
    if !dado.is_empty() {
        avisos.push(format!("El número de justificante «{dado}» no tiene 13 cifras empezando por {modelo}: se usa uno propio."));
    }
    format!("{modelo}{}{}", numerico(u64::try_from(ejercicio).unwrap_or(0), 4), "000001")
}

/// Posiciones 1-135 del registro de declarante (comunes a los tres modelos).
fn registro_declarante(modelo: &str, ejercicio: i32, d: &Declarante, numero: &str) -> Registro {
    let mut r = Registro::new(LONGITUD_REGISTRO);
    r.poner(1, "1")
        .poner(2, modelo)
        .poner(5, &ejercicio_4(ejercicio))
        .poner(9, &nif(&d.nif))
        .poner(18, &alfanumerico(&d.nombre, 40))
        .poner(58, "T")
        .poner(59, &cifras(&d.telefono, 9))
        .poner(68, &alfanumerico(&d.contacto, 40))
        .poner(108, numero)
        .poner(123, &numerico(0, 13));
    r
}

/// Posiciones 1-75 del registro de declarado o perceptor.
fn registro_declarado(modelo: &str, ejercicio: i32, declarante: &str, nif_declarado: &str, nombre: &str) -> Registro {
    let mut r = Registro::new(LONGITUD_REGISTRO);
    r.poner(1, "2")
        .poner(2, modelo)
        .poner(5, &ejercicio_4(ejercicio))
        .poner(9, &nif(declarante))
        .poner(18, &nif_declarado_o_blancos(nif_declarado))
        .poner(36, &alfanumerico(nombre, 40));
    r
}

fn ejercicio_4(ejercicio: i32) -> String {
    numerico(u64::try_from(ejercicio).unwrap_or(0), 4)
}

/// NIF del declarado: los NIF españoles a la derecha con ceros; sin NIF, blancos.
fn nif_declarado_o_blancos(texto: &str) -> String {
    if texto.trim().is_empty() { " ".repeat(9) } else { nif(texto) }
}

/// País extranjero de un tercero: código de dos letras si se ha escrito así y no es «ES».
/// `Some(None)` = extranjero sin código reconocible.
fn pais_extranjero(pais: &str) -> Option<Option<String>> {
    let p = pais.trim().to_uppercase();
    if p.is_empty() || matches!(p.as_str(), "ES" | "ESP" | "ESPAÑA" | "ESPANA" | "SPAIN") {
        return None;
    }
    Some((p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic())).then_some(p))
}

/// Estados miembros de la UE con su prefijo de NIF-IVA (lista del diseño del 347; «XI» es
/// Irlanda del Norte).
const PAISES_UE: [&str; 27] = [
    "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "EL", "FI", "FR", "HR", "HU", "IE", "IT", "LT", "LU", "LV", "MT", "NL",
    "PL", "PT", "RO", "SE", "SI", "SK", "XI",
];

/// «NIF operador comunitario» (posiciones 264-280 del 347: país y número) de un tercero de otro
/// Estado miembro; sustituye al NIF del declarado.
fn operador_comunitario(nif_tercero: &str, pais: &str) -> Option<String> {
    let codigo = pais_extranjero(pais)??;
    let codigo = if codigo == "GR" { "EL".to_string() } else { codigo };
    if !PAISES_UE.contains(&codigo.as_str()) {
        return None;
    }
    let limpio: String = nif_tercero.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase();
    let numero = limpio.strip_prefix(codigo.as_str()).unwrap_or(&limpio);
    Some(format!("{codigo}{:<15}", numero.chars().take(15).collect::<String>()))
}

// ----- Modelo 347 -----

/// Fichero del modelo 347. Los declarados sin NIF español válido o sin provincia reconocible
/// se incluyen igualmente, con un aviso.
pub fn fichero_347(m: &Modelo347, empresa: &DatosEmpresa, opciones: &OpcionesPresentacion) -> FicheroAeat {
    let declarante = Declarante::de(empresa, opciones);
    let mut avisos = Vec::new();
    declarante.avisos(&mut avisos);
    let numero = numero_identificativo("347", m.ejercicio, opciones, &mut avisos);
    let total: Decimal = m.declarados.iter().map(|t| t.importe).sum();

    let mut tipo1 = registro_declarante("347", m.ejercicio, &declarante, &numero);
    tipo1
        .poner(136, &numerico(m.declarados.len() as u64, 9))
        .poner(145, &importe_con_signo(total, 16))
        .poner(161, &numerico(0, 9))
        .poner(170, &importe_con_signo(Decimal::ZERO, 16));
    let mut registros = vec![tipo1];

    for t in &m.declarados {
        let mut r = registro_declarado("347", m.ejercicio, &declarante.nif, &t.nif, &t.nombre);
        let (provincia, pais) = match pais_extranjero(&t.pais) {
            Some(codigo) => {
                if codigo.is_none() {
                    avisos.push(format!("{}: indique el país con su código de dos letras (ficha del tercero).", t.nombre));
                }
                ("99".to_string(), codigo.unwrap_or_else(|| "  ".into()))
            }
            None => {
                let provincia = provincia_de_codigo_postal(&t.codigo_postal).unwrap_or_else(|| {
                    avisos.push(format!("{}: sin código postal español válido, no se puede saber la provincia.", t.nombre));
                    "00".into()
                });
                (provincia, "  ".to_string())
            }
        };
        if pais_extranjero(&t.pais).is_none() && validacion_nif::validar(&t.nif).is_err() {
            avisos.push(format!("{}: el NIF «{}» no es un NIF español válido.", t.nombre, t.nif));
        }
        if let Some(comunitario) = operador_comunitario(&t.nif, &t.pais) {
            r.poner(18, &" ".repeat(9)).poner(264, &comunitario);
        }
        r.poner(76, "D")
            .poner(77, &provincia)
            .poner(79, &pais)
            .poner(82, &t.clave)
            .poner(83, &importe_con_signo(t.importe, 16))
            .poner(101, &importe(Decimal::ZERO, 15))
            .poner(116, &importe_con_signo(Decimal::ZERO, 16))
            .poner(132, &numerico(0, 4));
        // Trimestres (importe de las operaciones y transmisiones de inmuebles, que no hay).
        for (i, trimestre) in t.trimestres.iter().enumerate() {
            let inicio = 136 + i * 32;
            r.poner(inicio, &importe_con_signo(*trimestre, 16)).poner(inicio + 16, &importe_con_signo(Decimal::ZERO, 16));
        }
        r.poner(284, &importe_con_signo(Decimal::ZERO, 16)).poner(300, &numerico(0, 6));
        registros.push(r);
    }
    FicheroAeat::de_registros("347", m.ejercicio, &registros, avisos)
}

// ----- Modelos 180 y 190 -----

/// Fichero del 180 (arrendamientos) o del 190 (trabajo y actividades económicas), según
/// `resumen.modelo`.
pub fn fichero_retenciones(resumen: &ResumenAnualRetenciones, empresa: &DatosEmpresa, opciones: &OpcionesPresentacion) -> FicheroAeat {
    let modelo = resumen.modelo.as_str();
    let declarante = Declarante::de(empresa, opciones);
    let mut avisos = Vec::new();
    declarante.avisos(&mut avisos);
    let numero = numero_identificativo(modelo, resumen.ejercicio, opciones, &mut avisos);

    let mut tipo1 = registro_declarante(modelo, resumen.ejercicio, &declarante, &numero);
    tipo1
        .poner(136, &numerico(resumen.perceptores.len() as u64, 9))
        .poner(145, &importe_con_signo(resumen.total_base, 16))
        .poner(161, &importe(resumen.total_retenciones, 15));
    if modelo == "190" {
        // 176-225: correo electrónico de la persona de contacto (se deja tal cual, sin normalizar).
        let correo: String = declarante.email.chars().filter(char::is_ascii_graphic).take(50).collect();
        tipo1.poner(176, &format!("{correo:<50}"));
    }
    let mut registros = vec![tipo1];

    for p in &resumen.perceptores {
        if validacion_nif::validar(&p.nif).is_err() {
            avisos.push(format!("{}: el NIF «{}» no es un NIF español válido.", p.nombre, p.nif));
        }
        let provincia = provincia_de_codigo_postal(&p.codigo_postal).unwrap_or_else(|| {
            avisos.push(format!("{}: sin código postal español válido, no se puede saber la provincia.", p.nombre));
            "00".into()
        });
        let mut r = registro_declarado(modelo, resumen.ejercicio, &declarante.nif, &p.nif, &p.nombre);
        r.poner(76, &provincia);
        if modelo == "180" {
            perceptor_180(&mut r, p, &declarante, opciones);
        } else {
            perceptor_190(&mut r, p, &mut avisos);
        }
        registros.push(r);
    }
    if modelo == "180" && !resumen.perceptores.is_empty() {
        avisos.push(
            "Se declara como inmueble arrendado el domicilio de la empresa; revise la dirección y la referencia catastral.".into(),
        );
    }
    FicheroAeat::de_registros(modelo, resumen.ejercicio, &registros, avisos)
}

/// Posiciones 78-327 del registro de perceptor del 180.
fn perceptor_180(r: &mut Registro, p: &Perceptor, declarante: &Declarante, opciones: &OpcionesPresentacion) {
    let referencia = opciones.referencia_catastral.trim();
    let provincia_inmueble = provincia_de_codigo_postal(&declarante.codigo_postal);
    let situacion = match (referencia.is_empty(), provincia_inmueble.as_deref()) {
        (true, _) => "4",
        (false, Some("01" | "20" | "48")) => "2",
        (false, Some("31")) => "3",
        (false, _) => "1",
    };
    let tipo = p.tipo_retencion.abs().round_dp(2);
    r.poner(78, "1")
        .poner(79, &importe_con_signo(p.base, 14))
        .poner(93, &importe(tipo, 4))
        .poner(97, &importe(p.retenciones, 13))
        .poner(110, &numerico(0, 4))
        .poner(114, situacion)
        .poner(115, &alfanumerico(referencia, 20))
        .poner(140, &alfanumerico(&declarante.direccion, 50))
        .poner(286, &alfanumerico(&declarante.poblacion, 30))
        .poner(321, provincia_inmueble.as_deref().unwrap_or("00"))
        .poner(323, &cifras(&declarante.codigo_postal, 5));
}

/// Posiciones 78-394 del registro de perceptor del 190 (claves A y G).
fn perceptor_190(r: &mut Registro, p: &Perceptor, avisos: &mut Vec<String>) {
    // Subclave de la clave G: 03 si se aplicó el tipo reducido de inicio de actividad (7 %),
    // 01 (tipo general) en otro caso. La clave A no lleva subclave (numérico sin contenido: ceros).
    let subclave = match p.renta {
        Renta::ActividadesEconomicas if p.tipo_retencion == Decimal::from(7) => "03",
        Renta::ActividadesEconomicas => "01",
        _ => "00",
    };
    if p.renta == Renta::Trabajo {
        avisos.push(format!(
            "{}: percepciones del trabajo (clave A); complete año de nacimiento, situación familiar y contrato antes de presentar.",
            p.nombre
        ));
    }
    r.poner(78, &p.clave)
        .poner(79, subclave)
        .poner(81, &importe_con_signo(p.base, 14))
        .poner(95, &importe(p.retenciones, 13))
        // Percepciones en especie (no hay): signo en blanco y tres importes a cero.
        .poner(109, &numerico(0, 39))
        .poner(148, &numerico(0, 4)) // ejercicio de devengo
        .poner(152, "0") // Ceuta o Melilla
        .poner(153, &numerico(0, 5)) // año de nacimiento y situación familiar
        .poner(167, &numerico(0, 88)) // 167-254: datos adicionales numéricos
        .poner(256, &numerico(0, 26)) // 256-281: incapacidad laboral dineraria (sin signo)
        .poner(283, &numerico(0, 39)) // 283-321: incapacidad laboral en especie (sin signo)
        .poner(322, &numerico(0, 73)); // 322-394
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::documento::Lado;
    use crate::fiscal::terceros::OperacionesTercero;

    fn empresa() -> DatosEmpresa {
        DatosEmpresa {
            nombre: "Comercial Peña".into(),
            nombre_fiscal: "Comercial Peña, S.L.".into(),
            nif: "B12345674".into(),
            telefono: "91 555 12 34".into(),
            email: "admin@pena.es".into(),
            direccion: "Calle Mayor, 1".into(),
            poblacion: "Madrid".into(),
            codigo_postal: "28013".into(),
            ..Default::default()
        }
    }

    fn tercero(nif: &str, nombre: &str, cp: &str, lado: Lado, importe: Decimal, trimestres: [Decimal; 4]) -> OperacionesTercero {
        OperacionesTercero {
            nif: nif.into(),
            nombre: nombre.into(),
            codigo_postal: cp.into(),
            pais: String::new(),
            lado,
            clave: if lado == Lado::Compra { "A" } else { "B" }.into(),
            documentos: 1,
            importe,
            trimestres,
        }
    }

    fn lineas(f: &FicheroAeat) -> Vec<&str> {
        f.contenido.split("\r\n").filter(|l| !l.is_empty()).collect()
    }

    /// Campo de un registro por posiciones (desde 1, ambas incluidas).
    fn campo(registro: &str, desde: usize, hasta: usize) -> String {
        registro.chars().skip(desde - 1).take(hasta - desde + 1).collect()
    }

    #[test]
    fn fichero_347_con_sus_posiciones() {
        let m = Modelo347 {
            ejercicio: 2026,
            umbral: dec!(3005.06),
            declarados: vec![
                tercero("75546719E", "Peñalver Ruiz, Ángel", "07800", Lado::Venta, dec!(3025.00), [dec!(2420), dec!(0), dec!(605), dec!(0)]),
                tercero("B12345674", "Rectificada", "28001", Lado::Compra, dec!(-4000.10), [dec!(0), dec!(0), dec!(0), dec!(-4000.10)]),
            ],
            total_clientes: dec!(3025),
            total_proveedores: dec!(-4000.10),
        };
        let f = fichero_347(&m, &empresa(), &OpcionesPresentacion::default());
        assert_eq!((f.nombre.as_str(), f.registros), ("modelo-347-2026.txt", 3));
        assert!(f.contenido.ends_with("\r\n"));
        let r = lineas(&f);
        assert!(r.iter().all(|l| l.chars().count() == 500));

        let d = r[0];
        assert_eq!(campo(d, 1, 17), "13472026B12345674");
        assert_eq!(campo(d, 18, 57), format!("{:<40}", "COMERCIAL PEÑA SL"));
        assert_eq!(campo(d, 58, 67), "T915551234");
        assert_eq!(campo(d, 108, 120), "3472026000001");
        assert_eq!(campo(d, 121, 135), "  0000000000000");
        assert_eq!(campo(d, 136, 144), "000000002");
        // 3025,00 − 4000,10 = −975,10.
        assert_eq!(campo(d, 145, 160), "N000000000097510");
        assert_eq!(campo(d, 161, 185), "000000000 000000000000000");
        assert_eq!(campo(d, 186, 500).trim(), "");

        let c = r[1];
        assert_eq!(campo(c, 1, 26), "23472026B1234567475546719E");
        assert_eq!(campo(c, 27, 35), "         ");
        assert_eq!(campo(c, 36, 75), format!("{:<40}", "PEÑALVER RUIZ ANGEL"));
        assert_eq!(campo(c, 76, 82), "D07   B");
        assert_eq!(campo(c, 83, 98), " 000000000302500");
        assert_eq!(campo(c, 99, 135), format!("  {} {}0000", "0".repeat(15), "0".repeat(15)));
        assert_eq!(campo(c, 136, 151), " 000000000242000");
        assert_eq!(campo(c, 152, 167), " 000000000000000");
        assert_eq!(campo(c, 200, 215), " 000000000060500");
        assert_eq!(campo(c, 264, 283), " ".repeat(20));
        assert_eq!(campo(c, 300, 305), "000000");
        assert_eq!(campo(c, 306, 500).trim(), "");

        let p = r[2];
        assert_eq!(campo(p, 82, 98), "AN000000000400010");
        assert_eq!(campo(p, 232, 247), "N000000000400010");
        assert!(f.avisos.is_empty(), "{:?}", f.avisos);
        // ISO-8859-1: la Ñ ocupa un byte.
        assert_eq!(f.bytes().len(), 3 * 502);
        assert!(f.bytes().contains(&0xD1));
    }

    #[test]
    fn avisos_del_347() {
        let mut extranjero = tercero("FR12345678901", "Client SARL", "", Lado::Venta, dec!(5000), [dec!(5000), dec!(0), dec!(0), dec!(0)]);
        extranjero.pais = "FR".into();
        let m = Modelo347 {
            ejercicio: 2026,
            umbral: dec!(3005.06),
            declarados: vec![extranjero, tercero("123", "Sin datos", "", Lado::Venta, dec!(4000), [dec!(0); 4])],
            total_clientes: dec!(9000),
            total_proveedores: dec!(0),
        };
        let sin_telefono = DatosEmpresa { telefono: String::new(), ..empresa() };
        let opciones = OpcionesPresentacion { numero_justificante: "123".into(), ..Default::default() };
        let f = fichero_347(&m, &sin_telefono, &opciones);
        let r = lineas(&f);
        assert_eq!(campo(r[1], 76, 80), "D99FR");
        assert_eq!(campo(r[1], 18, 26), " ".repeat(9));
        assert_eq!(campo(r[1], 264, 280), format!("FR{:<15}", "12345678901"));
        assert_eq!(campo(r[2], 77, 78), "00");
        assert_eq!(f.avisos.len(), 4, "{:?}", f.avisos); // teléfono, justificante, NIF y provincia del segundo
        let propio = OpcionesPresentacion { numero_justificante: "3470000012345".into(), contacto: "Gómez Ana".into(), ..Default::default() };
        let f = fichero_347(&m, &empresa(), &propio);
        assert_eq!(campo(lineas(&f)[0], 68, 120), format!("{:<40}3470000012345", "GOMEZ ANA"));
    }

    fn perceptor(nif: &str, renta: Renta, tipo: Decimal, base: Decimal, retenciones: Decimal) -> Perceptor {
        Perceptor {
            nif: nif.into(),
            nombre: format!("Perceptor {nif}"),
            codigo_postal: "46001".into(),
            renta,
            tipo_retencion: tipo,
            clave: renta.clave().into(),
            documentos: 1,
            base,
            retenciones,
        }
    }

    fn resumen(modelo: &str, perceptores: Vec<Perceptor>) -> ResumenAnualRetenciones {
        ResumenAnualRetenciones {
            ejercicio: 2026,
            modelo: modelo.into(),
            total_perceptores: perceptores.len(),
            total_base: perceptores.iter().map(|p| p.base).sum(),
            total_retenciones: perceptores.iter().map(|p| p.retenciones).sum(),
            perceptores,
            trimestres: vec![],
        }
    }

    #[test]
    fn fichero_190_claves_y_subclaves() {
        let r = resumen(
            "190",
            vec![
                perceptor("44444444A", Renta::Trabajo, dec!(10), dec!(2000), dec!(200)),
                perceptor("22222222J", Renta::ActividadesEconomicas, dec!(15), dec!(900.50), dec!(135.08)),
                perceptor("33333333P", Renta::ActividadesEconomicas, dec!(7), dec!(300), dec!(21)),
            ],
        );
        let f = fichero_retenciones(&r, &empresa(), &OpcionesPresentacion::default());
        let l = lineas(&f);
        assert_eq!(l.len(), 4);
        assert!(l.iter().all(|x| x.chars().count() == 500));
        assert_eq!(campo(l[0], 1, 8), "11902026");
        assert_eq!(campo(l[0], 136, 175), "000000003 000000000320050000000000035608");
        assert_eq!(campo(l[0], 176, 225), format!("{:<50}", "admin@pena.es"));
        assert_eq!(campo(l[1], 76, 80), "46A00");
        assert_eq!(campo(l[2], 76, 107), "46G01 00000000900500000000013508");
        assert_eq!(campo(l[3], 78, 80), "G03");
        // Resto de campos numéricos a cero y sin contenido después de la 394.
        assert_eq!(campo(l[2], 108, 108), " ");
        // 109-157 a cero, 158-166 (NIF del cónyuge) en blanco y 167-254 a cero.
        assert_eq!(campo(l[2], 109, 254), format!("{}{}{}", "0".repeat(49), " ".repeat(9), "0".repeat(88)));
        assert_eq!(campo(l[2], 255, 255), " ");
        assert_eq!(campo(l[2], 282, 282), " ");
        assert_eq!(campo(l[2], 322, 394), "0".repeat(73));
        assert_eq!(campo(l[2], 395, 500).trim(), "");
        assert_eq!(f.avisos.len(), 1, "solo el aviso de la nómina: {:?}", f.avisos);
    }

    #[test]
    fn fichero_180_con_el_inmueble_de_la_empresa() {
        let r = resumen("180", vec![perceptor("11111111H", Renta::Arrendamiento, dec!(19), dec!(2000), dec!(380))]);
        let f = fichero_retenciones(&r, &empresa(), &OpcionesPresentacion::default());
        let l = lineas(&f);
        assert_eq!(campo(l[0], 1, 4), "1180");
        assert_eq!(campo(l[0], 136, 175), "000000001 000000000200000000000000038000");
        assert_eq!(campo(l[0], 176, 500).trim(), "");
        let p = l[1];
        assert_eq!(campo(p, 76, 114), format!("461 {}1900{}00004", "0000000200000", "0000000038000"));
        assert_eq!(campo(p, 115, 139).trim(), "");
        assert_eq!(campo(p, 140, 189), format!("{:<50}", "CALLE MAYOR 1"));
        assert_eq!(campo(p, 286, 327), format!("{:<30}     2828013", "MADRID"));
        assert_eq!(campo(p, 328, 500).trim(), "");
        assert_eq!(f.avisos.len(), 1);
        // Con referencia catastral la situación pasa a 1 (territorio común).
        let opciones = OpcionesPresentacion { referencia_catastral: "9872023VH5797S0001WX".into(), ..Default::default() };
        let f = fichero_retenciones(&r, &empresa(), &opciones);
        assert_eq!(campo(lineas(&f)[1], 114, 134), "19872023VH5797S0001WX");
    }
}
