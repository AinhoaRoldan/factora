//! Cuentas bancarias y sus apuntes (menú Bancos de FactuCont).
//!
//! Diferencias intencionadas con FactuCont:
//! - Cada cuenta es un registro de la base de datos de la empresa (no un fichero por cuenta) con
//!   IBAN validado y un saldo inicial a una fecha, en lugar de registrar el saldo como apunte.
//! - Un apunte puede enlazar el documento cuyo cobro o pago refleja (opcional).
//! - Solo euros: los importes en pesetas se convierten al importar.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::dinero::redondear;
use crate::iban;
use crate::validacion::{ErroresValidacion, Validador, recortar};

/// Longitud máxima del concepto (campo `CONCEPTO C36` de FactuCont).
pub const LONGITUD_CONCEPTO: usize = 36;

/// Conceptos bancarios que FactuCont propone por omisión (Opciones → Listas).
pub const CONCEPTOS_POR_DEFECTO: [&str; 7] =
    ["Comisiones", "Cheque", "Ingreso efectivo", "Recibo", "Remesa cheques", "Tarjeta", "Transferencia"];

/// Datos editables de una cuenta bancaria o de caja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosCuenta {
    /// Nombre libre (entidad, número de cuenta, «Caja»…); único en la empresa.
    pub nombre: String,
    /// IBAN; vacío en cuentas de caja.
    pub iban: String,
    pub bic: String,
    /// Saldo de la cuenta al empezar a llevarla en Factora.
    pub saldo_inicial: Decimal,
    /// Fecha del saldo inicial; los apuntes no pueden ser anteriores.
    pub fecha_saldo_inicial: Option<NaiveDate>,
    /// Las cuentas inactivas no se ofrecen al registrar cobros (se conservan sus apuntes).
    pub activa: bool,
    pub notas: String,
}

impl Default for DatosCuenta {
    fn default() -> Self {
        Self {
            nombre: String::new(),
            iban: String::new(),
            bic: String::new(),
            saldo_inicial: Decimal::ZERO,
            fecha_saldo_inicial: None,
            activa: true,
            notas: String::new(),
        }
    }
}

impl DatosCuenta {
    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        recortar(&mut [&mut self.nombre, &mut self.iban, &mut self.bic, &mut self.notas]);
        self.bic = self.bic.to_uppercase();
        self.saldo_inicial = redondear(self.saldo_inicial);
        let mut v = Validador::default();
        v.obligatorio(&self.nombre, "nombre");
        v.exigir(self.nombre.chars().count() <= 60, "nombre", "como máximo 60 caracteres");
        if !self.iban.is_empty() {
            match iban::validar(&self.iban) {
                Ok(normalizado) => self.iban = normalizado,
                Err(e) => v.error("iban", e.to_string()),
            }
        }
        v.exigir(
            self.bic.is_empty() || ((8..=11).contains(&self.bic.len()) && self.bic.chars().all(|c| c.is_ascii_alphanumeric())),
            "bic",
            "debe tener 8 u 11 letras o números",
        );
        v.resultado(self)
    }
}

/// Cuenta guardada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Cuenta {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosCuenta,
}

/// Datos editables de un apunte (movimiento) de una cuenta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosApunte {
    pub fecha: NaiveDate,
    /// Texto libre; la lista de conceptos bancarios son solo sugerencias.
    #[serde(default)]
    pub concepto: String,
    /// Positivo = ingreso (haber del banco); negativo = cargo.
    pub importe: Decimal,
    /// Documento cuyo cobro o pago refleja el apunte.
    #[serde(default)]
    pub documento_id: Option<i64>,
    #[serde(default)]
    pub notas: String,
}

impl DatosApunte {
    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        recortar(&mut [&mut self.concepto, &mut self.notas]);
        self.importe = redondear(self.importe);
        let mut v = Validador::default();
        v.obligatorio(&self.concepto, "concepto");
        v.exigir(
            self.concepto.chars().count() <= LONGITUD_CONCEPTO,
            "concepto",
            "como máximo 36 caracteres",
        );
        v.exigir(!self.importe.is_zero(), "importe", "no puede ser cero");
        v.resultado(self)
    }
}

/// Apunte guardado. `id` crece con el orden de introducción, que desempata los del mismo día.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Apunte {
    pub id: i64,
    pub cuenta_id: i64,
    #[serde(flatten)]
    pub datos: DatosApunte,
}

/// Saldo de una cuenta a una fecha (incluye los apuntes de ese día).
pub fn saldo_a(cuenta: &DatosCuenta, apuntes: &[Apunte], fecha: NaiveDate) -> Decimal {
    let inicial = if cuenta.fecha_saldo_inicial.is_none_or(|f| f <= fecha) { cuenta.saldo_inicial } else { Decimal::ZERO };
    inicial + apuntes.iter().filter(|a| a.datos.fecha <= fecha).map(|a| a.datos.importe).sum::<Decimal>()
}

/// Línea de un extracto: el apunte y el saldo tras él.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LineaExtracto {
    #[serde(flatten)]
    pub apunte: Apunte,
    pub saldo: Decimal,
}

/// Movimientos de una cuenta entre dos fechas con saldo anterior, acumulado y final.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Extracto {
    pub cuenta: Cuenta,
    pub desde: Option<NaiveDate>,
    pub hasta: Option<NaiveDate>,
    /// Saldo al empezar el día `desde` (o el saldo inicial si no hay fecha inicial).
    pub saldo_anterior: Decimal,
    pub lineas: Vec<LineaExtracto>,
    pub ingresos: Decimal,
    pub cargos: Decimal,
    pub saldo_final: Decimal,
}

/// Extracto de la cuenta. `apuntes` puede venir en cualquier orden: se ordena por fecha y
/// orden de introducción.
pub fn extracto(cuenta: &Cuenta, apuntes: &[Apunte], desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Extracto {
    let mut ordenados: Vec<&Apunte> = apuntes.iter().collect();
    ordenados.sort_by_key(|a| (a.datos.fecha, a.id));
    // Los apuntes nunca son anteriores al saldo inicial: antes de esa fecha el saldo es el inicial.
    let saldo_anterior = match desde.and_then(|d| d.pred_opt()) {
        Some(vispera) if cuenta.datos.fecha_saldo_inicial.is_none_or(|f| f <= vispera) => {
            saldo_a(&cuenta.datos, apuntes, vispera)
        }
        _ => cuenta.datos.saldo_inicial,
    };
    let mut saldo = saldo_anterior;
    let (mut ingresos, mut cargos) = (Decimal::ZERO, Decimal::ZERO);
    let mut lineas = Vec::new();
    for a in ordenados {
        if desde.is_some_and(|d| a.datos.fecha < d) || hasta.is_some_and(|h| a.datos.fecha > h) {
            continue;
        }
        saldo += a.datos.importe;
        if a.datos.importe.is_sign_negative() {
            cargos -= a.datos.importe;
        } else {
            ingresos += a.datos.importe;
        }
        lineas.push(LineaExtracto { apunte: a.clone(), saldo });
    }
    Extracto {
        cuenta: cuenta.clone(),
        desde,
        hasta,
        saldo_anterior: redondear(saldo_anterior),
        lineas,
        ingresos: redondear(ingresos),
        cargos: redondear(cargos),
        saldo_final: redondear(saldo),
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    fn fecha(d: u32, m: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn apunte(id: i64, f: NaiveDate, importe: Decimal) -> Apunte {
        Apunte { id, cuenta_id: 1, datos: DatosApunte { fecha: f, concepto: "x".into(), importe, documento_id: None, notas: String::new() } }
    }

    fn cuenta() -> Cuenta {
        Cuenta {
            id: 1,
            datos: DatosCuenta { nombre: "Banco".into(), saldo_inicial: dec!(1000), fecha_saldo_inicial: Some(fecha(1, 1)), ..Default::default() },
        }
    }

    #[test]
    fn valida_cuenta_e_iban() {
        let c = DatosCuenta { nombre: " Caja ".into(), iban: "es91 2100 0418 4502 0005 1332".into(), bic: "caixesbbxxx".into(), ..Default::default() };
        let c = c.validar().unwrap();
        assert_eq!((c.nombre.as_str(), c.iban.as_str(), c.bic.as_str()), ("Caja", "ES9121000418450200051332", "CAIXESBBXXX"));
        let mal = DatosCuenta { iban: "ES9121000418450200051333".into(), bic: "X".into(), ..Default::default() };
        let campos: Vec<_> = mal.validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["nombre", "iban", "bic"]);
    }

    #[test]
    fn valida_apunte() {
        let a = DatosApunte { fecha: fecha(1, 2), concepto: " Recibo ".into(), importe: dec!(-10.005), documento_id: None, notas: String::new() };
        let a = a.validar().unwrap();
        assert_eq!((a.concepto.as_str(), a.importe), ("Recibo", dec!(-10.01)));
        let mal = DatosApunte { concepto: "x".repeat(37), importe: Decimal::ZERO, ..a };
        assert_eq!(mal.validar().unwrap_err().0.len(), 2);
    }

    #[test]
    fn saldo_a_una_fecha() {
        let c = cuenta();
        let apuntes = [apunte(1, fecha(5, 1), dec!(200)), apunte(2, fecha(10, 1), dec!(-50.25))];
        assert_eq!(saldo_a(&c.datos, &apuntes, NaiveDate::from_ymd_opt(2025, 12, 31).unwrap()), dec!(0));
        assert_eq!(saldo_a(&c.datos, &apuntes, fecha(1, 1)), dec!(1000));
        assert_eq!(saldo_a(&c.datos, &apuntes, fecha(5, 1)), dec!(1200));
        assert_eq!(saldo_a(&c.datos, &apuntes, fecha(10, 1)), dec!(1149.75));
    }

    #[test]
    fn extracto_con_saldo_anterior_y_acumulado() {
        let c = cuenta();
        // Desordenados: el 3 y el 2 son del mismo día y se ordenan por introducción.
        let apuntes = [
            apunte(3, fecha(10, 2), dec!(-30)),
            apunte(1, fecha(5, 1), dec!(200)),
            apunte(2, fecha(10, 2), dec!(100)),
            apunte(4, fecha(1, 3), dec!(5)),
        ];
        let e = extracto(&c, &apuntes, Some(fecha(1, 2)), Some(fecha(28, 2)));
        assert_eq!(e.saldo_anterior, dec!(1200));
        let lineas: Vec<_> = e.lineas.iter().map(|l| (l.apunte.id, l.saldo)).collect();
        assert_eq!(lineas, [(2, dec!(1300)), (3, dec!(1270))]);
        assert_eq!((e.ingresos, e.cargos, e.saldo_final), (dec!(100), dec!(30), dec!(1270)));

        let todo = extracto(&c, &apuntes, None, None);
        assert_eq!((todo.saldo_anterior, todo.lineas.len(), todo.saldo_final), (dec!(1000), 4, dec!(1275)));
    }
}
