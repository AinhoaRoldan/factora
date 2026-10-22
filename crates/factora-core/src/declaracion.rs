//! Declaración responsable del sistema informático de facturación (art. 13 del Real Decreto
//! 1007/2023 y art. 15 de la Orden HAC/1177/2024).
//!
//! La declaración la firma quien produce el programa. Factora la lleva dentro (la norma exige que
//! conste «de modo visible en el propio sistema informático, en cada una de sus versiones») y la
//! rellena con los datos de esta versión; lo que solo sabe el productor (dirección, lugar y fecha
//! de la firma…) queda marcado como pendiente hasta que lo complete.
//!
//! **Qué se afirma aquí tiene que ser verdad.** El apartado 1.k) afirma el cumplimiento de la
//! normativa, así que [`REQUISITOS_PENDIENTES`] enumera lo que todavía no se cumple y mientras no
//! esté vacía la declaración es un borrador que no debe firmarse ni publicarse.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Requisitos aplicables a un sistema «solo VERI*FACTU» que Factora todavía no cumple. Se quitan de
/// aquí cuando se implementan (con su prueba); `docs/veri-factu-cumplimiento.md` explica cada uno.
pub const REQUISITOS_PENDIENTES: &[&str] = &[
    "Remisión automática obligatoria y a producción (art. 16 del Reglamento y art. 16 de la Orden): hoy el envío automático es opcional, solo va al entorno de pruebas de la AEAT y solo funciona con el programa abierto (aunque ya recorre todas las empresas, no solo la abierta).",
];

/// Quién produce el programa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Productor {
    /// Persona física (si no, entidad): cambia la redacción de los apartados 1.h) a 1.l).
    pub es_persona: bool,
    pub nombre: String,
    pub nif: String,
    pub direccion: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub web: Option<String>,
    /// Localidad y país de la firma, p. ej. «Cartagena (Murcia) – España».
    pub lugar_firma: Option<String>,
    pub fecha_firma: Option<NaiveDate>,
}

/// Datos de esta versión del programa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Sistema {
    pub nombre: String,
    pub codigo: String,
    pub version: String,
}

/// Un dato de la declaración, precedido del texto que lo describe, como exige la Orden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Apartado {
    /// «1.a»…
    pub clave: String,
    pub rotulo: String,
    pub valor: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Declaracion {
    pub titulo: String,
    pub apartados: Vec<Apartado>,
    pub anexo: Vec<Apartado>,
    /// Datos que el productor debe completar (claves de apartado y qué falta).
    pub datos_pendientes: Vec<String>,
    /// Requisitos que el programa aún no cumple: mientras haya alguno, no se debe firmar.
    pub requisitos_pendientes: Vec<String>,
}

impl Declaracion {
    /// Se puede firmar y publicar: completa y sin requisitos pendientes.
    pub fn lista_para_firmar(&self) -> bool {
        self.datos_pendientes.is_empty() && self.requisitos_pendientes.is_empty()
    }

    /// Texto plano de la declaración (en el orden y con los rótulos de la norma).
    pub fn a_texto(&self) -> String {
        let mut t = String::new();
        if !self.lista_para_firmar() {
            t.push_str("*** BORRADOR: NO FIRMAR NI PUBLICAR HASTA QUE ESTÉ COMPLETA Y SIN REQUISITOS PENDIENTES ***\n\n");
        }
        t.push_str(&self.titulo);
        t.push_str("\n\n");
        for a in &self.apartados {
            t.push_str(&format!("{}) {}\n{}\n\n", a.clave, a.rotulo, a.valor));
        }
        t.push_str("ANEXO\n\n");
        for a in &self.anexo {
            t.push_str(&format!("{}) {}\n{}\n\n", a.clave, a.rotulo, a.valor));
        }
        t.trim_end().to_string() + "\n"
    }
}

const PENDIENTE: &str = "[PENDIENTE DE COMPLETAR]";

fn fecha_larga(f: NaiveDate) -> String {
    const MESES: [&str; 12] =
        ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
    format!("{} de {} de {}", f.format("%-d"), MESES[f.format("%m").to_string().parse::<usize>().unwrap_or(1) - 1], f.format("%Y"))
}

/// Genera la declaración de esta versión.
pub fn generar(productor: &Productor, sistema: &Sistema) -> Declaracion {
    let el = if productor.es_persona { "la persona productora" } else { "la entidad productora" };
    let mut pendientes = Vec::new();
    let mut o = |clave: &str, falta: &str, v: &Option<String>| -> String {
        match v.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
            Some(v) => v.to_string(),
            None => {
                pendientes.push(format!("{clave}) {falta}"));
                PENDIENTE.to_string()
            }
        }
    };
    let direccion = o("1.j", "dirección postal completa de contacto", &productor.direccion);
    let lugar = o("1.l", "lugar de la firma (localidad y país)", &productor.lugar_firma);
    let fecha = match productor.fecha_firma {
        Some(f) => fecha_larga(f),
        None => {
            pendientes.push("1.l) fecha de la firma".into());
            PENDIENTE.into()
        }
    };
    let telefono = productor.telefono.clone().unwrap_or_else(|| "(no se indica)".into());
    let correo = productor.email.clone().unwrap_or_else(|| "(no se indica)".into());
    let web = productor.web.clone().unwrap_or_else(|| "(no se indica)".into());
    let ap = |clave: &str, rotulo: &str, valor: String| Apartado { clave: clave.into(), rotulo: rotulo.into(), valor };
    let apartados = vec![
        ap("1.a", "Nombre del sistema informático a que se refiere esta declaración responsable:", sistema.nombre.clone()),
        ap(
            "1.b",
            "Código identificador del sistema informático a que se refiere el apartado a) de esta declaración responsable:",
            sistema.codigo.clone(),
        ),
        ap(
            "1.c",
            "Identificador completo de la versión concreta del sistema informático a que se refiere esta declaración responsable:",
            sistema.version.clone(),
        ),
        ap(
            "1.d",
            "Componentes, hardware y software, de que consta el sistema informático a que se refiere esta declaración responsable, junto con una breve descripción de lo que hace dicho sistema informático y de sus principales funcionalidades:",
            format!(
                "{} es únicamente un software de facturación y gestión para empresarios y profesionales (clientes, proveedores, artículos, presupuestos, albaranes, facturas, tiques, gastos, recibos, bancos, informes y modelos fiscales). Es una aplicación de escritorio que se instala en el equipo del usuario (Windows o Linux) y no requiere hardware específico: los datos de cada empresa se guardan en un fichero de base de datos SQLite en ese equipo. Incluye un servidor MCP local opcional para automatizar el programa. Para generar los PDF usa el motor de composición Typst y, para remitir los registros de facturación, se conecta con los servicios web de la Agencia Tributaria mediante un certificado electrónico cualificado del obligado tributario.\n\nPermite llevar la facturación de varias empresas, cada una en su propio fichero y con su propia cadena de registros de facturación, cumpliendo por separado con la normativa mencionada en el apartado 1.k) para cada una de ellas.",
                sistema.nombre
            ),
        ),
        ap(
            "1.e",
            "Indicación de si el sistema informático a que se refiere esta declaración responsable se ha producido de tal manera que, a los efectos de cumplir con el Reglamento, solo pueda funcionar exclusivamente como «VERI*FACTU»:",
            "S - Sí".into(),
        ),
        ap(
            "1.f",
            "Indicación de si el sistema informático a que se refiere la declaración responsable permite ser usado por varios obligados tributarios o por un mismo usuario para dar soporte a la facturación de varios obligados tributarios:",
            "S - Sí".into(),
        ),
        ap(
            "1.g",
            "Tipos de firma utilizados para firmar los registros de facturación y de evento en el caso de que el sistema informático a que se refiere esta declaración responsable no sea utilizado como «VERI*FACTU»:",
            "Dado que el sistema informático solo puede utilizarse exclusivamente en la modalidad «VERI*FACTU», no realiza una firma electrónica expresa de los registros de facturación generados: la normativa los considera firmados al ser remitidos correctamente a los servicios electrónicos de la Agencia Tributaria con la debida autenticación mediante un certificado electrónico cualificado.".into(),
        ),
        ap(
            "1.h",
            if productor.es_persona {
                "Nombre y apellidos de la persona productora del sistema informático a que se refiere esta declaración responsable:"
            } else {
                "Razón social de la entidad productora del sistema informático a que se refiere esta declaración responsable:"
            },
            productor.nombre.clone(),
        ),
        ap(
            "1.i",
            &format!("Número de identificación fiscal (NIF) español de {el} del sistema informático a que se refiere esta declaración responsable:"),
            productor.nif.clone(),
        ),
        ap(
            "1.j",
            &format!("Dirección postal completa de contacto de {el} del sistema informático a que se refiere esta declaración responsable:"),
            direccion,
        ),
        ap(
            "1.k",
            &format!("{} hace constar que dicho sistema informático, en la versión indicada en ella, cumple con lo dispuesto en el artículo 29.2.j) de la Ley 58/2003, de 17 de diciembre, General Tributaria, en el Reglamento que establece los requisitos que deben adoptar los sistemas y programas informáticos o electrónicos que soporten los procesos de facturación de empresarios y profesionales, y la estandarización de formatos de los registros de facturación, aprobado por el Real Decreto 1007/2023, de 5 de diciembre, en la Orden HAC/1177/2024, de 17 de octubre, y en la sede electrónica de la Agencia Estatal de Administración Tributaria para todo aquello que complete las especificaciones de dicha orden.",
                mayuscula(el)),
            "Así se hace constar.".into(),
        ),
        ap(
            "1.l",
            &format!("Fecha y lugar en que {el} de este sistema informático suscribe esta declaración responsable del mismo:"),
            format!("{fecha}\n{lugar}"),
        ),
    ];
    let anexo = vec![
        ap(
            "2.a",
            &format!("Otras formas de contacto con {el} del sistema informático a que se refiere esta declaración responsable:"),
            format!("Teléfono: {telefono}\nCorreo electrónico: {correo}"),
        ),
        ap(
            "2.b",
            &format!("Direcciones de internet de {el} del sistema informático a que se refiere esta declaración responsable:"),
            format!("Sitio web: {web}"),
        ),
        ap(
            "2.c",
            "El sistema informático a que se refiere esta declaración responsable cumple las diferentes especificaciones técnicas y funcionales contenidas en la Orden HAC/1177/2024, de 17 de octubre, y en la sede electrónica de la Agencia Estatal de Administración Tributaria para todo aquello que complete las especificaciones de dicha orden, de la siguiente manera:",
            EXPLICACION_CUMPLIMIENTO.into(),
        ),
    ];
    Declaracion {
        titulo: "DECLARACIÓN RESPONSABLE DEL SISTEMA INFORMÁTICO DE FACTURACIÓN".into(),
        apartados,
        anexo,
        datos_pendientes: pendientes,
        requisitos_pendientes: REQUISITOS_PENDIENTES.iter().map(|s| s.to_string()).collect(),
    }
}

fn mayuscula(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|p| p.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Cómo cumple Factora las especificaciones (apartado 2.c). Solo lo que está implementado y probado.
const EXPLICACION_CUMPLIMIENTO: &str = "\
- Cada factura o tique emitido genera un registro de facturación de alta, y cada anulación uno de anulación, en el momento de la emisión y con la fecha, hora y huso horario de generación. La factura y su registro se guardan en una única transacción de la base de datos: o se guardan los dos o ninguno.\n\
- Los registros forman una única cadena por obligado tributario: cada uno contiene los datos del registro anterior (NIF del emisor, número de serie y de factura, fecha de expedición y huella) y el primero se identifica como tal.\n\
- La huella se calcula con el algoritmo SHA-256 sobre los campos que indica el artículo 13 de la Orden.\n\
- Los registros se guardan en la base de datos de la empresa en una tabla de solo adición: la propia base de datos impide modificarlos y borrarlos. Una factura emitida no se puede modificar ni borrar: se corrige con una factura rectificativa o se anula, y eso queda en un registro adicional.\n\
- El programa puede comprobar en cualquier momento que la cadena de huellas está íntegra.\n\
- Si la AEAT rechaza un registro o lo acepta con errores, el programa lo avisa de forma permanente y permite subsanarlo con un registro nuevo (alta de subsanación, alta por rechazo, anulación por rechazo o anulación sin registro previo, según el caso), encadenado al último y con la misma clave de factura, sin modificar el original.\n\
- Los mensajes de remisión son XML en UTF-8 con la estructura de los esquemas publicados por la Agencia Tributaria, contra los que se validan en las pruebas del programa.\n\
- La remisión se hace con TLS mutuo usando el certificado electrónico del obligado tributario o, si la empresa tiene un representante (gestoría o asesor con apoderamiento), el del representante, que se declara en la cabecera del mensaje; respetando el tiempo de espera entre envíos que indica la Agencia Tributaria y el máximo de 1.000 registros por envío.\n\
- Las facturas llevan un código QR (ISO/IEC 18004, corrección de errores nivel M, 30 x 30 mm) con la URL de cotejo de la Agencia Tributaria y la frase «Factura verificable en la sede electrónica de la AEAT».";

#[cfg(test)]
mod tests {
    use super::*;

    fn productor() -> Productor {
        Productor {
            es_persona: true,
            nombre: "JUANA EJÉMPLEZ LÓPEZ".into(),
            nif: "12345671F".into(),
            direccion: Some("Calle Mayor 1, 30201 Cartagena (Murcia), España".into()),
            telefono: None,
            email: Some("contacto@ejemplo.es".into()),
            web: None,
            lugar_firma: Some("Cartagena (Murcia) – España".into()),
            fecha_firma: NaiveDate::from_ymd_opt(2026, 10, 22),
        }
    }

    fn sistema() -> Sistema {
        Sistema { nombre: "Factora".into(), codigo: "FA".into(), version: "0.1.0".into() }
    }

    #[test]
    fn sigue_el_orden_y_los_rotulos_de_la_orden() {
        let d = generar(&productor(), &sistema());
        assert_eq!(d.titulo, "DECLARACIÓN RESPONSABLE DEL SISTEMA INFORMÁTICO DE FACTURACIÓN");
        let claves: Vec<_> = d.apartados.iter().map(|a| a.clave.as_str()).collect();
        assert_eq!(claves, ["1.a", "1.b", "1.c", "1.d", "1.e", "1.f", "1.g", "1.h", "1.i", "1.j", "1.k", "1.l"]);
        assert_eq!(d.anexo.iter().map(|a| a.clave.as_str()).collect::<Vec<_>>(), ["2.a", "2.b", "2.c"]);
        let h = &d.apartados[7];
        assert!(h.rotulo.starts_with("Nombre y apellidos de la persona productora"), "{}", h.rotulo);
        assert_eq!(d.apartados[1].valor, "FA");
        assert_eq!(d.apartados[2].valor, "0.1.0");
        assert_eq!(d.apartados[4].valor, "S - Sí");
        assert!(d.apartados[10].rotulo.contains("Real Decreto 1007/2023") && d.apartados[10].rotulo.contains("Orden HAC/1177/2024"));
        assert_eq!(d.apartados[11].valor, "22 de octubre de 2026\nCartagena (Murcia) – España");
        assert!(d.datos_pendientes.is_empty());
    }

    #[test]
    fn una_entidad_cambia_la_redaccion_y_los_datos_que_faltan_quedan_pendientes() {
        let mut p = productor();
        p.es_persona = false;
        p.direccion = None;
        p.lugar_firma = Some("  ".into());
        p.fecha_firma = None;
        let d = generar(&p, &sistema());
        assert!(d.apartados[7].rotulo.starts_with("Razón social de la entidad productora"));
        assert!(d.apartados[10].rotulo.starts_with("La entidad productora hace constar"));
        assert_eq!(d.datos_pendientes, ["1.j) dirección postal completa de contacto", "1.l) lugar de la firma (localidad y país)", "1.l) fecha de la firma"]);
        assert!(d.a_texto().contains("[PENDIENTE DE COMPLETAR]"));
    }

    #[test]
    fn mientras_falte_algo_es_un_borrador() {
        let d = generar(&productor(), &sistema());
        assert!(!d.lista_para_firmar(), "hay requisitos pendientes");
        assert_eq!(d.requisitos_pendientes.len(), REQUISITOS_PENDIENTES.len());
        let texto = d.a_texto();
        assert!(texto.starts_with("*** BORRADOR"));
        assert!(texto.contains("1.a) Nombre del sistema informático a que se refiere esta declaración responsable:\nFactora\n"));
        // Sin nada pendiente (lo que ocurrirá cuando se cumplan los requisitos) sale limpia.
        let limpia = Declaracion { requisitos_pendientes: vec![], ..d };
        assert!(limpia.lista_para_firmar() && limpia.a_texto().starts_with("DECLARACIÓN RESPONSABLE"));
    }

    #[test]
    fn fechas_largas() {
        assert_eq!(fecha_larga(NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()), "5 de enero de 2027");
        assert_eq!(fecha_larga(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()), "31 de diciembre de 2026");
    }
}
