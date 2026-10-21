use factora_app::{
    DatosDevolucion, DatosRemesa, Devolucion, ErrorRepositorio, Remesa, RepositorioDevoluciones, RepositorioRecibosManuales,
    RepositorioRemesas,
};
use factora_core::devoluciones::ClaseDevolucion;
use factora_core::recibos::{DatosReciboManual, ReciboManual};
use rusqlite::{OptionalExtension, Row, named_params};

use crate::{BaseDatos, conversion, decimal, error, json, texto_json};

const COLUMNAS: &str = "id, identificador, fecha, recibos, total, xml, deshecha, cuenta_id, apunte_id";

fn fecha_opcional(fila: &Row<'_>, columna: &str) -> rusqlite::Result<Option<chrono::NaiveDate>> {
    let texto: Option<String> = fila.get(columna)?;
    texto.map(|t| t.parse().map_err(|e| conversion(columna, e))).transpose()
}

fn desde_fila(fila: &Row<'_>) -> rusqlite::Result<Remesa> {
    let fecha: String = fila.get("fecha")?;
    Ok(Remesa {
        id: fila.get("id")?,
        datos: DatosRemesa {
            identificador: fila.get("identificador")?,
            fecha: fecha.parse().map_err(|e| conversion("fecha", e))?,
            recibos: json(fila, "recibos")?,
            total: decimal(fila, "total")?,
            xml: fila.get("xml")?,
            cuenta_id: fila.get("cuenta_id")?,
            apunte_id: fila.get("apunte_id")?,
        },
        deshecha: fila.get("deshecha")?,
    })
}

impl RepositorioRemesas for BaseDatos {
    fn listar_remesas(&self) -> Result<Vec<Remesa>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached(&format!("SELECT {COLUMNAS} FROM remesas ORDER BY id DESC")).map_err(error)?;
        let filas = consulta.query_map([], desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn obtener_remesa(&self, id: i64) -> Result<Option<Remesa>, ErrorRepositorio> {
        self.conexion()
            .query_row(&format!("SELECT {COLUMNAS} FROM remesas WHERE id = ?1"), [id], desde_fila)
            .optional()
            .map_err(error)
    }

    fn insertar_remesa(&self, d: &DatosRemesa) -> Result<Remesa, ErrorRepositorio> {
        let conexion = self.conexion();
        conexion
            .execute(
                "INSERT INTO remesas (identificador, fecha, recibos, total, xml, cuenta_id, apunte_id)
                 VALUES (:identificador, :fecha, :recibos, :total, :xml, :cuenta_id, :apunte_id)",
                named_params! {
                    ":identificador": d.identificador,
                    ":fecha": d.fecha.to_string(),
                    ":recibos": texto_json(&d.recibos)?,
                    ":total": d.total.to_string(),
                    ":xml": d.xml,
                    ":cuenta_id": d.cuenta_id,
                    ":apunte_id": d.apunte_id,
                },
            )
            .map_err(error)?;
        Ok(Remesa { id: conexion.last_insert_rowid(), datos: d.clone(), deshecha: false })
    }

    fn marcar_remesa_deshecha(&self, id: i64) -> Result<(), ErrorRepositorio> {
        self.conexion().execute("UPDATE remesas SET deshecha = 1 WHERE id = ?1", [id]).map(|_| ()).map_err(error)
    }
}

const COLUMNAS_MANUAL: &str =
    "id, cliente_id, fecha, vencimiento, importe, concepto, iban, bic, mandato_referencia, mandato_fecha, cobrado";

fn manual_desde_fila(fila: &Row<'_>) -> rusqlite::Result<ReciboManual> {
    Ok(ReciboManual {
        id: fila.get("id")?,
        datos: DatosReciboManual {
            cliente_id: fila.get("cliente_id")?,
            fecha: fecha_opcional(fila, "fecha")?,
            vencimiento: fecha_opcional(fila, "vencimiento")?,
            importe: decimal(fila, "importe")?,
            concepto: fila.get("concepto")?,
            iban: fila.get("iban")?,
            bic: fila.get("bic")?,
            mandato_referencia: fila.get("mandato_referencia")?,
            mandato_fecha: fecha_opcional(fila, "mandato_fecha")?,
        },
        cobrado: fila.get("cobrado")?,
    })
}

impl RepositorioRecibosManuales for BaseDatos {
    fn listar_recibos_manuales(&self) -> Result<Vec<ReciboManual>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta =
            conexion.prepare_cached(&format!("SELECT {COLUMNAS_MANUAL} FROM recibos_manuales ORDER BY id")).map_err(error)?;
        let filas = consulta.query_map([], manual_desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn obtener_recibo_manual(&self, id: i64) -> Result<Option<ReciboManual>, ErrorRepositorio> {
        self.conexion()
            .query_row(&format!("SELECT {COLUMNAS_MANUAL} FROM recibos_manuales WHERE id = ?1"), [id], manual_desde_fila)
            .optional()
            .map_err(error)
    }

    fn insertar_recibo_manual(&self, d: &DatosReciboManual) -> Result<ReciboManual, ErrorRepositorio> {
        let conexion = self.conexion();
        conexion
            .execute(
                "INSERT INTO recibos_manuales (cliente_id, fecha, vencimiento, importe, concepto, iban, bic, mandato_referencia, mandato_fecha)
                 VALUES (:cliente_id, :fecha, :vencimiento, :importe, :concepto, :iban, :bic, :mandato_referencia, :mandato_fecha)",
                named_params! {
                    ":cliente_id": d.cliente_id,
                    ":fecha": d.fecha.map(|f| f.to_string()),
                    ":vencimiento": d.vencimiento.map(|f| f.to_string()),
                    ":importe": d.importe.to_string(),
                    ":concepto": d.concepto,
                    ":iban": d.iban,
                    ":bic": d.bic,
                    ":mandato_referencia": d.mandato_referencia,
                    ":mandato_fecha": d.mandato_fecha.map(|f| f.to_string()),
                },
            )
            .map_err(error)?;
        Ok(ReciboManual { id: conexion.last_insert_rowid(), datos: d.clone(), cobrado: false })
    }

    fn actualizar_recibo_manual(&self, r: &ReciboManual) -> Result<(), ErrorRepositorio> {
        let d = &r.datos;
        self.conexion()
            .execute(
                "UPDATE recibos_manuales SET cliente_id = :cliente_id, fecha = :fecha, vencimiento = :vencimiento,
                     importe = :importe, concepto = :concepto, iban = :iban, bic = :bic,
                     mandato_referencia = :mandato_referencia, mandato_fecha = :mandato_fecha, cobrado = :cobrado
                 WHERE id = :id",
                named_params! {
                    ":id": r.id,
                    ":cliente_id": d.cliente_id,
                    ":fecha": d.fecha.map(|f| f.to_string()),
                    ":vencimiento": d.vencimiento.map(|f| f.to_string()),
                    ":importe": d.importe.to_string(),
                    ":concepto": d.concepto,
                    ":iban": d.iban,
                    ":bic": d.bic,
                    ":mandato_referencia": d.mandato_referencia,
                    ":mandato_fecha": d.mandato_fecha.map(|f| f.to_string()),
                    ":cobrado": r.cobrado,
                },
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_recibo_manual(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM recibos_manuales WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

const COLUMNAS_DEVOLUCION: &str = "id, remesa_id, recibo, fecha, motivo, clase, fichero, apunte_id";

fn clase_texto(clase: ClaseDevolucion) -> &'static str {
    match clase {
        ClaseDevolucion::Rechazo => "rechazo",
        ClaseDevolucion::Devolucion => "devolucion",
    }
}

fn devolucion_desde_fila(fila: &Row<'_>) -> rusqlite::Result<Devolucion> {
    let fecha: String = fila.get("fecha")?;
    let clase: String = fila.get("clase")?;
    Ok(Devolucion {
        id: fila.get("id")?,
        datos: DatosDevolucion {
            remesa_id: fila.get("remesa_id")?,
            recibo: json(fila, "recibo")?,
            fecha: fecha.parse().map_err(|e| conversion("fecha", e))?,
            motivo: fila.get("motivo")?,
            clase: if clase == "rechazo" { ClaseDevolucion::Rechazo } else { ClaseDevolucion::Devolucion },
            fichero: fila.get("fichero")?,
            apunte_id: fila.get("apunte_id")?,
        },
    })
}

impl RepositorioDevoluciones for BaseDatos {
    fn listar_devoluciones(&self) -> Result<Vec<Devolucion>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta =
            conexion.prepare_cached(&format!("SELECT {COLUMNAS_DEVOLUCION} FROM devoluciones ORDER BY id DESC")).map_err(error)?;
        let filas = consulta.query_map([], devolucion_desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn insertar_devolucion(&self, d: &DatosDevolucion) -> Result<Devolucion, ErrorRepositorio> {
        let conexion = self.conexion();
        conexion
            .execute(
                "INSERT INTO devoluciones (remesa_id, numero, recibo, fecha, motivo, clase, fichero, apunte_id)
                 VALUES (:remesa_id, :numero, :recibo, :fecha, :motivo, :clase, :fichero, :apunte_id)",
                named_params! {
                    ":remesa_id": d.remesa_id,
                    ":numero": d.recibo.numero,
                    ":recibo": texto_json(&d.recibo)?,
                    ":fecha": d.fecha.to_string(),
                    ":motivo": d.motivo,
                    ":clase": clase_texto(d.clase),
                    ":fichero": d.fichero,
                    ":apunte_id": d.apunte_id,
                },
            )
            .map_err(error)?;
        Ok(Devolucion { id: conexion.last_insert_rowid(), datos: d.clone() })
    }

    fn borrar_devolucion(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM devoluciones WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_app::ReciboRemesado;
    use factora_core::recibos::{RefPlazo, RefRecibo};
    use rust_decimal_macros::dec;

    use super::*;

    fn fecha(dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 10, dia).unwrap()
    }

    fn recibo(plazo: RefRecibo, numero: &str) -> ReciboRemesado {
        ReciboRemesado {
            plazo,
            numero: numero.into(),
            cliente_id: 1,
            cliente: "Ana".into(),
            vencimiento: fecha(20),
            fecha_cobro: fecha(20),
            importe: dec!(60.50),
        }
    }

    fn datos(n: u32) -> DatosRemesa {
        let recibos = vec![recibo(RefRecibo::Plazo(RefPlazo { documento_id: 1, numero: 2 }), "2600001-2"), recibo(RefRecibo::Manual { recibo_manual: 1 }, "RM00001")];
        DatosRemesa {
            identificador: format!("R-{n}"),
            fecha: fecha(20),
            recibos,
            total: dec!(121.00),
            xml: "<x/>".into(),
            cuenta_id: (n == 2).then_some(3),
            apunte_id: (n == 2).then_some(7),
        }
    }

    #[test]
    fn guarda_lista_y_deshace() {
        let base = BaseDatos::en_memoria().unwrap();
        let primera = base.insertar_remesa(&datos(1)).unwrap();
        let segunda = base.insertar_remesa(&datos(2)).unwrap();
        assert!(base.insertar_remesa(&datos(1)).is_err(), "identificador único");
        assert_eq!(base.listar_remesas().unwrap().iter().map(|r| r.datos.identificador.as_str()).collect::<Vec<_>>(), ["R-2", "R-1"]);
        base.marcar_remesa_deshecha(primera.id).unwrap();
        let leida = base.obtener_remesa(primera.id).unwrap().unwrap();
        assert_eq!(leida, Remesa { deshecha: true, ..primera });
        assert_eq!(base.obtener_remesa(segunda.id).unwrap().unwrap(), segunda, "con cuenta y apunte");
        assert_eq!(base.obtener_remesa(99).unwrap(), None);
    }

    #[test]
    fn remesas_de_antes_se_leen_con_plazos() {
        let base = BaseDatos::en_memoria().unwrap();
        // JSON tal como lo guardaba la versión anterior (solo plazos de documentos).
        base.conexion()
            .execute(
                r#"INSERT INTO remesas (identificador, fecha, recibos, total, xml) VALUES ('V', '2026-10-20',
                   '[{"plazo":{"documento_id":4,"numero":1},"numero":"2600004-1","cliente_id":1,"cliente":"Ana","vencimiento":"2026-11-20","fecha_cobro":"2026-11-20","importe":"10.00"}]',
                   '10.00', '<x/>')"#,
                [],
            )
            .unwrap();
        let r = &base.listar_remesas().unwrap()[0];
        assert_eq!(r.datos.recibos[0].plazo, RefRecibo::Plazo(RefPlazo { documento_id: 4, numero: 1 }));
        assert_eq!((r.datos.cuenta_id, r.datos.apunte_id), (None, None));
    }

    #[test]
    fn recibos_manuales() {
        let base = BaseDatos::en_memoria().unwrap();
        let d = DatosReciboManual {
            cliente_id: 1,
            fecha: Some(fecha(20)),
            vencimiento: Some(fecha(31)),
            importe: dec!(25.00),
            concepto: "Cuota".into(),
            iban: "ES9121000418450200051332".into(),
            bic: String::new(),
            mandato_referencia: "M-1".into(),
            mandato_fecha: Some(fecha(1)),
        };
        let r = base.insertar_recibo_manual(&d).unwrap();
        let sin_fechas = base.insertar_recibo_manual(&DatosReciboManual { fecha: None, mandato_fecha: None, ..d.clone() }).unwrap();
        assert_eq!(base.listar_recibos_manuales().unwrap(), [r.clone(), sin_fechas.clone()]);
        let cambiado = ReciboManual { cobrado: true, datos: DatosReciboManual { concepto: "Otra".into(), ..d }, ..r };
        base.actualizar_recibo_manual(&cambiado).unwrap();
        assert_eq!(base.obtener_recibo_manual(cambiado.id).unwrap(), Some(cambiado.clone()));
        assert!(base.borrar_recibo_manual(cambiado.id).unwrap());
        assert!(!base.borrar_recibo_manual(cambiado.id).unwrap());
        assert_eq!(base.obtener_recibo_manual(cambiado.id).unwrap(), None);
    }

    #[test]
    fn devoluciones() {
        let base = BaseDatos::en_memoria().unwrap();
        let remesa = base.insertar_remesa(&datos(1)).unwrap();
        let d = |i: usize, clase| DatosDevolucion {
            remesa_id: remesa.id,
            recibo: remesa.datos.recibos[i].clone(),
            fecha: fecha(24),
            motivo: "AM04".into(),
            clase,
            fichero: "DA1".into(),
            apunte_id: Some(5),
        };
        let primera = base.insertar_devolucion(&d(0, ClaseDevolucion::Devolucion)).unwrap();
        assert!(base.insertar_devolucion(&d(0, ClaseDevolucion::Devolucion)).is_err(), "una por recibo y remesa");
        let segunda = base.insertar_devolucion(&DatosDevolucion { apunte_id: None, ..d(1, ClaseDevolucion::Rechazo) }).unwrap();
        assert_eq!(base.listar_devoluciones().unwrap(), [segunda, primera.clone()]);
        assert!(base.borrar_devolucion(primera.id).unwrap());
        assert_eq!(base.listar_devoluciones().unwrap().len(), 1);
    }
}
