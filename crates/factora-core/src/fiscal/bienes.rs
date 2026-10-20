//! Bienes de inversión: amortización lineal, libro de bienes y su IVA soportado.
//!
//! Reglas (ver `docs/spec/05-gastos-y-bienes.md` §3 y `07-fiscal.md`):
//! - Amortización lineal: cuota anual = valor × % anual; el % se da directamente (1–100) o como
//!   años de vida útil (% = 100 / años).
//! - **Prorrata por días** (diferencia intencionada: la ayuda de FactuCont no dice si es por días
//!   o por meses): la amortización se devenga a diario, `valor × % / 100 / días del año` por cada
//!   día de uso, desde el inicio de uso hasta la baja (ambos incluidos). Un año completo da
//!   exactamente la cuota anual. Cada cuota se redondea a céntimos y nunca supera lo pendiente.
//! - Baja: la amortización se detiene en la fecha de baja; variación patrimonial =
//!   importe de venta − valor neto contable (valor − amortización acumulada).
//! - IVA: si el bien está vinculado a un gasto, su IVA es el de ese gasto (que pasa a la línea de
//!   bienes de inversión del 303 y deja de computar como gasto corriente en el 130, porque se
//!   deduce vía amortización). Sin gasto vinculado, cuota = valor × IVA %, imputada al periodo de
//!   la fecha de adquisición.

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::csv::{self, Csv};
use crate::dinero::{porcentaje, redondear};
use crate::validacion::{ErroresValidacion, Validador, recortar};

/// Límite de seguridad del cuadro (el 1 % mínimo da 100 años).
const MAX_ANIOS: i32 = 101;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosBien {
    pub descripcion: String,
    /// Fecha de la factura de compra (imputa el IVA).
    pub fecha_adquisicion: NaiveDate,
    /// Inicio de uso (comienzo de la amortización); por defecto, la de adquisición.
    #[serde(default)]
    pub fecha_inicio_uso: Option<NaiveDate>,
    /// Valor de adquisición (base imponible más gastos de puesta en funcionamiento).
    pub valor_adquisicion: Decimal,
    /// IVA soportado en %.
    #[serde(default)]
    pub iva: Decimal,
    /// % de amortización anual (1–100). Si es cero se calcula con `anios`.
    #[serde(default)]
    pub porcentaje_anual: Decimal,
    /// Años de vida útil (alternativa al %).
    #[serde(default)]
    pub anios: Option<u32>,
    #[serde(default)]
    pub proveedor: String,
    /// Número de la factura de compra.
    #[serde(default)]
    pub referencia_factura: String,
    /// Gasto (factura recibida) de origen.
    #[serde(default)]
    pub gasto_id: Option<i64>,
    #[serde(default)]
    pub fecha_baja: Option<NaiveDate>,
    /// Precio de venta si la baja es por venta.
    #[serde(default)]
    pub importe_venta: Decimal,
    #[serde(default)]
    pub motivo_baja: String,
    #[serde(default)]
    pub notas: String,
}

impl DatosBien {
    pub fn nuevo(descripcion: &str, fecha: NaiveDate, valor: Decimal, porcentaje_anual: Decimal) -> Self {
        Self {
            descripcion: descripcion.into(),
            fecha_adquisicion: fecha,
            fecha_inicio_uso: None,
            valor_adquisicion: valor,
            iva: Decimal::ZERO,
            porcentaje_anual,
            anios: None,
            proveedor: String::new(),
            referencia_factura: String::new(),
            gasto_id: None,
            fecha_baja: None,
            importe_venta: Decimal::ZERO,
            motivo_baja: String::new(),
            notas: String::new(),
        }
    }

    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        recortar(&mut [&mut self.descripcion, &mut self.proveedor, &mut self.referencia_factura, &mut self.motivo_baja]);
        let mut v = Validador::default();
        v.obligatorio(&self.descripcion, "descripcion");
        v.exigir(self.valor_adquisicion > Decimal::ZERO, "valor_adquisicion", "debe ser mayor que cero");
        v.exigir((Decimal::ZERO..Decimal::ONE_HUNDRED).contains(&self.iva), "iva", "debe estar entre 0 y 100");
        match self.anios {
            Some(0) => v.error("anios", "debe ser al menos 1"),
            Some(n) if self.porcentaje_anual.is_zero() => {
                self.porcentaje_anual = (Decimal::ONE_HUNDRED / Decimal::from(n)).round_dp(4).normalize()
            }
            _ => {}
        }
        v.exigir(
            (Decimal::ONE..=Decimal::ONE_HUNDRED).contains(&self.porcentaje_anual),
            "porcentaje_anual",
            "indica un % anual entre 1 y 100 o los años de vida útil (como mucho 100)",
        );
        v.exigir(
            self.fecha_inicio_uso.is_none_or(|f| f >= self.fecha_adquisicion),
            "fecha_inicio_uso",
            "no puede ser anterior a la adquisición",
        );
        v.exigir(self.fecha_baja.is_none_or(|f| f >= self.inicio()), "fecha_baja", "no puede ser anterior al inicio de uso");
        v.exigir(self.importe_venta >= Decimal::ZERO, "importe_venta", "no puede ser negativo");
        v.exigir(self.fecha_baja.is_some() || self.importe_venta.is_zero(), "importe_venta", "solo con fecha de baja");
        v.resultado(self)
    }

    /// Comienzo de la amortización.
    pub fn inicio(&self) -> NaiveDate {
        self.fecha_inicio_uso.unwrap_or(self.fecha_adquisicion)
    }

    /// Cuota de IVA soportado propia del bien (sin gasto vinculado).
    pub fn cuota_iva(&self) -> Decimal {
        redondear(porcentaje(self.valor_adquisicion, self.iva))
    }

    /// Cuota anual teórica (año completo).
    pub fn cuota_anual(&self) -> Decimal {
        redondear(porcentaje(self.valor_adquisicion, self.porcentaje_anual))
    }

    /// Días de uso dentro de `[desde, hasta]` (ambos incluidos).
    fn dias_uso(&self, desde: NaiveDate, hasta: NaiveDate) -> i64 {
        let desde = desde.max(self.inicio());
        let hasta = self.fecha_baja.map_or(hasta, |b| hasta.min(b));
        if hasta < desde { 0 } else { (hasta - desde).num_days() + 1 }
    }

    /// Amortización de los días de uso de `[desde, hasta]`, que deben caer en el mismo año,
    /// limitada a lo pendiente tras `acumulada`.
    fn cuota_entre(&self, desde: NaiveDate, hasta: NaiveDate, acumulada: Decimal) -> Decimal {
        let dias = self.dias_uso(desde, hasta);
        let dias_anio = if NaiveDate::from_ymd_opt(desde.year(), 2, 29).is_some() { 366 } else { 365 };
        let teorica = redondear(porcentaje(self.valor_adquisicion, self.porcentaje_anual) * Decimal::from(dias) / Decimal::from(dias_anio));
        teorica.min(self.valor_adquisicion - acumulada).max(Decimal::ZERO)
    }

    /// Cuadro de amortización completo, año a año.
    pub fn cuadro(&self) -> Vec<FilaAmortizacion> {
        let mut filas = Vec::new();
        let mut acumulada = Decimal::ZERO;
        let primero = self.inicio().year();
        for ejercicio in primero..primero + MAX_ANIOS {
            if acumulada >= self.valor_adquisicion || self.fecha_baja.is_some_and(|b| b.year() < ejercicio) {
                break;
            }
            let (desde, hasta) = limites_anio(ejercicio);
            let cuota = self.cuota_entre(desde, hasta, acumulada);
            acumulada += cuota;
            filas.push(FilaAmortizacion {
                ejercicio,
                dias: self.dias_uso(desde, hasta),
                cuota,
                acumulada,
                pendiente: self.valor_adquisicion - acumulada,
            });
        }
        filas
    }

    /// Amortización acumulada hasta el 31 de diciembre del ejercicio anterior a `ejercicio`.
    fn acumulada_antes_de(&self, ejercicio: i32) -> Decimal {
        self.cuadro().into_iter().filter(|f| f.ejercicio < ejercicio).map(|f| f.cuota).sum()
    }

    /// Amortización entre `desde` y `hasta` del mismo ejercicio (p. ej. del 1 de enero al fin
    /// del trimestre, para el modelo 130).
    pub fn amortizacion_entre(&self, desde: NaiveDate, hasta: NaiveDate) -> Decimal {
        self.cuota_entre(desde, hasta, self.acumulada_antes_de(desde.year()))
    }

    /// Valor neto contable a la baja y variación patrimonial (venta − valor neto).
    pub fn variacion_patrimonial(&self) -> Option<Decimal> {
        let baja = self.fecha_baja?;
        let amortizado = self.cuadro().into_iter().filter(|f| f.ejercicio <= baja.year()).map(|f| f.cuota).sum::<Decimal>();
        Some(self.importe_venta - (self.valor_adquisicion - amortizado))
    }
}

fn limites_anio(ejercicio: i32) -> (NaiveDate, NaiveDate) {
    (NaiveDate::from_ymd_opt(ejercicio, 1, 1).expect("fecha"), NaiveDate::from_ymd_opt(ejercicio, 12, 31).expect("fecha"))
}

/// Bien guardado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Bien {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosBien,
}

/// Un año del cuadro de amortización.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FilaAmortizacion {
    pub ejercicio: i32,
    /// Días de uso en el año.
    pub dias: i64,
    pub cuota: Decimal,
    pub acumulada: Decimal,
    pub pendiente: Decimal,
}

/// Cuadro de amortización de un bien.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CuadroAmortizacion {
    pub bien: Bien,
    pub porcentaje_anual: Decimal,
    pub cuota_anual: Decimal,
    pub filas: Vec<FilaAmortizacion>,
    pub variacion_patrimonial: Option<Decimal>,
}

impl CuadroAmortizacion {
    pub fn de(bien: Bien) -> Self {
        Self {
            porcentaje_anual: bien.datos.porcentaje_anual,
            cuota_anual: bien.datos.cuota_anual(),
            filas: bien.datos.cuadro(),
            variacion_patrimonial: bien.datos.variacion_patrimonial(),
            bien,
        }
    }
}

/// Línea del libro de bienes de inversión de un ejercicio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FilaLibroBienes {
    pub id: i64,
    pub descripcion: String,
    pub referencia_factura: String,
    pub proveedor: String,
    pub fecha_adquisicion: NaiveDate,
    pub inicio_uso: NaiveDate,
    pub valor_adquisicion: Decimal,
    pub iva: Decimal,
    pub cuota_iva: Decimal,
    pub porcentaje_anual: Decimal,
    /// Amortización acumulada al empezar el ejercicio.
    pub amortizacion_anterior: Decimal,
    pub amortizacion_ejercicio: Decimal,
    pub amortizacion_acumulada: Decimal,
    /// Valor neto contable al cierre (o a la baja).
    pub pendiente: Decimal,
    pub fecha_baja: Option<NaiveDate>,
    pub importe_venta: Decimal,
    pub variacion_patrimonial: Option<Decimal>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SumasLibroBienes {
    pub valor_adquisicion: Decimal,
    pub amortizacion_ejercicio: Decimal,
    pub amortizacion_acumulada: Decimal,
    pub pendiente: Decimal,
}

/// Libro de bienes de inversión de un ejercicio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LibroBienes {
    pub ejercicio: i32,
    /// Solo bienes con amortización en el ejercicio (no es el libro oficial).
    pub solo_amortizaciones: bool,
    pub filas: Vec<FilaLibroBienes>,
    pub sumas: SumasLibroBienes,
}

impl LibroBienes {
    /// Bienes en uso en algún momento del ejercicio (o dados de baja en él).
    pub fn new(ejercicio: i32, bienes: &[Bien], solo_amortizaciones: bool) -> Self {
        let (inicio, fin) = limites_anio(ejercicio);
        let mut filas: Vec<FilaLibroBienes> = bienes
            .iter()
            .filter(|b| b.datos.inicio() <= fin && b.datos.fecha_baja.is_none_or(|f| f >= inicio))
            .map(|b| {
                let d = &b.datos;
                let cuadro = d.cuadro();
                let anterior: Decimal = cuadro.iter().filter(|f| f.ejercicio < ejercicio).map(|f| f.cuota).sum();
                let del_ejercicio = cuadro.iter().find(|f| f.ejercicio == ejercicio).map_or(Decimal::ZERO, |f| f.cuota);
                let acumulada = anterior + del_ejercicio;
                FilaLibroBienes {
                    id: b.id,
                    descripcion: d.descripcion.clone(),
                    referencia_factura: d.referencia_factura.clone(),
                    proveedor: d.proveedor.clone(),
                    fecha_adquisicion: d.fecha_adquisicion,
                    inicio_uso: d.inicio(),
                    valor_adquisicion: d.valor_adquisicion,
                    iva: d.iva,
                    cuota_iva: d.cuota_iva(),
                    porcentaje_anual: d.porcentaje_anual,
                    amortizacion_anterior: anterior,
                    amortizacion_ejercicio: del_ejercicio,
                    amortizacion_acumulada: acumulada,
                    pendiente: d.valor_adquisicion - acumulada,
                    fecha_baja: d.fecha_baja,
                    importe_venta: d.importe_venta,
                    variacion_patrimonial: d.fecha_baja.filter(|f| f.year() == ejercicio).and(d.variacion_patrimonial()),
                }
            })
            .filter(|f| !solo_amortizaciones || !f.amortizacion_ejercicio.is_zero())
            .collect();
        filas.sort_by(|a, b| (a.inicio_uso, a.id).cmp(&(b.inicio_uso, b.id)));
        let sumas = filas.iter().fold(SumasLibroBienes::default(), |mut s, f| {
            s.valor_adquisicion += f.valor_adquisicion;
            s.amortizacion_ejercicio += f.amortizacion_ejercicio;
            s.amortizacion_acumulada += f.amortizacion_acumulada;
            s.pendiente += f.pendiente;
            s
        });
        Self { ejercicio, solo_amortizaciones, filas, sumas }
    }

    pub fn csv(&self) -> Csv {
        let mut fichero = Csv::new([
            "Descripción",
            "Factura",
            "Proveedor",
            "Fecha adquisición",
            "Inicio de uso",
            "Valor de adquisición",
            "Tipo IVA",
            "Cuota IVA",
            "% amortización",
            "Amortización anterior",
            "Amortización del ejercicio",
            "Amortización acumulada",
            "Valor pendiente",
            "Fecha de baja",
            "Importe de venta",
            "Variación patrimonial",
        ]);
        for f in &self.filas {
            fichero.fila(vec![
                f.descripcion.clone(),
                f.referencia_factura.clone(),
                f.proveedor.clone(),
                csv::fecha(f.fecha_adquisicion),
                csv::fecha(f.inicio_uso),
                csv::importe(f.valor_adquisicion),
                csv::porcentaje(f.iva),
                csv::importe(f.cuota_iva),
                csv::porcentaje(f.porcentaje_anual),
                csv::importe(f.amortizacion_anterior),
                csv::importe(f.amortizacion_ejercicio),
                csv::importe(f.amortizacion_acumulada),
                csv::importe(f.pendiente),
                csv::fecha_opcional(f.fecha_baja),
                if f.fecha_baja.is_some() { csv::importe(f.importe_venta) } else { String::new() },
                f.variacion_patrimonial.map(csv::importe).unwrap_or_default(),
            ]);
        }
        fichero
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    fn f(a: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap()
    }

    fn ordenador() -> DatosBien {
        // 1.200 € al 25 %, en uso desde el 1 de julio de 2025 (184 días de 365 el primer año).
        DatosBien { iva: dec!(21), ..DatosBien::nuevo("Ordenador", f(2025, 7, 1), dec!(1200), dec!(25)) }
    }

    #[test]
    fn cuadro_con_primer_anio_prorrateado_por_dias() {
        let cuadro = ordenador().validar().unwrap().cuadro();
        let resumen: Vec<_> = cuadro.iter().map(|c| (c.ejercicio, c.dias, c.cuota, c.pendiente)).collect();
        // 300 × 184 / 365 = 151,23; luego 300 por año; el último completa lo pendiente.
        assert_eq!(
            resumen,
            [
                (2025, 184, dec!(151.23), dec!(1048.77)),
                (2026, 365, dec!(300.00), dec!(748.77)),
                (2027, 365, dec!(300.00), dec!(448.77)),
                (2028, 366, dec!(300.00), dec!(148.77)),
                (2029, 365, dec!(148.77), dec!(0.00)),
            ]
        );
    }

    #[test]
    fn porcentaje_desde_anios_y_validaciones() {
        let d = DatosBien { anios: Some(3), ..DatosBien::nuevo("Furgoneta", f(2026, 1, 1), dec!(900), dec!(0)) }.validar().unwrap();
        assert_eq!(d.porcentaje_anual, dec!(33.3333));
        assert_eq!(d.cuadro()[0].cuota, dec!(300.00));
        let campos: Vec<_> = DatosBien::nuevo(" ", f(2026, 1, 1), dec!(0), dec!(0.5)).validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["descripcion", "valor_adquisicion", "porcentaje_anual"]);
        let baja_antes = DatosBien { fecha_baja: Some(f(2025, 1, 1)), ..ordenador() };
        assert!(baja_antes.validar().is_err());
    }

    #[test]
    fn amortizacion_acumulada_del_trimestre_y_cuota_de_iva() {
        let d = ordenador();
        // 1T 2026: 90 días × 300 / 365 = 73,97.
        assert_eq!(d.amortizacion_entre(f(2026, 1, 1), f(2026, 3, 31)), dec!(73.97));
        assert_eq!(d.amortizacion_entre(f(2025, 1, 1), f(2025, 9, 30)), dec!(75.62));
        assert_eq!(d.cuota_iva(), dec!(252.00));
    }

    #[test]
    fn baja_con_venta_detiene_la_amortizacion() {
        let d = DatosBien { fecha_baja: Some(f(2026, 6, 30)), importe_venta: dec!(800), ..ordenador() }.validar().unwrap();
        let cuadro = d.cuadro();
        assert_eq!(cuadro.len(), 2);
        // 181 días de 2026: 300 × 181 / 365 = 148,77.
        assert_eq!((cuadro[1].dias, cuadro[1].cuota), (181, dec!(148.77)));
        // Valor neto: 1200 − 151,23 − 148,77 = 900 → minusvalía de 100.
        assert_eq!(d.variacion_patrimonial(), Some(dec!(-100.00)));
    }

    #[test]
    fn libro_del_ejercicio() {
        let bienes = vec![
            Bien { id: 1, datos: ordenador() },
            Bien { id: 2, datos: DatosBien::nuevo("Mesa", f(2027, 2, 1), dec!(500), dec!(10)) },
            Bien { id: 3, datos: DatosBien { fecha_baja: Some(f(2025, 12, 31)), ..DatosBien::nuevo("Viejo", f(2020, 1, 1), dec!(100), dec!(10)) } },
        ];
        let libro = LibroBienes::new(2026, &bienes, false);
        assert_eq!(libro.filas.len(), 1);
        let fila = &libro.filas[0];
        assert_eq!((fila.amortizacion_anterior, fila.amortizacion_ejercicio, fila.pendiente), (dec!(151.23), dec!(300.00), dec!(748.77)));
        assert_eq!(libro.sumas.amortizacion_ejercicio, dec!(300.00));
        let texto = libro.csv().a_texto();
        assert!(texto.contains("Ordenador;;;01/07/2025;01/07/2025;1200,00;21;252,00;25;151,23;300,00;451,23;748,77;;;"));
    }
}
