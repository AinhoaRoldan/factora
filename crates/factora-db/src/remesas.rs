use factora_app::{DatosRemesa, ErrorRepositorio, Remesa, RepositorioRemesas};
use rusqlite::{OptionalExtension, Row, named_params};

use crate::{BaseDatos, conversion, decimal, error, json, texto_json};

const COLUMNAS: &str = "id, identificador, fecha, recibos, total, xml, deshecha";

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
                "INSERT INTO remesas (identificador, fecha, recibos, total, xml)
                 VALUES (:identificador, :fecha, :recibos, :total, :xml)",
                named_params! {
                    ":identificador": d.identificador,
                    ":fecha": d.fecha.to_string(),
                    ":recibos": texto_json(&d.recibos)?,
                    ":total": d.total.to_string(),
                    ":xml": d.xml,
                },
            )
            .map_err(error)?;
        Ok(Remesa { id: conexion.last_insert_rowid(), datos: d.clone(), deshecha: false })
    }

    fn marcar_remesa_deshecha(&self, id: i64) -> Result<(), ErrorRepositorio> {
        self.conexion().execute("UPDATE remesas SET deshecha = 1 WHERE id = ?1", [id]).map(|_| ()).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_app::ReciboRemesado;
    use factora_core::recibos::RefPlazo;
    use rust_decimal_macros::dec;

    use super::*;

    #[test]
    fn guarda_lista_y_deshace() {
        let base = BaseDatos::en_memoria().unwrap();
        let fecha = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
        let recibo = ReciboRemesado {
            plazo: RefPlazo { documento_id: 1, numero: 2 },
            numero: "2600001-2".into(),
            cliente_id: 1,
            cliente: "Ana".into(),
            vencimiento: fecha,
            fecha_cobro: fecha,
            importe: dec!(60.50),
        };
        let datos = |n: u32| DatosRemesa { identificador: format!("R-{n}"), fecha, recibos: vec![recibo.clone()], total: dec!(60.50), xml: "<x/>".into() };
        let primera = base.insertar_remesa(&datos(1)).unwrap();
        base.insertar_remesa(&datos(2)).unwrap();
        assert!(base.insertar_remesa(&datos(1)).is_err(), "identificador único");
        assert_eq!(base.listar_remesas().unwrap().iter().map(|r| r.datos.identificador.as_str()).collect::<Vec<_>>(), ["R-2", "R-1"]);
        base.marcar_remesa_deshecha(primera.id).unwrap();
        let leida = base.obtener_remesa(primera.id).unwrap().unwrap();
        assert_eq!(leida, Remesa { deshecha: true, ..primera });
        assert_eq!(base.obtener_remesa(99).unwrap(), None);
    }
}
