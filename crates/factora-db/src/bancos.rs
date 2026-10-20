use chrono::NaiveDate;
use factora_app::{ErrorRepositorio, RepositorioBancos};
use factora_core::banco::{Apunte, Cuenta, DatosApunte, DatosCuenta};
use rusqlite::{OptionalExtension, Row, named_params, params};

use crate::{BaseDatos, conversion, decimal, error};

fn fecha(fila: &Row<'_>, columna: &str) -> rusqlite::Result<NaiveDate> {
    let texto: String = fila.get(columna)?;
    texto.parse().map_err(|e| conversion(columna, e))
}

fn cuenta(fila: &Row<'_>) -> rusqlite::Result<Cuenta> {
    let fecha_inicial: Option<String> = fila.get("fecha_saldo_inicial")?;
    Ok(Cuenta {
        id: fila.get("id")?,
        datos: DatosCuenta {
            nombre: fila.get("nombre")?,
            iban: fila.get("iban")?,
            bic: fila.get("bic")?,
            saldo_inicial: decimal(fila, "saldo_inicial")?,
            fecha_saldo_inicial: fecha_inicial.map(|f| f.parse().map_err(|e| conversion("fecha_saldo_inicial", e))).transpose()?,
            activa: fila.get("activa")?,
            notas: fila.get("notas")?,
        },
    })
}

fn apunte(fila: &Row<'_>) -> rusqlite::Result<Apunte> {
    Ok(Apunte {
        id: fila.get("id")?,
        cuenta_id: fila.get("cuenta_id")?,
        datos: DatosApunte {
            fecha: fecha(fila, "fecha")?,
            concepto: fila.get("concepto")?,
            importe: decimal(fila, "importe")?,
            documento_id: fila.get("documento_id")?,
            notas: fila.get("notas")?,
        },
    })
}

impl RepositorioBancos for BaseDatos {
    fn listar_cuentas(&self) -> Result<Vec<Cuenta>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT * FROM cuentas_bancarias ORDER BY nombre").map_err(error)?;
        consulta.query_map([], cuenta).and_then(Iterator::collect).map_err(error)
    }

    fn obtener_cuenta(&self, id: i64) -> Result<Option<Cuenta>, ErrorRepositorio> {
        self.conexion().query_row("SELECT * FROM cuentas_bancarias WHERE id = ?1", [id], cuenta).optional().map_err(error)
    }

    fn cuenta_por_nombre(&self, nombre: &str) -> Result<Option<Cuenta>, ErrorRepositorio> {
        self.conexion()
            .query_row("SELECT * FROM cuentas_bancarias WHERE nombre = ?1", [nombre], cuenta)
            .optional()
            .map_err(error)
    }

    fn insertar_cuenta(&self, d: &DatosCuenta) -> Result<Cuenta, ErrorRepositorio> {
        let conexion = self.conexion();
        conexion
            .execute(
                "INSERT INTO cuentas_bancarias (nombre, iban, bic, saldo_inicial, fecha_saldo_inicial, activa, notas)
                 VALUES (:nombre, :iban, :bic, :saldo, :fecha, :activa, :notas)",
                named_params! {
                    ":nombre": d.nombre, ":iban": d.iban, ":bic": d.bic, ":saldo": d.saldo_inicial.to_string(),
                    ":fecha": d.fecha_saldo_inicial.map(|f| f.to_string()), ":activa": d.activa, ":notas": d.notas,
                },
            )
            .map_err(error)?;
        Ok(Cuenta { id: conexion.last_insert_rowid(), datos: d.clone() })
    }

    fn actualizar_cuenta(&self, c: &Cuenta) -> Result<(), ErrorRepositorio> {
        let d = &c.datos;
        self.conexion()
            .execute(
                "UPDATE cuentas_bancarias SET nombre = :nombre, iban = :iban, bic = :bic, saldo_inicial = :saldo,
                    fecha_saldo_inicial = :fecha, activa = :activa, notas = :notas WHERE id = :id",
                named_params! {
                    ":id": c.id, ":nombre": d.nombre, ":iban": d.iban, ":bic": d.bic, ":saldo": d.saldo_inicial.to_string(),
                    ":fecha": d.fecha_saldo_inicial.map(|f| f.to_string()), ":activa": d.activa, ":notas": d.notas,
                },
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_cuenta(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM cuentas_bancarias WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }

    fn apuntes(&self, cuenta_id: i64, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Vec<Apunte>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached(
                "SELECT * FROM apuntes WHERE cuenta_id = ?1 AND (?2 IS NULL OR fecha >= ?2) AND (?3 IS NULL OR fecha <= ?3)
                 ORDER BY fecha, id",
            )
            .map_err(error)?;
        consulta
            .query_map(params![cuenta_id, desde.map(|f| f.to_string()), hasta.map(|f| f.to_string())], apunte)
            .and_then(Iterator::collect)
            .map_err(error)
    }

    fn obtener_apunte(&self, id: i64) -> Result<Option<Apunte>, ErrorRepositorio> {
        self.conexion().query_row("SELECT * FROM apuntes WHERE id = ?1", [id], apunte).optional().map_err(error)
    }

    fn insertar_apunte(&self, cuenta_id: i64, d: &DatosApunte) -> Result<Apunte, ErrorRepositorio> {
        let conexion = self.conexion();
        conexion
            .execute(
                "INSERT INTO apuntes (cuenta_id, fecha, concepto, importe, documento_id, notas)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![cuenta_id, d.fecha.to_string(), d.concepto, d.importe.to_string(), d.documento_id, d.notas],
            )
            .map_err(error)?;
        Ok(Apunte { id: conexion.last_insert_rowid(), cuenta_id, datos: d.clone() })
    }

    fn actualizar_apunte(&self, a: &Apunte) -> Result<(), ErrorRepositorio> {
        let d = &a.datos;
        self.conexion()
            .execute(
                "UPDATE apuntes SET fecha = ?2, concepto = ?3, importe = ?4, documento_id = ?5, notas = ?6 WHERE id = ?1",
                params![a.id, d.fecha.to_string(), d.concepto, d.importe.to_string(), d.documento_id, d.notas],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_apunte(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM apuntes WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    fn dia(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, d).unwrap()
    }

    #[test]
    fn cuentas_y_apuntes_ida_y_vuelta() {
        let base = BaseDatos::en_memoria().unwrap();
        let datos = DatosCuenta {
            nombre: "Caixa".into(),
            iban: "ES9121000418450200051332".into(),
            saldo_inicial: dec!(1500.25),
            fecha_saldo_inicial: Some(dia(1)),
            ..Default::default()
        };
        let mut c = base.insertar_cuenta(&datos).unwrap();
        assert_eq!(base.obtener_cuenta(c.id).unwrap(), Some(c.clone()));
        assert_eq!(base.cuenta_por_nombre("CAIXA").unwrap().map(|c| c.id), Some(c.id), "sin distinguir mayúsculas");
        assert!(base.insertar_cuenta(&datos).is_err(), "nombre único");
        c.datos.activa = false;
        base.actualizar_cuenta(&c).unwrap();
        assert_eq!(base.listar_cuentas().unwrap(), [c.clone()]);

        let apunte = |d, importe| DatosApunte { fecha: dia(d), concepto: "Recibo".into(), importe, documento_id: None, notas: String::new() };
        let segundo = base.insertar_apunte(c.id, &apunte(5, dec!(-20))).unwrap();
        base.insertar_apunte(c.id, &apunte(5, dec!(10))).unwrap();
        base.insertar_apunte(c.id, &apunte(2, dec!(1))).unwrap();
        let orden: Vec<_> = base.apuntes(c.id, None, None).unwrap().iter().map(|a| a.datos.importe).collect();
        assert_eq!(orden, [dec!(1), dec!(-20), dec!(10)]);
        assert_eq!(base.apuntes(c.id, Some(dia(3)), Some(dia(5))).unwrap().len(), 2);
        assert_eq!(base.apuntes(c.id, None, Some(dia(4))).unwrap().len(), 1);

        let cambiado = Apunte { datos: apunte(6, dec!(-21.5)), ..segundo };
        base.actualizar_apunte(&cambiado).unwrap();
        assert_eq!(base.obtener_apunte(cambiado.id).unwrap(), Some(cambiado.clone()));
        assert!(base.borrar_apunte(cambiado.id).unwrap());
        assert!(!base.borrar_apunte(cambiado.id).unwrap());
        assert!(base.borrar_cuenta(c.id).unwrap());
        assert!(base.apuntes(c.id, None, None).unwrap().is_empty(), "los apuntes se borran con la cuenta");
    }
}
