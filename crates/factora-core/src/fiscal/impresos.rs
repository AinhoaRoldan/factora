//! Versiones imprimibles de libros y modelos: cada una es un [`Informe`] (tabla genérica) que
//! el módulo de impresión convierte en PDF con la plantilla de listados.
//!
//! Los modelos se imprimen como resumen («casilla, concepto, importe») o como relación de
//! perceptores o declarados; son un borrador para revisar y archivar, no el impreso oficial.

use rust_decimal::Decimal;

use super::bienes::LibroBienes;
use super::csv;
use super::irpf::Modelo130;
use super::iva::{Modelo303, Modelo390};
use super::libros::LibroRegistro;
use super::registro::{BaseCuota, Libro};
use super::retenciones::{BloqueRetenciones, Modelo111, Modelo115, Perceptor, ResumenAnualRetenciones};
use super::terceros::Modelo347;
use crate::dinero::{formato_es, redondear};
use crate::documento::TipoDocumento;
use crate::informes::{Columna, Informe};

fn columnas(definicion: &[(&str, bool)]) -> Vec<Columna> {
    definicion.iter().map(|(t, n)| Columna { titulo: (*t).into(), numerica: *n }).collect()
}

/// Importe con formato español y dos decimales (sin símbolo: las columnas ya dicen que son euros).
fn i(valor: Decimal) -> String {
    formato_es(redondear(valor))
}

fn pct(valor: Decimal) -> String {
    format!("{} %", csv::porcentaje(valor))
}

// ----- Libros -----

/// Libro registro de facturas emitidas o recibidas: una fila por documento.
pub fn libro_registro(libro: &LibroRegistro, epigrafes: &[String]) -> Informe {
    let recibidas = libro.libro == Libro::Recibidas;
    let mut definicion = vec![("Fecha", false), ("Número", false)];
    if recibidas {
        definicion.extend([("Fra. proveedor", false), ("NIF", false), ("Proveedor", false), ("Epígrafe", false)]);
    } else {
        definicion.extend([("Tipo", false), ("NIF", false), ("Destinatario", false)]);
    }
    definicion.extend([("Base", true), ("% IVA", true), ("Cuota IVA", true), ("Recargo", true), ("Retención", true), ("Total", true)]);
    let filas = libro
        .apuntes
        .iter()
        .map(|a| {
            let mut fila = vec![a.fecha.format("%d/%m/%Y").to_string(), a.numero_visible.clone()];
            if recibidas {
                let epigrafe = a.epigrafe.and_then(|e| epigrafes.get(e)).cloned().unwrap_or_default();
                let nombre = if a.deducible { a.tercero.clone() } else { format!("{} (no deducible)", a.tercero) };
                fila.extend([a.referencia_externa.clone(), a.nif.clone(), nombre, epigrafe]);
            } else {
                let tipo = match (a.rectificativa, a.tipo) {
                    (true, _) => "Rectificativa",
                    (false, TipoDocumento::Tique) => "Simplificada",
                    _ => "Factura",
                };
                fila.extend([tipo.to_string(), a.nif.clone(), a.tercero.clone()]);
            }
            let tipos: Vec<String> = a.grupos.iter().map(|g| csv::porcentaje(g.iva)).collect();
            fila.extend([i(a.base_imponible), tipos.join(" / "), i(a.cuota_iva), i(a.cuota_recargo), i(a.retencion), i(a.total)]);
            fila
        })
        .collect();
    let s = &libro.sumas;
    let mut totales = vec![format!("{} documentos", s.documentos), String::new()];
    totales.extend(std::iter::repeat_n(String::new(), if recibidas { 4 } else { 3 }));
    totales.extend([i(s.base_imponible), String::new(), i(s.cuota_iva), i(s.cuota_recargo), i(s.retencion), i(s.total)]);
    let desglose: Vec<String> =
        libro.por_tipo.iter().map(|t| format!("{}: base {} y cuota {}", pct(t.iva), i(t.base), i(t.cuota_iva))).collect();
    let mut subtitulo = format!("Periodo {}", libro.periodo.nombre());
    if !desglose.is_empty() {
        subtitulo.push_str(&format!(" · {}", desglose.join("; ")));
    }
    if recibidas && !libro.no_deducible.is_zero() {
        subtitulo.push_str(&format!(" · no deducible: {}", i(libro.no_deducible)));
    }
    Informe {
        titulo: format!("Libro registro de {}", libro.libro.nombre()),
        subtitulo,
        columnas: columnas(&definicion),
        filas,
        totales: Some(totales),
    }
}

/// Libro registro de bienes de inversión de un ejercicio.
pub fn libro_bienes(libro: &LibroBienes) -> Informe {
    let fecha = |f: chrono::NaiveDate| f.format("%d/%m/%Y").to_string();
    let filas = libro
        .filas
        .iter()
        .map(|f| {
            vec![
                f.descripcion.clone(),
                f.proveedor.clone(),
                fecha(f.fecha_adquisicion),
                fecha(f.inicio_uso),
                i(f.valor_adquisicion),
                pct(f.porcentaje_anual),
                i(f.amortizacion_ejercicio),
                i(f.amortizacion_acumulada),
                i(f.pendiente),
                f.fecha_baja.map(fecha).unwrap_or_default(),
            ]
        })
        .collect();
    let s = &libro.sumas;
    Informe {
        titulo: "Libro registro de bienes de inversión".into(),
        subtitulo: format!("Ejercicio {}", libro.ejercicio),
        columnas: columnas(&[
            ("Bien", false),
            ("Proveedor", false),
            ("Adquisición", false),
            ("Inicio de uso", false),
            ("Valor", true),
            ("% anual", true),
            ("Amort. ejercicio", true),
            ("Amort. acumulada", true),
            ("Pendiente", true),
            ("Baja", false),
        ]),
        filas,
        totales: Some(vec![
            format!("{} bienes", libro.filas.len()),
            String::new(),
            String::new(),
            String::new(),
            i(s.valor_adquisicion),
            String::new(),
            i(s.amortizacion_ejercicio),
            i(s.amortizacion_acumulada),
            i(s.pendiente),
            String::new(),
        ]),
    }
}

// ----- Resúmenes de modelos -----

/// Filas «casilla, concepto, importe».
struct Resumen(Vec<Vec<String>>);

impl Resumen {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn linea(&mut self, casilla: &str, concepto: impl Into<String>, importe: Decimal) -> &mut Self {
        self.0.push(vec![casilla.into(), concepto.into(), i(importe)]);
        self
    }

    fn base_cuota(&mut self, casillas: (&str, &str), concepto: &str, l: &BaseCuota) -> &mut Self {
        self.linea(casillas.0, format!("{concepto}: base imponible"), l.base).linea(casillas.1, format!("{concepto}: cuota"), l.cuota)
    }

    fn texto(&mut self, concepto: impl Into<String>) -> &mut Self {
        self.0.push(vec![String::new(), concepto.into(), String::new()]);
        self
    }

    fn informe(self, titulo: String, subtitulo: String) -> Informe {
        Informe { titulo, subtitulo, columnas: columnas(&[("Casilla", false), ("Concepto", false), ("Importe", true)]), filas: self.0, totales: None }
    }
}

fn avisos(r: &mut Resumen, avisos: &[String]) {
    for a in avisos {
        r.texto(format!("Aviso: {a}"));
    }
}

/// Modelo 303 (también el agregado anual).
pub fn modelo_303(m: &Modelo303) -> Informe {
    let mut r = Resumen::new();
    for l in &m.devengado {
        r.base_cuota(("", ""), &format!("IVA devengado al {}", pct(l.tipo)), l);
    }
    for l in &m.recargo_equivalencia {
        r.base_cuota(("", ""), &format!("Recargo de equivalencia al {}", pct(l.tipo)), l);
    }
    if !m.base_exenta.is_zero() {
        r.linea("", "Bases exentas o al 0 % (informativo)", m.base_exenta);
    }
    r.linea("27", "Total cuota devengada", m.total_devengado)
        .base_cuota(("28", "29"), "Deducible en operaciones interiores corrientes", &m.deducible_corrientes)
        .base_cuota(("30", "31"), "Deducible en bienes de inversión", &m.deducible_bienes_inversion)
        .linea("45", "Total a deducir", m.total_deducir)
        .linea("46", "Resultado del régimen general", m.diferencia)
        .linea("", "Cuotas a compensar de periodos anteriores", m.compensar_pendiente)
        .linea("", "Cuotas a compensar aplicadas en este periodo", m.compensar_aplicado)
        .linea("", "Resultado de la liquidación", m.resultado)
        .linea("", "A ingresar", m.a_ingresar)
        .linea("", "A devolver", m.a_devolver)
        .linea("", "A compensar en periodos siguientes", m.a_compensar);
    avisos(&mut r, &m.avisos);
    r.informe("Modelo 303 · IVA".into(), format!("Periodo {} · borrador para revisar", m.periodo.nombre()))
}

/// Modelo 130: pago fraccionado del IRPF (estimación directa).
pub fn modelo_130(m: &Modelo130) -> Informe {
    let mut r = Resumen::new();
    r.linea("01", "Ingresos computables (acumulado del año)", m.ingresos)
        .linea("02", "Gastos fiscalmente deducibles", m.gastos)
        .linea("", "    de facturas recibidas", m.gastos_facturas)
        .linea("", "    amortizaciones de bienes de inversión", m.amortizaciones)
        .linea("03", "Rendimiento neto", m.rendimiento)
        .linea("04", format!("{} del rendimiento", pct(m.porcentaje)), m.cuota)
        .linea("05", "Pagos fraccionados de trimestres anteriores", m.pagos_anteriores)
        .linea("06", "Retenciones e ingresos a cuenta", m.retenciones)
        .linea("07", "Resultado", m.resultado)
        .linea("", "A ingresar", m.a_ingresar);
    avisos(&mut r, &m.avisos);
    r.informe("Modelo 130 · IRPF, pago fraccionado".into(), format!("Periodo {} · borrador para revisar", m.periodo.nombre()))
}

/// Bloque de un tipo de renta (sin números de casilla: no se han contrastado los del 111/115).
fn bloque(r: &mut Resumen, concepto: &str, b: &BloqueRetenciones) {
    r.0.push(vec![String::new(), format!("{concepto}: nº de perceptores"), b.perceptores.to_string()]);
    r.linea("", format!("{concepto}: importe de las percepciones"), b.base).linea("", format!("{concepto}: retenciones"), b.retenciones);
}

fn perceptores(r: &mut Resumen, lista: &[Perceptor]) {
    if lista.is_empty() {
        return;
    }
    r.texto("Perceptores");
    for p in lista {
        r.linea(&p.clave, format!("{} · {} · base {}", p.nif, p.nombre, i(p.base)), p.retenciones);
    }
}

/// Modelo 111: retenciones del trabajo y de actividades económicas.
pub fn modelo_111(m: &Modelo111) -> Informe {
    let mut r = Resumen::new();
    bloque(&mut r, "Rendimientos del trabajo", &m.trabajo);
    bloque(&mut r, "Actividades económicas", &m.actividades);
    r.linea("", "Total retenciones", m.total_retenciones).linea("", "A ingresar", m.a_ingresar);
    perceptores(&mut r, &m.perceptores);
    r.informe("Modelo 111 · Retenciones del trabajo y profesionales".into(), format!("Periodo {} · borrador para revisar", m.periodo.nombre()))
}

/// Modelo 115: retenciones de alquileres de inmuebles urbanos.
pub fn modelo_115(m: &Modelo115) -> Informe {
    let mut r = Resumen::new();
    bloque(&mut r, "Arrendamientos", &m.arrendamientos);
    r.linea("", "A ingresar", m.a_ingresar);
    perceptores(&mut r, &m.perceptores);
    r.informe("Modelo 115 · Retenciones de alquileres".into(), format!("Periodo {} · borrador para revisar", m.periodo.nombre()))
}

/// Modelo 390: resumen anual del IVA.
pub fn modelo_390(m: &Modelo390) -> Informe {
    let a = &m.anual;
    let mut r = Resumen::new();
    for l in &a.devengado {
        r.base_cuota(("", ""), &format!("IVA devengado al {}", pct(l.tipo)), l);
    }
    for l in &a.recargo_equivalencia {
        r.base_cuota(("", ""), &format!("Recargo de equivalencia al {}", pct(l.tipo)), l);
    }
    r.linea("47", "Total cuotas de IVA y recargo de equivalencia", a.total_devengado)
        .base_cuota(("48", "49"), "Deducible en operaciones interiores corrientes", &a.deducible_corrientes)
        .base_cuota(("50", "51"), "Deducible en bienes de inversión", &a.deducible_bienes_inversion)
        .linea("64", "Suma de deducciones", a.total_deducir)
        .linea("65", "Resultado del régimen general", a.diferencia)
        .linea("85", "Compensación de cuotas del ejercicio anterior", a.compensar_aplicado)
        .linea("86", "Resultado de la liquidación anual", a.diferencia - a.compensar_aplicado);
    for t in &m.trimestres {
        let origen = if t.guardado { "guardado" } else { "calculado" };
        r.linea("", format!("Resultado del 303 de {} ({origen})", t.periodo.nombre()), t.resultado);
    }
    r.linea("", "Suma de los resultados trimestrales", m.suma_resultados).linea("108", "Volumen de operaciones", m.volumen_operaciones);
    avisos(&mut r, &a.avisos);
    r.informe("Modelo 390 · Resumen anual del IVA".into(), format!("Ejercicio {} · borrador para revisar", m.ejercicio))
}

/// Modelos 180 y 190: relación de perceptores.
pub fn resumen_retenciones(m: &ResumenAnualRetenciones) -> Informe {
    let titulo = if m.modelo == "180" {
        "Modelo 180 · Resumen anual de retenciones de alquileres"
    } else {
        "Modelo 190 · Resumen anual de retenciones del trabajo y profesionales"
    };
    let trimestres: Vec<String> = m.trimestres.iter().enumerate().map(|(n, t)| format!("{}T {}", n + 1, i(*t))).collect();
    let filas = m
        .perceptores
        .iter()
        .map(|p| vec![p.nif.clone(), p.nombre.clone(), p.clave.clone(), p.documentos.to_string(), i(p.base), i(p.retenciones)])
        .collect();
    Informe {
        titulo: titulo.into(),
        subtitulo: format!("Ejercicio {} · retenciones por trimestre: {}", m.ejercicio, trimestres.join(", ")),
        columnas: columnas(&[("NIF", false), ("Perceptor", false), ("Clave", false), ("Gastos", true), ("Base", true), ("Retenciones", true)]),
        filas,
        totales: Some(vec![
            format!("{} perceptores", m.total_perceptores),
            String::new(),
            String::new(),
            String::new(),
            i(m.total_base),
            i(m.total_retenciones),
        ]),
    }
}

/// Modelo 347: relación de declarados con su desglose trimestral.
pub fn modelo_347(m: &Modelo347) -> Informe {
    let filas = m
        .declarados
        .iter()
        .map(|t| {
            let mut fila = vec![t.nif.clone(), t.nombre.clone(), t.clave.clone()];
            fila.extend(t.trimestres.iter().map(|x| i(*x)));
            fila.push(i(t.importe));
            fila
        })
        .collect();
    Informe {
        titulo: "Modelo 347 · Operaciones con terceras personas".into(),
        subtitulo: format!(
            "Ejercicio {} · más de {} € · clientes (B) {} · proveedores (A) {}",
            m.ejercicio,
            i(m.umbral),
            i(m.total_clientes),
            i(m.total_proveedores)
        ),
        columnas: columnas(&[
            ("NIF", false),
            ("Nombre", false),
            ("Clave", false),
            ("1T", true),
            ("2T", true),
            ("3T", true),
            ("4T", true),
            ("Total", true),
        ]),
        filas,
        totales: Some(vec![
            format!("{} declarados", m.declarados.len()),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            i(m.total_clientes + m.total_proveedores),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::calculo::Condiciones;
    use crate::empresa::EPIGRAFES_POR_DEFECTO;
    use crate::fiscal::epigrafes::ClasificadorPorNombre;
    use crate::fiscal::iva::OpcionesIva;
    use crate::fiscal::periodo::{Periodo, PeriodoFiscal};
    use crate::fiscal::registro::apuntes;
    use crate::fiscal::registro::pruebas::*;

    fn t1() -> PeriodoFiscal {
        PeriodoFiscal::new(2026, Periodo::T1)
    }

    /// Todas las filas (y la de totales) tienen tantas celdas como columnas.
    fn cuadra(informe: &Informe) {
        for fila in informe.filas.iter().chain(informe.totales.iter()) {
            assert_eq!(fila.len(), informe.columnas.len(), "{}: {fila:?}", informe.titulo);
        }
    }

    #[test]
    fn libros_de_emitidas_y_recibidas() {
        let docs = [
            doc(1, TipoDocumento::Factura, fecha(1, 10), "75546719E", &[(1000, 21), (100, 10)], Condiciones::default()),
            doc(2, TipoDocumento::Tique, fecha(2, 10), "", &[(50, 21)], Condiciones::default()),
        ];
        let libro = LibroRegistro::new(Libro::Emitidas, t1(), apuntes(&docs));
        let informe = libro_registro(&libro, &[]);
        cuadra(&informe);
        assert_eq!(informe.titulo, "Libro registro de facturas emitidas");
        assert_eq!(informe.filas[0][5..], ["1.100,00", "21 / 10", "220,00", "0,00", "0,00", "1.320,00"]);
        assert_eq!(informe.filas[1][2], "Simplificada");
        assert_eq!(informe.totales.as_ref().unwrap()[0], "2 documentos");
        assert!(informe.subtitulo.contains("21 %: base 1.050,00 y cuota 220,50"), "{}", informe.subtitulo);

        let mut gasto = doc(3, TipoDocumento::Gasto, fecha(3, 1), "B12345674", &[(200, 21)], Condiciones::default());
        gasto.datos.epigrafe = Some(3);
        gasto.datos.deducible = false;
        let epigrafes: Vec<String> = EPIGRAFES_POR_DEFECTO.iter().map(ToString::to_string).collect();
        let recibidas = libro_registro(&LibroRegistro::new(Libro::Recibidas, t1(), apuntes(&[gasto])), &epigrafes);
        cuadra(&recibidas);
        assert_eq!(recibidas.filas[0][4], "Tercero B12345674 (no deducible)");
        assert_eq!(recibidas.filas[0][5], "Suministros");
        assert!(recibidas.subtitulo.contains("no deducible: 242,00"));
    }

    #[test]
    fn resumenes_de_los_modelos() {
        let docs = [
            doc(1, TipoDocumento::Factura, fecha(1, 10), "75546719E", &[(4000, 21)], Condiciones::default()),
            doc(2, TipoDocumento::Gasto, fecha(2, 10), "22222222J", &[(1000, 21)], Condiciones { retencion: dec!(15), ..Default::default() }),
        ];
        let todos = apuntes(&docs);
        let recibidas: Vec<_> = todos.iter().filter(|a| a.tipo == TipoDocumento::Gasto).cloned().collect();
        let epigrafes: Vec<String> = EPIGRAFES_POR_DEFECTO.iter().map(ToString::to_string).collect();

        let m111 = modelo_111(&Modelo111::new(t1(), &recibidas, &epigrafes, &ClasificadorPorNombre));
        cuadra(&m111);
        assert!(m111.filas.iter().any(|f| f == &["", "Rendimientos del trabajo: retenciones", "0,00"]));
        assert!(m111.filas.iter().any(|f| f[1] == "A ingresar" && f[2] == "150,00"));
        assert!(m111.filas.iter().any(|f| f[0] == "G" && f[1].contains("22222222J")));
        cuadra(&modelo_115(&Modelo115::new(t1(), &recibidas, &epigrafes, &ClasificadorPorNombre)));

        let m347 = modelo_347(&Modelo347::new(2026, &todos, &epigrafes, &ClasificadorPorNombre));
        cuadra(&m347);
        assert_eq!(m347.filas.len(), 1, "el gasto con retención no va al 347");
        assert_eq!(m347.filas[0][3], "4.840,00");

        let por_trimestre = [recibidas.clone(), vec![], vec![], vec![]];
        let m190 = resumen_retenciones(&ResumenAnualRetenciones::new(2026, false, &por_trimestre, &epigrafes, &ClasificadorPorNombre));
        cuadra(&m190);
        assert!(m190.titulo.starts_with("Modelo 190"));
        assert_eq!(m190.totales.as_ref().unwrap()[5], "150,00");
        assert!(m190.subtitulo.contains("1T 150,00"));
        let m180 = resumen_retenciones(&ResumenAnualRetenciones::new(2026, true, &por_trimestre, &epigrafes, &ClasificadorPorNombre));
        assert!(m180.titulo.starts_with("Modelo 180") && m180.filas.is_empty());
    }

    #[test]
    fn libro_de_bienes_y_modelo_130() {
        use crate::fiscal::bienes::{Bien, DatosBien};
        let bien = Bien { id: 1, datos: DatosBien::nuevo("Furgoneta", fecha(1, 1), dec!(10000), dec!(20)) };
        let informe = libro_bienes(&LibroBienes::new(2026, &[bien], false));
        cuadra(&informe);
        assert_eq!(informe.filas[0][..6], ["Furgoneta", "", "01/01/2026", "01/01/2026", "10.000,00", "20 %"]);
        assert_eq!(informe.totales.as_ref().unwrap()[6], "2.000,00");

        let emitidas = apuntes(&[doc(1, TipoDocumento::Factura, fecha(1, 10), "A", &[(1000, 21)], Condiciones::default())]);
        let vacio = std::collections::HashSet::new();
        let entrada = crate::fiscal::irpf::EntradaIrpf {
            periodo: t1(),
            emitidas: &emitidas,
            recibidas: &[],
            gastos_de_bienes: &vacio,
            amortizaciones: dec!(0),
            pagos_anteriores: dec!(0),
            iva_es_gasto: false,
        };
        let m130 = modelo_130(&crate::fiscal::irpf::calcular_130(&entrada, &Default::default()));
        cuadra(&m130);
        assert_eq!(m130.filas[0], ["01", "Ingresos computables (acumulado del año)", "1.000,00"]);
        assert!(m130.filas.iter().any(|f| f[0] == "07" && f[2] == "200,00"));
    }

    #[test]
    fn resumen_del_303_y_del_390() {
        let emitidas = apuntes(&[doc(1, TipoDocumento::Factura, fecha(1, 10), "A", &[(1000, 21)], Condiciones::default())]);
        let vacio = std::collections::HashSet::new();
        let entrada = crate::fiscal::iva::EntradaIva {
            periodo: t1(),
            emitidas: &emitidas,
            recibidas: &[],
            gastos_de_bienes: &vacio,
            bienes: &[],
            pendiente_anterior: dec!(0),
        };
        let m303 = crate::fiscal::iva::calcular_303(&entrada, &OpcionesIva::default());
        let informe = modelo_303(&m303);
        cuadra(&informe);
        assert_eq!(informe.filas[1], ["", "IVA devengado al 21 %: cuota", "210,00"]);
        assert!(informe.filas.iter().any(|f| f == &["46", "Resultado del régimen general", "210,00"]));
        let m390 = modelo_390(&Modelo390::new(m303, vec![]));
        cuadra(&m390);
        assert!(m390.filas.iter().any(|f| f[0] == "108" && f[2] == "1.000,00"));
    }
}
