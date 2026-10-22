//! Ficheros de los modelos trimestrales 303, 130, 111 y 115 para importar en sus formularios de
//! la Sede de la AEAT («Presentación mediante fichero» del formulario web).
//!
//! Diseños de registro oficiales (Sede, «Diseños de registro», modelos 100-199 y 300-399):
//! - 303: `static_files/Sede/Disenyo_registro/DR_300_399/archivos_26/DR303e26v101.xlsx`
//!   (versión 1.01, «para las presentaciones a partir del ejercicio 2026»).
//! - 130: `static_files/Sede/Disenyo_registro/DR_100_199/archivos/DR130e15v12.xls` (versión 1.2).
//! - 111: `static_files/Sede/Disenyo_registro/DR_100_199/archivos/dr111e16v18.xls`.
//! - 115: `static_files/Sede/Disenyo_registro/DR_100_199/archivos/DR115e15v13.xls`.
//!
//! Todos comparten la envoltura `<T{modelo}0{ejercicio}{periodo}0000><AUX>…</AUX>` + páginas.
//! Lo que Factora no sabe se deja como dice el diseño para «sin contenido» y se avisa:
//! - 303: las preguntas de la cabecera (registro de devolución mensual, criterio de caja, SII,
//!   concurso…) se contestan «no» y la tributación, «solo régimen general»; las bases exentas o
//!   al 0 % no se reparten entre [59], [60] y [120]; la forma de pago la elige quien presenta
//!   (se pone ingreso, compensación, devolución o «sin actividad» según el resultado). La página
//!   «DID» (cuenta para la devolución) solo va si se pide la devolución.
//! - 130: Factora solo lleva estimación directa (sección I); las deducciones de las casillas
//!   [13], [15] y [16] y los resultados de declaraciones anteriores [18] van a cero. La casilla
//!   [12] no admite negativos en el diseño: si [07] sale negativa, [12] y siguientes van a cero.
//! - 111 y 115: solo rendimientos dinerarios (sin especie, premios ni otros conceptos).
//! - Personas físicas: el nombre completo va en el campo de apellidos (Factora no los separa).

use std::collections::HashMap;

use rust_decimal::Decimal;

use super::aeat::{CampoNumerico, PaginaFormulario, Registro, alfanumerico, c, fichero_formulario, nif, numerico};
use super::irpf::Modelo130;
use super::iva::Modelo303;
use super::periodo::PeriodoFiscal;
use super::presentacion::FicheroAeat;
use super::registro::BaseCuota;
use super::retenciones::{Modelo111, Modelo115};
use crate::empresa::DatosEmpresa;
use crate::nif::{self as validacion_nif, TipoNif};

/// Página 1 del 303 (identificación y liquidación del régimen general).
const P303_1: PaginaFormulario = PaginaFormulario {
    codigo: "01000",
    longitud: 1581,
    campos: &[
        c(103, 4, false, 0), c(109, 1, false, 0), c(110, 1, false, 0), c(111, 1, false, 0), c(112, 1, false, 0), c(113, 1, false, 0),
        c(114, 1, false, 0), c(115, 1, false, 0), c(116, 1, false, 0), c(117, 1, false, 0), c(127, 1, false, 0), c(128, 1, false, 0),
        c(129, 1, false, 0), c(130, 1, false, 0), c(131, 17, false, 150), c(148, 5, false, 151), c(153, 17, false, 152), c(170, 17, false, 165),
        c(187, 5, false, 166), c(192, 17, false, 167), c(209, 17, false, 1), c(226, 5, false, 2), c(231, 17, false, 3), c(248, 17, false, 153),
        c(265, 5, false, 154), c(270, 17, false, 155), c(287, 17, false, 4), c(304, 5, false, 5), c(309, 17, false, 6), c(326, 17, false, 7),
        c(343, 5, false, 8), c(348, 17, false, 9), c(365, 17, false, 10), c(382, 17, false, 11), c(399, 17, false, 12), c(416, 17, false, 13),
        c(433, 17, true, 14), c(450, 17, true, 15), c(467, 17, false, 156), c(484, 5, false, 157), c(489, 17, false, 158), c(506, 17, false, 168),
        c(523, 5, false, 169), c(528, 17, false, 170), c(545, 17, false, 16), c(562, 5, false, 17), c(567, 17, false, 18), c(584, 17, false, 19),
        c(601, 5, false, 20), c(606, 17, false, 21), c(623, 17, false, 22), c(640, 5, false, 23), c(645, 17, false, 24), c(662, 17, true, 25),
        c(679, 17, true, 26), c(696, 17, true, 27), c(713, 17, false, 28), c(730, 17, false, 29), c(747, 17, false, 30), c(764, 17, false, 31),
        c(781, 17, false, 32), c(798, 17, false, 33), c(815, 17, false, 34), c(832, 17, false, 35), c(849, 17, false, 36), c(866, 17, false, 37),
        c(883, 17, false, 38), c(900, 17, false, 39), c(917, 17, true, 40), c(934, 17, true, 41), c(951, 17, true, 42), c(968, 17, true, 43),
        c(985, 17, true, 44), c(1002, 17, true, 45), c(1019, 17, true, 46),
    ],
};

/// Página 3 del 303 (información adicional y resultado).
const P303_3: PaginaFormulario = PaginaFormulario {
    codigo: "03000",
    longitud: 1017,
    campos: &[
        c(12, 17, true, 59), c(29, 17, true, 60), c(46, 17, true, 120), c(63, 17, true, 122), c(80, 17, true, 123), c(97, 17, true, 124),
        c(114, 17, true, 62), c(131, 17, true, 63), c(148, 17, true, 74), c(165, 17, true, 75), c(182, 17, true, 76), c(199, 17, true, 64),
        c(216, 5, false, 65), c(221, 17, true, 66), c(238, 17, false, 77), c(255, 17, false, 110), c(272, 17, false, 78), c(289, 17, false, 87),
        c(306, 17, true, 68), c(323, 17, true, 108), c(340, 17, true, 69), c(357, 17, false, 70), c(374, 17, false, 109), c(391, 17, false, 112),
        c(408, 17, true, 71), c(441, 17, false, 111),
    ],
};

/// Página «DID» del 303 (cuenta para domiciliar o devolver).
const P303_DID: PaginaFormulario = PaginaFormulario { codigo: "DID00", longitud: 823, campos: &[c(194, 1, false, 0)] };

/// Página 1 del 130 (las casillas se identifican por posición).
const P130: PaginaFormulario = PaginaFormulario {
    codigo: "01000",
    longitud: 600,
    campos: &[
        c(103, 4, false, 0), c(109, 17, false, 0), c(126, 17, false, 0), c(143, 17, true, 0), c(160, 17, false, 0), c(177, 17, false, 0),
        c(194, 17, false, 0), c(211, 17, true, 0), c(228, 17, false, 0), c(245, 17, false, 0), c(262, 17, false, 0), c(279, 17, true, 0),
        c(296, 17, false, 0), c(313, 17, false, 0), c(330, 17, true, 0), c(347, 17, false, 0), c(364, 17, false, 0), c(381, 17, true, 0),
        c(398, 17, false, 0), c(415, 17, true, 0),
    ],
};

/// Página 1 del 111 (por posición).
const P111: PaginaFormulario = PaginaFormulario {
    codigo: "01000",
    longitud: 1000,
    campos: &[
        c(103, 4, false, 0), c(109, 8, false, 0), c(117, 17, false, 0), c(134, 17, false, 0), c(151, 8, false, 0), c(159, 17, false, 0),
        c(176, 17, false, 0), c(193, 8, false, 0), c(201, 17, false, 0), c(218, 17, false, 0), c(235, 8, false, 0), c(243, 17, false, 0),
        c(260, 17, false, 0), c(277, 8, false, 0), c(285, 17, false, 0), c(302, 17, false, 0), c(319, 8, false, 0), c(327, 17, false, 0),
        c(344, 17, false, 0), c(361, 8, false, 0), c(369, 17, false, 0), c(386, 17, false, 0), c(403, 8, false, 0), c(411, 17, false, 0),
        c(428, 17, false, 0), c(445, 8, false, 0), c(453, 17, false, 0), c(470, 17, false, 0), c(487, 17, false, 0), c(504, 17, true, 0),
        c(521, 17, false, 0),
    ],
};

/// Página 1 del 115 (por posición).
const P115: PaginaFormulario = PaginaFormulario {
    codigo: "01000",
    longitud: 500,
    campos: &[c(103, 4, false, 0), c(109, 15, false, 0), c(124, 17, false, 0), c(141, 17, false, 0), c(158, 17, false, 0), c(175, 17, false, 0)],
};

/// Casillas del IVA devengado del 303 por tipo: (tipo, base, cuota).
const DEVENGADO_303: [(Decimal, u16, u16); 3] = [
    (Decimal::from_parts(4, 0, 0, false, 0), 1, 3),
    (Decimal::from_parts(10, 0, 0, false, 0), 4, 6),
    (Decimal::from_parts(21, 0, 0, false, 0), 7, 9),
];

/// Casillas del recargo de equivalencia del 303 por tipo.
const RECARGO_303: [(Decimal, u16, u16); 4] = [
    (Decimal::from_parts(175, 0, 0, false, 2), 156, 158),
    (Decimal::from_parts(5, 0, 0, false, 1), 168, 170),
    (Decimal::from_parts(14, 0, 0, false, 1), 19, 21),
    (Decimal::from_parts(52, 0, 0, false, 1), 22, 24),
];

/// Casillas de «Tipo %» del 303 con el contenido constante que fija el diseño para 2026.
const TIPOS_303: [(u16, &str); 11] = [
    (151, "00000"), (166, "00000"), (2, "00400"), (154, "00000"), (5, "01000"), (8, "02100"),
    (157, "00175"), (169, "00050"), (17, "00000"), (20, "00140"), (23, "00520"),
];

fn posicion_de(p: &PaginaFormulario, casilla: u16) -> usize {
    let campo = p.campos.iter().find(|c| c.casilla == casilla).unwrap_or_else(|| panic!("la página {} no tiene la casilla {casilla}", p.codigo));
    usize::from(campo.posicion)
}

/// Valor por posición (diseños sin números de casilla).
fn por_posicion(valores: &HashMap<u16, Decimal>) -> impl Fn(&CampoNumerico) -> Option<Decimal> + '_ {
    |campo| valores.get(&campo.posicion).copied()
}

/// Cabecera común de la página 1: tipo de declaración, NIF, nombre, ejercicio y periodo.
/// `nombre_largo`: el 303 tiene un único campo de 80 para apellidos y nombre o razón social; los
/// demás, apellidos o razón social (60) y nombre (20).
fn identificacion(r: &mut Registro, tipo: &str, empresa: &DatosEmpresa, periodo: PeriodoFiscal, nombre_largo: bool) {
    r.poner(13, tipo)
        .poner(14, &nif(&empresa.nif))
        .poner(23, &alfanumerico(empresa.nombre_facturacion(), if nombre_largo { 80 } else { 60 }))
        .poner(103, &numerico(u64::try_from(periodo.ejercicio).unwrap_or(0), 4))
        .poner(107, periodo.periodo.codigo());
}

fn avisos_identificacion(empresa: &DatosEmpresa, separa_nombre: bool, avisos: &mut Vec<String>) {
    match validacion_nif::validar(&empresa.nif) {
        Err(_) => avisos.push(format!("El NIF de la empresa («{}») no es válido.", empresa.nif)),
        Ok((_, TipoNif::PersonaFisica | TipoNif::Extranjero)) if separa_nombre => avisos.push(
            "Persona física: el fichero lleva el nombre completo en «Apellidos»; sepárelo en apellidos y nombre en el formulario.".into(),
        ),
        Ok(_) => {}
    }
}

fn fichero(modelo: &str, periodo: PeriodoFiscal, paginas: &[Registro], avisos: Vec<String>) -> FicheroAeat {
    FicheroAeat {
        modelo: modelo.into(),
        nombre: format!("modelo-{modelo}-{}-{}.txt", periodo.ejercicio, periodo.periodo.codigo()),
        registros: paginas.len(),
        contenido: fichero_formulario(modelo, periodo.ejercicio, periodo.periodo.codigo(), paginas),
        avisos,
    }
}

/// Tipo de declaración de los modelos de retenciones y del 130: ingreso o negativa.
fn ingreso_o_negativa(resultado: Decimal) -> &'static str {
    if resultado > Decimal::ZERO { "I" } else { "N" }
}

// ----- 303 -----

fn por_tipo(lineas: &[BaseCuota], tabla: &[(Decimal, u16, u16)], que: &str, v: &mut HashMap<u16, Decimal>, avisos: &mut Vec<String>) {
    for l in lineas {
        match tabla.iter().find(|(tipo, _, _)| *tipo == l.tipo) {
            Some((_, base, cuota)) => {
                *v.entry(*base).or_default() += l.base;
                *v.entry(*cuota).or_default() += l.cuota;
            }
            None => avisos.push(format!("{que} al {} %: el 303 de 2026 no tiene casilla para ese tipo.", l.tipo.normalize())),
        }
    }
}

/// Fichero del 303 de un trimestre.
pub fn fichero_303(m: &Modelo303, empresa: &DatosEmpresa) -> FicheroAeat {
    let mut avisos = Vec::new();
    let mut v: HashMap<u16, Decimal> = HashMap::new();
    por_tipo(&m.devengado, &DEVENGADO_303, "IVA devengado", &mut v, &mut avisos);
    por_tipo(&m.recargo_equivalencia, &RECARGO_303, "Recargo de equivalencia", &mut v, &mut avisos);
    v.insert(27, m.total_devengado);
    v.insert(28, m.deducible_corrientes.base);
    v.insert(29, m.deducible_corrientes.cuota);
    v.insert(30, m.deducible_bienes_inversion.base);
    v.insert(31, m.deducible_bienes_inversion.cuota);
    v.insert(45, m.total_deducir);
    v.insert(46, m.diferencia);
    // Resultado: [64] = [46] (+ [58] y [76], que no hay); todo atribuible al Estado ([65] = 100 %).
    v.insert(64, m.diferencia);
    v.insert(66, m.diferencia);
    v.insert(110, m.compensar_pendiente);
    v.insert(78, m.compensar_aplicado);
    v.insert(87, m.compensar_pendiente - m.compensar_aplicado);
    v.insert(69, m.resultado);
    v.insert(71, m.resultado);

    let sin_actividad = m.devengado.is_empty() && m.recargo_equivalencia.is_empty() && m.total_deducir.is_zero() && m.base_exenta.is_zero();
    let tipo = if m.resultado > Decimal::ZERO {
        "I"
    } else if m.resultado < Decimal::ZERO {
        if m.a_devolver > Decimal::ZERO { "D" } else { "C" }
    } else {
        "N"
    };
    let valor = |campo: &CampoNumerico| (campo.casilla != 0).then(|| v.get(&campo.casilla).copied()).flatten();

    let mut p1 = P303_1.registro("303", valor);
    identificacion(&mut p1, tipo, empresa, m.periodo, true);
    // Cabecera: no foral, sin registro de devolución mensual, solo régimen general, no conjunta,
    // sin criterio de caja ni como destinatario, sin prorrata especial (opción y revocación),
    // sin concurso, sin SII. [128] solo en el último periodo («no», porque se presenta el 390);
    // [129] y [130] a «0» en los trimestrales.
    for (posicion, valor) in
        [(109, "2"), (110, "2"), (111, "3"), (112, "2"), (113, "2"), (114, "2"), (115, "2"), (116, "2"), (117, "2"), (127, "2")]
    {
        p1.poner(posicion, valor);
    }
    p1.poner(128, if m.periodo.es_ultimo() { "2" } else { "0" });
    for (casilla, constante) in TIPOS_303 {
        p1.poner(posicion_de(&P303_1, casilla), constante);
    }

    let mut p3 = P303_3.registro("303", valor);
    p3.poner(posicion_de(&P303_3, 65), "10000");
    if sin_actividad {
        p3.poner(425, "X");
    }
    let mut paginas = vec![p1, p3];
    if tipo == "D" {
        paginas.push(pagina_devolucion(empresa, &mut avisos));
    }

    avisos_identificacion(empresa, false, &mut avisos);
    if !m.base_exenta.is_zero() {
        avisos.push(format!(
            "Hay {} € de bases exentas o al 0 %: indique en el formulario si son entregas intracomunitarias [59], exportaciones [60] \
             u operaciones no sujetas [120].",
            crate::dinero::formato_es(crate::dinero::redondear(m.base_exenta))
        ));
    }
    if empresa.recargo_equivalencia {
        avisos.push("La empresa está en recargo de equivalencia: si solo tiene esa actividad no presenta el 303.".into());
    }
    avisos.push(
        "Revise en el formulario las preguntas de la cabecera (se contestan «no» y «solo régimen general») y la forma de pago.".into(),
    );
    fichero("303", m.periodo, &paginas, avisos)
}

/// Página «DID» con la cuenta de la empresa para la devolución.
fn pagina_devolucion(empresa: &DatosEmpresa, avisos: &mut Vec<String>) -> Registro {
    let mut r = P303_DID.registro("303", |_| None);
    let iban: String = empresa.iban.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase();
    if iban.is_empty() {
        avisos.push("Se pide la devolución pero la empresa no tiene IBAN: indíquelo en el formulario.".into());
        return r;
    }
    let bic: String = empresa.bic.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase();
    // Marca SEPA: 1 cuenta en España, 2 Unión Europea SEPA.
    let sepa = if iban.starts_with("ES") { "1" } else { "2" };
    r.poner(12, &format!("{:<11}", bic.chars().take(11).collect::<String>()))
        .poner(23, &format!("{:<34}", iban.chars().take(34).collect::<String>()))
        .poner(194, sepa);
    r
}

// ----- 130 -----

/// Fichero del 130 de un trimestre (estimación directa).
pub fn fichero_130(m: &Modelo130, empresa: &DatosEmpresa) -> FicheroAeat {
    let mut avisos = Vec::new();
    // [12] = [07] + [11] no admite negativos: un [07] negativo deja el trimestre a cero.
    let suma = m.resultado.max(Decimal::ZERO);
    if m.resultado < Decimal::ZERO {
        avisos.push("La casilla [07] sale negativa: el resultado [19] queda a cero (declaración negativa).".into());
    }
    let v: HashMap<u16, Decimal> = HashMap::from([
        (109, m.ingresos),
        (126, m.gastos),
        (143, m.rendimiento),
        (160, m.cuota),
        (177, m.pagos_anteriores),
        (194, m.retenciones),
        (211, m.resultado),
        (296, suma),
        (330, suma),
        (381, suma),
        (415, suma),
    ]);
    let mut r = P130.registro("130", por_posicion(&v));
    identificacion(&mut r, ingreso_o_negativa(suma), empresa, m.periodo, false);
    avisos_identificacion(empresa, true, &mut avisos);
    avisos.extend(m.avisos.iter().cloned());
    fichero("130", m.periodo, &[r], avisos)
}

// ----- 111 y 115 -----

/// Fichero del 111 de un trimestre (rendimientos dinerarios del trabajo y de actividades económicas).
pub fn fichero_111(m: &Modelo111, empresa: &DatosEmpresa) -> FicheroAeat {
    let mut avisos = Vec::new();
    let v: HashMap<u16, Decimal> = HashMap::from([
        (117, m.trabajo.base),
        (134, m.trabajo.retenciones),
        (201, m.actividades.base),
        (218, m.actividades.retenciones),
        (487, m.total_retenciones),
        (521, m.a_ingresar),
    ]);
    let mut r = P111.registro("111", por_posicion(&v));
    r.poner(109, &numerico(m.trabajo.perceptores as u64, 8)).poner(193, &numerico(m.actividades.perceptores as u64, 8));
    identificacion(&mut r, ingreso_o_negativa(m.a_ingresar), empresa, m.periodo, false);
    avisos_identificacion(empresa, true, &mut avisos);
    fichero("111", m.periodo, &[r], avisos)
}

/// Fichero del 115 de un trimestre (alquileres).
pub fn fichero_115(m: &Modelo115, empresa: &DatosEmpresa) -> FicheroAeat {
    let mut avisos = Vec::new();
    let v: HashMap<u16, Decimal> = HashMap::from([(124, m.arrendamientos.base), (141, m.arrendamientos.retenciones), (175, m.a_ingresar)]);
    let mut r = P115.registro("115", por_posicion(&v));
    r.poner(109, &numerico(m.arrendamientos.perceptores as u64, 15));
    identificacion(&mut r, ingreso_o_negativa(m.a_ingresar), empresa, m.periodo, false);
    avisos_identificacion(empresa, true, &mut avisos);
    fichero("115", m.periodo, &[r], avisos)
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::fiscal::irpf::OpcionesIrpf;
    use crate::fiscal::iva::OpcionesIva;
    use crate::fiscal::periodo::Periodo;
    use crate::fiscal::retenciones::BloqueRetenciones;

    fn t(n: usize) -> PeriodoFiscal {
        PeriodoFiscal::new(2026, Periodo::TRIMESTRES[n - 1])
    }

    fn empresa() -> DatosEmpresa {
        DatosEmpresa { nif: "B12345674".into(), nombre_fiscal: "Peña y Cía, S.L.".into(), iban: "ES91 2100 0418 4502 0005 1332".into(), ..Default::default() }
    }

    fn bc(tipo: Decimal, base: Decimal, cuota: Decimal) -> BaseCuota {
        BaseCuota { tipo, base, cuota }
    }

    /// Página del fichero por su cabecera.
    fn pagina<'a>(contenido: &'a str, modelo: &str, codigo: &str) -> &'a str {
        let inicio = contenido.find(&format!("<T{modelo}{codigo}>")).unwrap();
        let fin = contenido.find(&format!("</T{modelo}{codigo}>")).unwrap() + 12;
        &contenido[inicio..fin]
    }

    fn campo(texto: &str, posicion: usize, longitud: usize) -> String {
        texto.chars().skip(posicion - 1).take(longitud).collect()
    }

    fn m303() -> Modelo303 {
        Modelo303 {
            periodo: t(2),
            opciones: OpcionesIva::default(),
            devengado: vec![bc(dec!(21), dec!(1000), dec!(210)), bc(dec!(10), dec!(100), dec!(10)), bc(dec!(12), dec!(1), dec!(0.12))],
            recargo_equivalencia: vec![bc(dec!(5.2), dec!(100), dec!(5.20))],
            base_exenta: dec!(0),
            base_tiques: dec!(0),
            total_devengado: dec!(225.32),
            deducible_corrientes: bc(dec!(0), dec!(500), dec!(105)),
            deducible_bienes_inversion: bc(dec!(0), dec!(100), dec!(21)),
            deducible_corrientes_tipos: vec![],
            deducible_bienes_tipos: vec![],
            total_deducir: dec!(126),
            diferencia: dec!(99.32),
            compensar_pendiente: dec!(150),
            compensar_aplicado: dec!(99.32),
            resultado: dec!(0),
            a_ingresar: dec!(0),
            a_devolver: dec!(0),
            a_compensar: dec!(50.68),
            avisos: vec![],
        }
    }

    #[test]
    fn fichero_303_paginas_casillas_y_tipos() {
        let f = fichero_303(&m303(), &empresa());
        assert_eq!((f.nombre.as_str(), f.registros), ("modelo-303-2026-2T.txt", 2));
        assert!(f.contenido.starts_with("<T303020262T0000><AUX>"));
        assert!(f.contenido.ends_with("</T303020262T0000>"));
        assert_eq!(f.contenido.chars().count(), 328 + 1581 + 1017 + 18);
        let p1 = pagina(&f.contenido, "303", "01000");
        assert_eq!(p1.chars().count(), 1581);
        assert_eq!(campo(p1, 13, 10), "NB12345674", "resultado cero: tipo N");
        assert_eq!(campo(p1, 23, 80).trim_end(), "PEÑA Y CIA SL");
        assert_eq!(campo(p1, 103, 6), "20262T");
        assert_eq!(campo(p1, 109, 22), format!("223222222{}2000", " ".repeat(9)));
        assert_eq!(campo(p1, 226, 5), "00400");
        let importe = |x: Decimal| crate::fiscal::aeat::importe(x, 17);
        assert_eq!(campo(p1, 287, 39), format!("{}01000{}", importe(dec!(100)), importe(dec!(10)))); // [04] [05] [06]
        assert_eq!(campo(p1, 326, 39), format!("{}02100{}", importe(dec!(1000)), importe(dec!(210)))); // [07] [08] [09]
        assert_eq!(campo(p1, 623, 39), format!("{}00520{}", importe(dec!(100)), importe(dec!(5.2)))); // [22] [23] [24]
        assert_eq!(campo(p1, 696, 17), "00000000000022532"); // [27]
        assert_eq!(campo(p1, 713, 68), format!("{}{}{}{}", "00000000000050000", "00000000000010500", "00000000000010000", "00000000000002100"));
        assert_eq!(campo(p1, 1002, 34), "0000000000001260000000000000009932"); // [45] y [46]
        let p3 = pagina(&f.contenido, "303", "03000");
        assert_eq!(p3.chars().count(), 1017);
        assert_eq!(campo(p3, 199, 39), "000000000000099321000000000000000009932"); // [64], [65] y [66]
        assert_eq!(campo(p3, 255, 51), "000000000000150000000000000000993200000000000005068"); // [110], [78], [87]
        assert_eq!(campo(p3, 408, 18), "00000000000000000 ", "[71] y sin marca de «sin actividad»");
        assert!(f.avisos.iter().any(|a| a.contains("12 %")));
    }

    #[test]
    fn tipo_de_declaracion_y_devolucion() {
        let mut m = m303();
        m.resultado = dec!(-80);
        m.a_devolver = dec!(80);
        let f = fichero_303(&m, &empresa());
        assert_eq!(f.registros, 3);
        assert_eq!(campo(pagina(&f.contenido, "303", "01000"), 13, 1), "D");
        let did = pagina(&f.contenido, "303", "DID00");
        assert_eq!(did.chars().count(), 823);
        assert_eq!(campo(did, 23, 24), "ES9121000418450200051332");
        assert_eq!(campo(did, 194, 1), "1");
        assert_eq!(campo(pagina(&f.contenido, "303", "03000"), 408, 17), "N0000000000008000");
        m.a_devolver = dec!(0);
        assert_eq!(campo(pagina(&fichero_303(&m, &empresa()).contenido, "303", "01000"), 13, 1), "C");
        m.resultado = dec!(5);
        assert_eq!(campo(pagina(&fichero_303(&m, &empresa()).contenido, "303", "01000"), 13, 1), "I");
        // Sin operaciones: «sin actividad»; en el 4T, [128] «no».
        let vacio = Modelo303 {
            periodo: t(4),
            devengado: vec![],
            recargo_equivalencia: vec![],
            total_deducir: dec!(0),
            resultado: dec!(0),
            ..m303()
        };
        let f = fichero_303(&vacio, &empresa());
        assert_eq!(campo(pagina(&f.contenido, "303", "03000"), 425, 1), "X");
        assert_eq!(campo(pagina(&f.contenido, "303", "01000"), 128, 1), "2");
    }

    fn m130(resultado: Decimal) -> Modelo130 {
        Modelo130 {
            periodo: t(1),
            opciones: OpcionesIrpf::default(),
            ingresos: dec!(10000),
            ingresos_tiques: dec!(0),
            gastos: dec!(4000),
            gastos_facturas: dec!(4000),
            amortizaciones: dec!(0),
            rendimiento: dec!(6000),
            porcentaje: dec!(20),
            cuota: dec!(1200),
            pagos_anteriores: dec!(0),
            retenciones: dec!(1200) - resultado,
            resultado,
            a_ingresar: resultado.max(dec!(0)),
            avisos: vec![],
        }
    }

    #[test]
    fn fichero_130_por_posiciones() {
        let ana = DatosEmpresa { nif: "12345671F".into(), nombre: "García López Ana".into(), ..Default::default() };
        let f = fichero_130(&m130(dec!(1000)), &ana);
        assert_eq!(f.nombre, "modelo-130-2026-1T.txt");
        assert!(f.contenido.starts_with("<T130020261T0000><AUX>"));
        let p = pagina(&f.contenido, "130", "01000");
        assert_eq!(p.chars().count(), 600);
        assert_eq!(campo(p, 13, 10), "I12345671F");
        assert_eq!(campo(p, 83, 20), " ".repeat(20));
        assert_eq!(campo(p, 103, 6), "20261T");
        assert_eq!(campo(p, 109, 17), "00000000001000000"); // [01]
        assert_eq!(campo(p, 211, 17), "00000000000100000"); // [07]
        assert_eq!(campo(p, 415, 17), "00000000000100000"); // [19]
        assert_eq!(campo(p, 432, 1), " ");
        assert_eq!(f.avisos.len(), 1, "persona física: {:?}", f.avisos);

        let f = fichero_130(&m130(dec!(-200)), &ana);
        let p = pagina(&f.contenido, "130", "01000");
        assert_eq!(campo(p, 13, 1), "N");
        assert_eq!(campo(p, 211, 17), "N0000000000020000");
        assert_eq!(campo(p, 296, 17), "0".repeat(17));
        assert_eq!(f.avisos.len(), 2);
    }

    #[test]
    fn ficheros_111_y_115() {
        let m = Modelo111 {
            periodo: t(3),
            trabajo: BloqueRetenciones { perceptores: 1, base: dec!(2000), retenciones: dec!(200) },
            actividades: BloqueRetenciones { perceptores: 2, base: dec!(800), retenciones: dec!(96) },
            total_retenciones: dec!(296),
            a_ingresar: dec!(296),
            perceptores: vec![],
        };
        let f = fichero_111(&m, &empresa());
        assert!(f.contenido.starts_with("<T111020263T0000>"));
        let p = pagina(&f.contenido, "111", "01000");
        assert_eq!(p.chars().count(), 1000);
        assert_eq!(campo(p, 13, 1), "I");
        assert_eq!(campo(p, 109, 42), "000000010000000000020000000000000000020000");
        assert_eq!(campo(p, 193, 42), "000000020000000000008000000000000000009600");
        assert_eq!(campo(p, 487, 51), format!("{}{}{}", "00000000000029600", "0".repeat(17), "00000000000029600"));
        assert!(f.avisos.is_empty(), "{:?}", f.avisos);

        let m = Modelo115 {
            periodo: t(3),
            arrendamientos: BloqueRetenciones { perceptores: 0, base: dec!(0), retenciones: dec!(0) },
            a_ingresar: dec!(0),
            perceptores: vec![],
        };
        let p115 = fichero_115(&m, &empresa());
        let p = pagina(&p115.contenido, "115", "01000");
        assert_eq!(p.chars().count(), 500);
        assert_eq!(campo(p, 13, 1), "N");
        assert_eq!(campo(p, 109, 83), "0".repeat(83));
        assert_eq!(campo(p, 192, 1), " ");
    }
}
