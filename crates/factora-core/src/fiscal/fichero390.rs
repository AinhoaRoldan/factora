//! Fichero del modelo 390 (resumen anual del IVA) con el diseño de registro de la AEAT para
//! importar en el formulario de presentación («DR390e2025», versión 1.02, publicado en la Sede:
//! `static_files/Sede/Disenyo_registro/DR_300_399/archivos_25/dr390e2025.xlsx`).
//!
//! Desde 2023 el 390 se presenta con un formulario web; el formulario admite importar un fichero
//! con este diseño (una envoltura `<T390…>` con las páginas una tras otra, sin saltos de línea).
//! Factora rellena las casillas que calcula y deja el resto a cero o en blanco para completarlas
//! en el formulario:
//! - Página 1: NIF, razón social y ejercicio. Las preguntas («sí/no») van a «0» (sin contestar) y
//!   las actividades (clave, epígrafe del IAE), en blanco, salvo la marca de que se presenta el 347.
//! - Página 2: IVA devengado en régimen ordinario por tipo y total ([01]-[06], [700]-[703],
//!   [667]-[670], [33], [34]); 2 bis: recargo de equivalencia por tipo y total de cuotas ([47]).
//! - Página 3: IVA deducible en operaciones interiores corrientes y de bienes de inversión por
//!   tipo y totales ([48]-[51] y desgloses).
//! - Página 4: suma de deducciones [64] y resultado del régimen general [65].
//! - Página 6: suma de resultados [84], compensación del ejercicio anterior [85], resultado [86],
//!   total a ingresar de las autoliquidaciones [95], resultado del último periodo a compensar
//!   [97] y volumen de operaciones en régimen general [99] y total [108].
//! - Página 7 (operaciones específicas y prorratas), a cero. Las páginas 5 (régimen simplificado)
//!   y 8 (sectores diferenciados) no se incluyen: Factora no lleva esos regímenes.
//!
//! No contrastado con el formulario real (no se puede probar la importación sin certificado):
//! si las páginas vacías son obligatorias, la versión del programa y el NIF de la entidad
//! desarrolladora de la cabecera (se dejan en blanco, no somos entidad registrada).

use std::collections::HashMap;

use rust_decimal::Decimal;

use super::aeat::{alfanumerico, importe, importe_n, nif, numerico};
use super::iva::Modelo390;
use super::presentacion::FicheroAeat;
use super::registro::BaseCuota;
use crate::empresa::DatosEmpresa;
use crate::nif::{self as validacion_nif, TipoNif};

/// Campo numérico de una página: posición, longitud, si admite signo («N») y casilla (0 = sin casilla).
#[derive(Debug, Clone, Copy)]
struct Campo {
    posicion: u16,
    longitud: u8,
    con_signo: bool,
    casilla: u16,
}

const fn c(posicion: u16, longitud: u8, con_signo: bool, casilla: u16) -> Campo {
    Campo { posicion, longitud, con_signo, casilla }
}

/// Página del diseño: los campos alfanuméricos quedan en blanco y los numéricos a cero salvo
/// que se les dé valor por su casilla.
struct Pagina {
    codigo: &'static str,
    longitud: usize,
    campos: &'static [Campo],
}

/// Campos numéricos de cada página, transcritos del diseño de registro (columnas «Posic.»,
/// «Lon», «Tipo» y el número de casilla de la descripción).
const PAGINAS: [Pagina; 7] = [
    // Página 01000: 1187 posiciones
    Pagina {
        codigo: "01000",
        longitud: 1187,
        campos: &[
            c(103, 4, false, 0), c(133, 1, false, 0), c(134, 1, false, 0), c(734, 8, false, 0), c(843, 8, false, 0), c(952, 8, false, 0),
        ],
    },
    // Página 02000: 1806 posiciones
    Pagina {
        codigo: "02000",
        longitud: 1806,
        campos: &[
            c(13, 17, true, 700), c(30, 17, true, 701), c(47, 17, true, 667), c(64, 17, true, 668), c(81, 17, true, 1), c(98, 17, true, 2),
            c(115, 17, true, 702), c(132, 17, true, 703), c(149, 17, true, 669), c(166, 17, true, 670), c(183, 17, true, 3), c(200, 17, true, 4),
            c(217, 17, true, 5), c(234, 17, true, 6), c(251, 17, true, 704), c(268, 17, true, 705), c(285, 17, true, 671), c(302, 17, true, 672),
            c(319, 17, true, 500), c(336, 17, true, 501), c(353, 17, true, 706), c(370, 17, true, 707), c(387, 17, true, 673), c(404, 17, true, 674),
            c(421, 17, true, 502), c(438, 17, true, 503), c(455, 17, true, 504), c(472, 17, true, 505), c(489, 17, true, 708), c(506, 17, true, 709),
            c(523, 17, true, 675), c(540, 17, true, 676), c(557, 17, true, 643), c(574, 17, true, 644), c(591, 17, true, 710), c(608, 17, true, 711),
            c(625, 17, true, 677), c(642, 17, true, 678), c(659, 17, true, 645), c(676, 17, true, 646), c(693, 17, true, 647), c(710, 17, true, 648),
            c(727, 17, true, 712), c(744, 17, true, 713), c(761, 17, true, 679), c(778, 17, true, 680), c(795, 17, true, 7), c(812, 17, true, 8),
            c(829, 17, true, 714), c(846, 17, true, 715), c(863, 17, true, 681), c(880, 17, true, 682), c(897, 17, true, 9), c(914, 17, true, 10),
            c(931, 17, true, 11), c(948, 17, true, 12), c(965, 17, true, 13), c(982, 17, true, 14), c(999, 17, true, 716), c(1016, 17, true, 717),
            c(1033, 17, true, 683), c(1050, 17, true, 684), c(1067, 17, true, 21), c(1084, 17, true, 22), c(1101, 17, true, 718), c(1118, 17, true, 719),
            c(1135, 17, true, 685), c(1152, 17, true, 686), c(1169, 17, true, 23), c(1186, 17, true, 24), c(1203, 17, true, 25), c(1220, 17, true, 26),
            c(1237, 17, true, 720), c(1254, 17, true, 721), c(1271, 17, true, 687), c(1288, 17, true, 688), c(1305, 17, true, 545), c(1322, 17, true, 546),
            c(1339, 17, true, 722), c(1356, 17, true, 723), c(1373, 17, true, 689), c(1390, 17, true, 690), c(1407, 17, true, 547), c(1424, 17, true, 548),
            c(1441, 17, true, 551), c(1458, 17, true, 552), c(1475, 17, true, 27), c(1492, 17, true, 28), c(1509, 17, true, 29), c(1526, 17, true, 30),
            c(1543, 17, true, 649), c(1560, 17, true, 650), c(1577, 17, true, 31), c(1594, 17, true, 32), c(1611, 17, true, 33), c(1628, 17, true, 34),
        ],
    },
    // Página 02B00: 531 posiciones
    Pagina {
        codigo: "02B00",
        longitud: 531,
        campos: &[
            c(13, 17, true, 663), c(30, 17, true, 664), c(47, 17, true, 691), c(64, 17, true, 692), c(81, 17, true, 35), c(98, 17, true, 36),
            c(115, 17, true, 665), c(132, 17, true, 666), c(149, 17, true, 693), c(166, 17, true, 694), c(183, 17, true, 599), c(200, 17, true, 600),
            c(217, 17, true, 601), c(234, 17, true, 602), c(251, 17, true, 41), c(268, 17, true, 42), c(285, 17, true, 43), c(302, 17, true, 44),
            c(319, 17, true, 45), c(336, 17, true, 46), c(353, 17, true, 47),
        ],
    },
    // Página 03000: 1840 posiciones
    Pagina {
        codigo: "03000",
        longitud: 1840,
        campos: &[
            c(13, 17, true, 695), c(30, 17, true, 696), c(47, 17, true, 190), c(64, 17, true, 191), c(81, 17, true, 724), c(98, 17, true, 725),
            c(115, 17, true, 697), c(132, 17, true, 698), c(149, 17, true, 603), c(166, 17, true, 604), c(183, 17, true, 605), c(200, 17, true, 606),
            c(217, 17, true, 48), c(234, 17, true, 49), c(251, 17, true, 745), c(268, 17, true, 746), c(285, 17, true, 506), c(302, 17, true, 507),
            c(319, 17, true, 726), c(336, 17, true, 727), c(353, 17, true, 747), c(370, 17, true, 748), c(387, 17, true, 607), c(404, 17, true, 608),
            c(421, 17, true, 609), c(438, 17, true, 610), c(455, 17, true, 512), c(472, 17, true, 513), c(489, 17, true, 749), c(506, 17, true, 750),
            c(523, 17, true, 196), c(540, 17, true, 197), c(557, 17, true, 728), c(574, 17, true, 729), c(591, 17, true, 751), c(608, 17, true, 752),
            c(625, 17, true, 611), c(642, 17, true, 612), c(659, 17, true, 613), c(676, 17, true, 614), c(693, 17, true, 50), c(710, 17, true, 51),
            c(727, 17, true, 753), c(744, 17, true, 754), c(761, 17, true, 514), c(778, 17, true, 515), c(795, 17, true, 730), c(812, 17, true, 731),
            c(829, 17, true, 755), c(846, 17, true, 756), c(863, 17, true, 615), c(880, 17, true, 616), c(897, 17, true, 617), c(914, 17, true, 618),
            c(931, 17, true, 520), c(948, 17, true, 521), c(965, 17, true, 757), c(982, 17, true, 758), c(999, 17, true, 202), c(1016, 17, true, 203),
            c(1033, 17, true, 732), c(1050, 17, true, 733), c(1067, 17, true, 759), c(1084, 17, true, 760), c(1101, 17, true, 619), c(1118, 17, true, 620),
            c(1135, 17, true, 621), c(1152, 17, true, 622), c(1169, 17, true, 52), c(1186, 17, true, 53), c(1203, 17, true, 761), c(1220, 17, true, 762),
            c(1237, 17, true, 208), c(1254, 17, true, 209), c(1271, 17, true, 734), c(1288, 17, true, 735), c(1305, 17, true, 763), c(1322, 17, true, 764),
            c(1339, 17, true, 623), c(1356, 17, true, 624), c(1373, 17, true, 625), c(1390, 17, true, 626), c(1407, 17, true, 54), c(1424, 17, true, 55),
            c(1441, 17, true, 765), c(1458, 17, true, 766), c(1475, 17, true, 214), c(1492, 17, true, 215), c(1509, 17, true, 736), c(1526, 17, true, 737),
            c(1543, 17, true, 767), c(1560, 17, true, 768), c(1577, 17, true, 627), c(1594, 17, true, 628), c(1611, 17, true, 629), c(1628, 17, true, 630),
            c(1645, 17, true, 56), c(1662, 17, true, 57),
        ],
    },
    // Página 04000: 854 posiciones
    Pagina {
        codigo: "04000",
        longitud: 854,
        campos: &[
            c(13, 17, true, 769), c(30, 17, true, 770), c(47, 17, true, 220), c(64, 17, true, 221), c(81, 17, true, 738), c(98, 17, true, 739),
            c(115, 17, true, 771), c(132, 17, true, 772), c(149, 17, true, 631), c(166, 17, true, 632), c(183, 17, true, 633), c(200, 17, true, 634),
            c(217, 17, true, 58), c(234, 17, true, 59), c(251, 17, true, 773), c(268, 17, true, 774), c(285, 17, true, 587), c(302, 17, true, 588),
            c(319, 17, true, 740), c(336, 17, true, 741), c(353, 17, true, 775), c(370, 17, true, 776), c(387, 17, true, 635), c(404, 17, true, 636),
            c(421, 17, true, 637), c(438, 17, true, 638), c(455, 17, true, 597), c(472, 17, true, 598), c(489, 17, true, 60), c(506, 17, true, 61),
            c(523, 17, true, 660), c(540, 17, true, 661), c(557, 17, true, 639), c(574, 17, true, 62), c(591, 17, true, 651), c(608, 17, true, 652),
            c(625, 17, true, 63), c(642, 17, true, 522), c(659, 17, true, 64), c(676, 17, true, 65),
        ],
    },
    // Página 06000: 828 posiciones
    Pagina {
        codigo: "06000",
        longitud: 828,
        campos: &[
            c(13, 17, true, 658), c(30, 17, true, 84), c(47, 17, false, 659), c(64, 17, false, 85), c(81, 17, true, 86), c(98, 5, false, 87),
            c(103, 5, false, 88), c(108, 5, false, 89), c(113, 5, false, 90), c(118, 5, false, 91), c(123, 17, true, 0), c(140, 17, true, 0),
            c(157, 17, true, 92), c(174, 17, false, 0), c(191, 17, false, 93), c(208, 17, true, 94), c(225, 17, false, 95), c(242, 17, false, 96),
            c(259, 17, false, 524), c(276, 17, false, 97), c(293, 17, false, 98), c(310, 17, false, 662), c(327, 17, false, 525), c(344, 17, false, 526),
            c(361, 17, true, 99), c(378, 17, true, 653), c(395, 17, true, 103), c(412, 17, true, 104), c(429, 17, true, 105), c(446, 17, true, 110),
            c(463, 17, true, 125), c(480, 17, true, 126), c(497, 17, true, 127), c(514, 17, true, 128), c(531, 17, true, 100), c(548, 17, true, 101),
            c(565, 17, true, 102), c(582, 17, true, 227), c(599, 17, true, 228), c(616, 17, true, 106), c(633, 17, true, 107), c(650, 17, true, 108),
        ],
    },
    // Página 07000: 776 posiciones
    Pagina {
        codigo: "07000",
        longitud: 776,
        campos: &[
            c(13, 17, true, 230), c(30, 17, true, 109), c(47, 17, true, 231), c(64, 17, true, 232), c(81, 17, true, 111), c(98, 17, true, 113),
            c(115, 17, true, 523), c(132, 17, true, 654), c(149, 17, true, 655), c(166, 17, true, 656), c(183, 17, true, 657), c(243, 17, false, 115),
            c(260, 17, false, 116), c(278, 5, false, 118), c(326, 17, false, 0), c(343, 17, false, 0), c(361, 5, false, 0), c(409, 17, false, 0),
            c(426, 17, false, 0), c(444, 5, false, 0), c(492, 17, false, 0), c(509, 17, false, 0), c(527, 5, false, 0), c(575, 17, false, 0),
            c(592, 17, false, 0), c(610, 5, false, 0),
        ],
    },
];

/// Casillas de base y cuota del IVA devengado en régimen ordinario por tipo (página 2).
const DEVENGADO: [(Decimal, u16, u16); 7] = [
    (Decimal::from_parts(0, 0, 0, false, 0), 700, 701),
    (Decimal::from_parts(2, 0, 0, false, 0), 667, 668),
    (Decimal::from_parts(4, 0, 0, false, 0), 1, 2),
    (Decimal::from_parts(5, 0, 0, false, 0), 702, 703),
    (Decimal::from_parts(75, 0, 0, false, 1), 669, 670),
    (Decimal::from_parts(10, 0, 0, false, 0), 3, 4),
    (Decimal::from_parts(21, 0, 0, false, 0), 5, 6),
];

/// Recargo de equivalencia por tipo (página 2 bis).
const RECARGO: [(Decimal, u16, u16); 8] = [
    (Decimal::from_parts(0, 0, 0, false, 0), 663, 664),
    (Decimal::from_parts(26, 0, 0, false, 2), 691, 692),
    (Decimal::from_parts(5, 0, 0, false, 1), 35, 36),
    (Decimal::from_parts(62, 0, 0, false, 2), 665, 666),
    (Decimal::from_parts(1, 0, 0, false, 0), 693, 694),
    (Decimal::from_parts(14, 0, 0, false, 1), 599, 600),
    (Decimal::from_parts(52, 0, 0, false, 1), 601, 602),
    (Decimal::from_parts(175, 0, 0, false, 2), 41, 42),
];

/// IVA deducible en operaciones interiores corrientes por tipo (página 3).
const DEDUCIBLE_CORRIENTES: [(Decimal, u16, u16); 6] = [
    (Decimal::from_parts(2, 0, 0, false, 0), 695, 696),
    (Decimal::from_parts(4, 0, 0, false, 0), 190, 191),
    (Decimal::from_parts(5, 0, 0, false, 0), 724, 725),
    (Decimal::from_parts(75, 0, 0, false, 1), 697, 698),
    (Decimal::from_parts(10, 0, 0, false, 0), 603, 604),
    (Decimal::from_parts(21, 0, 0, false, 0), 605, 606),
];

/// IVA deducible en operaciones interiores de bienes de inversión por tipo (página 3).
const DEDUCIBLE_BIENES: [(Decimal, u16, u16); 6] = [
    (Decimal::from_parts(2, 0, 0, false, 0), 749, 750),
    (Decimal::from_parts(4, 0, 0, false, 0), 196, 197),
    (Decimal::from_parts(5, 0, 0, false, 0), 728, 729),
    (Decimal::from_parts(75, 0, 0, false, 1), 751, 752),
    (Decimal::from_parts(10, 0, 0, false, 0), 611, 612),
    (Decimal::from_parts(21, 0, 0, false, 0), 613, 614),
];

/// Reparte bases y cuotas por tipo en sus casillas; avisa de los tipos sin casilla.
fn por_tipo(
    lineas: &[BaseCuota],
    tabla: &[(Decimal, u16, u16)],
    que: &str,
    casillas: &mut HashMap<u16, Decimal>,
    avisos: &mut Vec<String>,
) {
    for l in lineas {
        match tabla.iter().find(|(tipo, _, _)| *tipo == l.tipo) {
            Some((_, base, cuota)) => {
                *casillas.entry(*base).or_default() += l.base;
                *casillas.entry(*cuota).or_default() += l.cuota;
            }
            None => avisos.push(format!("{que} al {} %: el 390 no tiene casilla para ese tipo.", l.tipo.normalize())),
        }
    }
}

/// Valores de las casillas que calcula Factora.
fn casillas(m: &Modelo390, avisos: &mut Vec<String>) -> HashMap<u16, Decimal> {
    let a = &m.anual;
    let mut v = HashMap::new();
    por_tipo(&a.devengado, &DEVENGADO, "IVA devengado", &mut v, avisos);
    let base_devengada: Decimal = a.devengado.iter().map(|l| l.base).sum();
    let cuota_devengada: Decimal = a.devengado.iter().map(|l| l.cuota).sum();
    v.insert(33, base_devengada);
    v.insert(34, cuota_devengada);
    por_tipo(&a.recargo_equivalencia, &RECARGO, "Recargo de equivalencia", &mut v, avisos);
    v.insert(47, a.total_devengado);

    por_tipo(&a.deducible_corrientes_tipos, &DEDUCIBLE_CORRIENTES, "IVA deducible", &mut v, avisos);
    v.insert(48, a.deducible_corrientes.base);
    v.insert(49, a.deducible_corrientes.cuota);
    por_tipo(&a.deducible_bienes_tipos, &DEDUCIBLE_BIENES, "IVA deducible de bienes de inversión", &mut v, avisos);
    v.insert(50, a.deducible_bienes_inversion.base);
    v.insert(51, a.deducible_bienes_inversion.cuota);
    v.insert(64, a.total_deducir);
    v.insert(65, a.diferencia);

    // Resultado de la liquidación anual: [84] = [65] (+ [658], que no hay); [86] = [84] − [85].
    v.insert(84, a.diferencia);
    v.insert(85, a.compensar_aplicado);
    v.insert(86, a.diferencia - a.compensar_aplicado);
    // Resultados de las autoliquidaciones del ejercicio.
    let a_ingresar: Decimal = m.trimestres.iter().map(|t| t.resultado.max(Decimal::ZERO)).sum();
    v.insert(95, a_ingresar);
    if let Some(ultimo) = m.trimestres.last().filter(|t| t.resultado < Decimal::ZERO) {
        v.insert(97, -ultimo.resultado);
        avisos.push("El último trimestre sale negativo: se declara «a compensar» [97]; si pidió la devolución, páselo a [98].".into());
    }
    // Volumen de operaciones: solo el régimen general; las bases exentas o al 0 % se avisan.
    v.insert(99, base_devengada);
    v.insert(108, base_devengada);
    if !a.base_exenta.is_zero() {
        avisos.push(format!(
            "Hay {} € de bases exentas o al 0 %: indique en el formulario si son entregas intracomunitarias [103], \
             exportaciones [104] u operaciones exentas [105] y sume el total [108].",
            crate::dinero::formato_es(crate::dinero::redondear(a.base_exenta))
        ));
    }
    v
}

/// Texto de una página con los valores de sus casillas.
fn pagina(p: &Pagina, valores: &HashMap<u16, Decimal>) -> Vec<char> {
    let mut texto: Vec<char> = vec![' '; p.longitud];
    let mut poner = |posicion: usize, valor: &str| {
        for (i, ch) in valor.chars().enumerate() {
            texto[posicion - 1 + i] = ch;
        }
    };
    poner(1, &format!("<T390{}>", p.codigo));
    for campo in p.campos {
        let valor = valores.get(&campo.casilla).copied().filter(|_| campo.casilla != 0).unwrap_or_default();
        let longitud = usize::from(campo.longitud);
        let texto_campo = if campo.longitud == 17 {
            if campo.con_signo { importe_n(valor, longitud) } else { importe(valor.max(Decimal::ZERO), longitud) }
        } else {
            numerico(0, longitud)
        };
        poner(usize::from(campo.posicion), &texto_campo);
    }
    poner(p.longitud - 11, &format!("</T390{}>", p.codigo));
    texto
}

/// Fichero del 390 para importar en el formulario de la AEAT. `presenta_347`: marca de la
/// página 1 («Declaración anual de operaciones con terceras personas»).
pub fn fichero_390(m: &Modelo390, empresa: &DatosEmpresa, presenta_347: bool) -> FicheroAeat {
    let mut avisos = Vec::new();
    let valores = casillas(m, &mut avisos);
    let ejercicio = numerico(u64::try_from(m.ejercicio).unwrap_or(0), 4);

    let mut paginas: Vec<String> = Vec::new();
    for p in &PAGINAS {
        let mut texto = pagina(p, &valores);
        if p.codigo == "01000" {
            let mut poner = |posicion: usize, valor: &str| {
                for (i, ch) in valor.chars().enumerate() {
                    texto[posicion - 1 + i] = ch;
                }
            };
            poner(14, &nif(&empresa.nif));
            poner(23, &alfanumerico(empresa.nombre_facturacion(), 60));
            poner(103, &ejercicio);
            // Preguntas de «sí/no» sin contestar ("0"): registro de devolución mensual, grupo de
            // entidades, dominante, dependiente, art. 163 sexies, concurso y criterio de caja.
            for posicion in [109, 110, 118, 119, 120, 130, 131, 132] {
                poner(posicion, "0");
            }
            poner(430, if presenta_347 { "1" } else { "0" });
        }
        paginas.push(texto.into_iter().collect());
    }

    match validacion_nif::validar(&empresa.nif) {
        Err(_) => avisos.push(format!("El NIF de la empresa («{}») no es válido.", empresa.nif)),
        Ok((_, TipoNif::PersonaFisica | TipoNif::Extranjero)) => avisos.push(
            "Persona física: el fichero lleva el nombre completo en «Apellidos»; sepárelo en apellidos y nombre en el formulario.".into(),
        ),
        Ok(_) => {}
    }
    avisos.push("Complete en el formulario la actividad principal (clave y epígrafe del IAE).".into());
    if empresa.recargo_equivalencia {
        avisos.push("La empresa está en recargo de equivalencia: si solo tiene esa actividad no presenta el 390.".into());
    }

    let identificador = format!("390{}{ejercicio}0A0000", "0");
    let mut contenido = format!("<T{identificador}><AUX>{}</AUX>", " ".repeat(300));
    contenido.extend(paginas.iter().map(String::as_str));
    contenido.push_str(&format!("</T{identificador}>"));
    FicheroAeat { modelo: "390".into(), nombre: FicheroAeat::nombre_de("390", m.ejercicio), registros: paginas.len(), contenido, avisos }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::fiscal::iva::{Modelo303, OpcionesIva, ResumenTrimestre};
    use crate::fiscal::periodo::{Periodo, PeriodoFiscal};

    fn bc(tipo: Decimal, base: Decimal, cuota: Decimal) -> BaseCuota {
        BaseCuota { tipo, base, cuota }
    }

    fn modelo() -> Modelo390 {
        let anual = Modelo303 {
            periodo: PeriodoFiscal::anual(2026),
            opciones: OpcionesIva::default(),
            devengado: vec![bc(dec!(21), dec!(3000), dec!(630)), bc(dec!(10), dec!(100), dec!(10)), bc(dec!(12), dec!(1), dec!(0.12))],
            recargo_equivalencia: vec![bc(dec!(5.2), dec!(100), dec!(5.20))],
            base_exenta: dec!(50),
            base_tiques: dec!(0),
            total_devengado: dec!(645.32),
            deducible_corrientes: bc(dec!(0), dec!(500), dec!(105)),
            deducible_bienes_inversion: bc(dec!(0), dec!(1000), dec!(210)),
            deducible_corrientes_tipos: vec![bc(dec!(21), dec!(500), dec!(105))],
            deducible_bienes_tipos: vec![bc(dec!(21), dec!(1000), dec!(210))],
            total_deducir: dec!(315),
            diferencia: dec!(330.32),
            compensar_pendiente: dec!(40),
            compensar_aplicado: dec!(40),
            resultado: dec!(290.32),
            a_ingresar: dec!(290.32),
            a_devolver: dec!(0),
            a_compensar: dec!(0),
            avisos: vec![],
        };
        let trimestre = |p, r| ResumenTrimestre {
            periodo: PeriodoFiscal::new(2026, p),
            total_devengado: dec!(0),
            total_deducir: dec!(0),
            resultado: r,
            guardado: false,
        };
        Modelo390::new(
            anual,
            vec![trimestre(Periodo::T1, dec!(300)), trimestre(Periodo::T2, dec!(0)), trimestre(Periodo::T3, dec!(30.32)), trimestre(Periodo::T4, dec!(-40))],
        )
    }

    /// Página del fichero por su código.
    fn pagina_de<'a>(contenido: &'a str, codigo: &str) -> &'a str {
        let inicio = contenido.find(&format!("<T390{codigo}>")).unwrap();
        let fin = contenido.find(&format!("</T390{codigo}>")).unwrap() + 12;
        &contenido[inicio..fin]
    }

    fn campo(texto: &str, posicion: usize, longitud: usize) -> String {
        texto.chars().skip(posicion - 1).take(longitud).collect()
    }

    #[test]
    fn longitudes_de_las_paginas_y_envoltura() {
        let empresa = DatosEmpresa { nif: "B12345674".into(), nombre_fiscal: "Peña y Cía, S.L.".into(), ..Default::default() };
        let f = fichero_390(&modelo(), &empresa, true);
        assert_eq!((f.nombre.as_str(), f.registros), ("modelo-390-2026.txt", 7));
        assert!(f.contenido.starts_with("<T390020260A0000><AUX>"));
        assert!(f.contenido.ends_with("</T390020260A0000>"));
        assert_eq!(campo(&f.contenido, 323, 6), "</AUX>");
        for (codigo, longitud) in [("01000", 1187), ("02000", 1806), ("02B00", 531), ("03000", 1840), ("04000", 854), ("06000", 828), ("07000", 776)] {
            assert_eq!(pagina_de(&f.contenido, codigo).chars().count(), longitud, "página {codigo}");
        }
        let total: usize = 328 + [1187, 1806, 531, 1840, 854, 828, 776].iter().sum::<usize>() + 18;
        assert_eq!(f.contenido.chars().count(), total);
        assert!(!f.contenido.contains('\n'));

        let p1 = pagina_de(&f.contenido, "01000");
        assert_eq!(campo(p1, 14, 9), "B12345674");
        assert_eq!(campo(p1, 23, 60).trim_end(), "PEÑA Y CIA SL");
        assert_eq!(campo(p1, 103, 4), "2026");
        assert_eq!(campo(p1, 109, 2), "00");
        assert_eq!(campo(p1, 430, 1), "1");
        assert_eq!(campo(p1, 734, 8), "00000000");
        assert_eq!(campo(p1, 148, 40).trim(), "");
    }

    #[test]
    fn casillas_calculadas() {
        let f = fichero_390(&modelo(), &DatosEmpresa { nif: "B12345674".into(), ..Default::default() }, false);
        let p2 = pagina_de(&f.contenido, "02000");
        assert_eq!(campo(p2, 217, 17), "00000000000300000"); // [05]
        assert_eq!(campo(p2, 234, 17), "00000000000063000"); // [06]
        assert_eq!(campo(p2, 183, 17), "00000000000010000"); // [03]
        assert_eq!(campo(p2, 13, 17), "0".repeat(17)); // [700]
        assert_eq!(campo(p2, 1611, 17), "00000000000310100"); // [33] (incluye el 12 % sin casilla)
        assert_eq!(campo(p2, 1645, 150).trim(), "");
        let p2b = pagina_de(&f.contenido, "02B00");
        assert_eq!(campo(p2b, 234, 17), "00000000000000520"); // [602]
        assert_eq!(campo(p2b, 353, 17), "00000000000064532"); // [47]
        let p3 = pagina_de(&f.contenido, "03000");
        assert_eq!(campo(p3, 200, 17), "00000000000010500"); // [606]
        assert_eq!(campo(p3, 676, 17), "00000000000021000"); // [614]
        assert_eq!(campo(p3, 710, 17), "00000000000021000"); // [51]
        let p4 = pagina_de(&f.contenido, "04000");
        assert_eq!(campo(p4, 659, 34), "0000000000003150000000000000033032"); // [64] y [65]
        let p6 = pagina_de(&f.contenido, "06000");
        assert_eq!(campo(p6, 30, 17), "00000000000033032"); // [84]
        assert_eq!(campo(p6, 64, 34), "0000000000000400000000000000029032"); // [85] y [86]
        assert_eq!(campo(p6, 98, 25), "0".repeat(25)); // territorios
        assert_eq!(campo(p6, 225, 17), "00000000000033032"); // [95] = 300 + 30,32
        assert_eq!(campo(p6, 276, 17), "00000000000004000"); // [97]
        assert_eq!(campo(p6, 361, 17), "00000000000310100"); // [99]
        assert_eq!(campo(p6, 650, 17), "00000000000310100"); // [108]
        let p1 = pagina_de(&f.contenido, "01000");
        assert_eq!(campo(p1, 430, 1), "0");
        // Avisos: tipo 12 % sin casilla, último trimestre negativo, bases exentas, actividad.
        assert_eq!(f.avisos.len(), 4, "{:?}", f.avisos);
        assert!(f.avisos[0].contains("12 %"));
    }

    #[test]
    fn negativos_con_n() {
        let mut m = modelo();
        m.anual.diferencia = dec!(-12.5);
        m.anual.compensar_aplicado = dec!(0);
        let f = fichero_390(&m, &DatosEmpresa::default(), false);
        let p4 = pagina_de(&f.contenido, "04000");
        assert_eq!(campo(p4, 676, 17), "N0000000000001250");
        // Las casillas sin signo no admiten negativos: [85] a cero.
        let p6 = pagina_de(&f.contenido, "06000");
        assert_eq!(campo(p6, 64, 17), "0".repeat(17));
    }
}
