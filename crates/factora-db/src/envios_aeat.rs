use chrono::DateTime;
use factora_app::{ErrorRepositorio, RegistroParaEnviar, RepositorioEnviosAeat};
use factora_core::envio_aeat::{EntornoAeat, EnvioAeat, EstadoEnvio, EstadoRegistroAeat, SituacionRegistro};
use factora_core::verifactu_xml::DatosEnvio;
use rusqlite::{Row, named_params};

use crate::documentos::texto_enum;
use crate::verifactu::registro_desde_fila;
use crate::{BaseDatos, conversion, error};

fn enumerado<T: serde::de::DeserializeOwned>(texto: String, columna: &str) -> rusqlite::Result<T> {
    serde_json::from_value(serde_json::Value::String(texto)).map_err(|e| conversion(columna, e))
}

fn envio_desde_fila(f: &Row<'_>) -> rusqlite::Result<EnvioAeat> {
    let fecha_hora: String = f.get("fecha_hora")?;
    let estado: Option<String> = f.get("estado")?;
    Ok(EnvioAeat {
        id: f.get("id")?,
        entorno: enumerado(f.get("entorno")?, "entorno")?,
        fecha_hora: DateTime::parse_from_rfc3339(&fecha_hora).map_err(|e| conversion("fecha_hora", e))?,
        registros: f.get("registros")?,
        estado: estado.map(|e| enumerado::<EstadoEnvio>(e, "estado")).transpose()?,
        csv: f.get("csv")?,
        tiempo_espera: f.get("tiempo_espera")?,
        error: f.get("error")?,
    })
}

fn situacion_desde_fila(f: &Row<'_>) -> rusqlite::Result<SituacionRegistro> {
    Ok(SituacionRegistro {
        registro_id: f.get("registro_id")?,
        entorno: enumerado(f.get("entorno")?, "entorno")?,
        envio_id: f.get("envio_id")?,
        estado: enumerado::<EstadoRegistroAeat>(f.get("estado")?, "estado")?,
        codigo_error: f.get("codigo_error")?,
        descripcion_error: f.get("descripcion_error")?,
    })
}

impl RepositorioEnviosAeat for BaseDatos {
    fn pendientes(&self, entorno: EntornoAeat, limite: usize) -> Result<Vec<RegistroParaEnviar>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached(
                "SELECT r.*, r.datos_envio AS datos FROM registros_facturacion r
                 WHERE NOT EXISTS (SELECT 1 FROM situacion_registros_aeat s WHERE s.registro_id = r.id AND s.entorno = ?1)
                 ORDER BY r.id LIMIT ?2",
            )
            .map_err(error)?;
        let filas = consulta
            .query_map(rusqlite::params![texto_enum(&entorno), limite as i64], |f| {
                let datos: Option<String> = f.get("datos")?;
                let datos = datos
                    .map(|d| serde_json::from_str::<DatosEnvio>(&d).map_err(|e| conversion("datos_envio", e)))
                    .transpose()?;
                Ok(RegistroParaEnviar { registro: registro_desde_fila(f)?, datos })
            })
            .map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn anotar_envio(&self, envio: &mut EnvioAeat, situaciones: &mut [SituacionRegistro]) -> Result<(), ErrorRepositorio> {
        let mut conexion = self.conexion();
        let tx = conexion.transaction().map_err(error)?;
        tx.execute(
            "INSERT INTO envios_aeat (entorno, fecha_hora, registros, estado, csv, tiempo_espera, error)
             VALUES (:entorno, :fecha_hora, :registros, :estado, :csv, :espera, :error)",
            named_params! {
                ":entorno": texto_enum(&envio.entorno), ":fecha_hora": envio.fecha_hora.to_rfc3339(),
                ":registros": envio.registros, ":estado": envio.estado.map(|e| texto_enum(&e)), ":csv": envio.csv,
                ":espera": envio.tiempo_espera, ":error": envio.error,
            },
        )
        .map_err(error)?;
        envio.id = tx.last_insert_rowid();
        for s in situaciones.iter_mut() {
            s.envio_id = envio.id;
            tx.execute(
                "INSERT INTO situacion_registros_aeat (registro_id, entorno, envio_id, estado, codigo_error, descripcion_error)
                 VALUES (:registro, :entorno, :envio, :estado, :codigo, :descripcion)
                 ON CONFLICT (registro_id, entorno) DO UPDATE SET envio_id = :envio, estado = :estado,
                    codigo_error = :codigo, descripcion_error = :descripcion",
                named_params! {
                    ":registro": s.registro_id, ":entorno": texto_enum(&s.entorno), ":envio": s.envio_id,
                    ":estado": texto_enum(&s.estado), ":codigo": s.codigo_error, ":descripcion": s.descripcion_error,
                },
            )
            .map_err(error)?;
        }
        tx.commit().map_err(error)
    }

    fn ultimo_envio(&self, entorno: EntornoAeat) -> Result<Option<EnvioAeat>, ErrorRepositorio> {
        Ok(self.envios(entorno, 1)?.into_iter().next())
    }

    fn envios(&self, entorno: EntornoAeat, limite: usize) -> Result<Vec<EnvioAeat>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached("SELECT * FROM envios_aeat WHERE entorno = ?1 ORDER BY id DESC LIMIT ?2")
            .map_err(error)?;
        let filas = consulta.query_map(rusqlite::params![texto_enum(&entorno), limite as i64], envio_desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn situaciones(&self, entorno: EntornoAeat) -> Result<Vec<SituacionRegistro>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached("SELECT * FROM situacion_registros_aeat WHERE entorno = ?1 ORDER BY registro_id")
            .map_err(error)?;
        let filas = consulta.query_map([texto_enum(&entorno)], situacion_desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_app::RepositorioVerifactu;
    use factora_core::envio_aeat::EstadoRegistroAeat;
    use factora_core::verifactu::{RegistroFacturacion, TipoFactura, TipoRegistro};
    use factora_core::verifactu_xml::IdFactura;
    use rust_decimal::Decimal;

    use super::*;

    fn registro(n: i64, anterior: &str) -> RegistroFacturacion {
        let mut r = RegistroFacturacion {
            id: 0,
            documento_id: n,
            tipo: TipoRegistro::Alta,
            nif_emisor: "12345671F".into(),
            num_serie: format!("260000{n}"),
            fecha_expedicion: NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
            tipo_factura: Some(TipoFactura::F1),
            cuota_total: Decimal::new(2100, 2),
            importe_total: Decimal::new(12100, 2),
            huella_anterior: anterior.into(),
            huella: String::new(),
            fecha_hora: DateTime::parse_from_rfc3339("2026-10-20T12:00:00+02:00").unwrap(),
        };
        r.huella = factora_core::verifactu::huella(&r);
        r
    }

    #[test]
    fn guarda_datos_envios_y_situaciones_por_entorno() {
        let base = BaseDatos::en_memoria().unwrap();
        let datos = DatosEnvio { anterior: Some(IdFactura { nif: "12345671F".into(), num_serie: "X".into(), fecha: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() }), alta: None, anulacion: Default::default() };
        let mut r1 = registro(1, "");
        base.anadir_registro(&mut r1, &datos).unwrap();
        let mut r2 = registro(2, &r1.huella);
        base.anadir_registro(&mut r2, &DatosEnvio::default()).unwrap();

        let pendientes = base.pendientes(EntornoAeat::Pruebas, 10).unwrap();
        assert_eq!(pendientes.iter().map(|p| p.registro.id).collect::<Vec<_>>(), [r1.id, r2.id]);
        assert_eq!(pendientes[0].datos.as_ref(), Some(&datos));

        let hora = DateTime::parse_from_rfc3339("2026-10-22T12:00:00+02:00").unwrap();
        let mut envio = EnvioAeat { id: 0, entorno: EntornoAeat::Pruebas, fecha_hora: hora, registros: 1, estado: Some(EstadoEnvio::Correcto), csv: Some("CSV".into()), tiempo_espera: 60, error: None };
        let mut situaciones = [SituacionRegistro { registro_id: r1.id, entorno: EntornoAeat::Pruebas, envio_id: 0, estado: EstadoRegistroAeat::AceptadoConErrores, codigo_error: Some(1100), descripcion_error: Some("x".into()) }];
        base.anotar_envio(&mut envio, &mut situaciones).unwrap();
        assert_eq!((envio.id, situaciones[0].envio_id), (1, 1));

        assert_eq!(base.pendientes(EntornoAeat::Pruebas, 10).unwrap().len(), 1);
        assert_eq!(base.pendientes(EntornoAeat::Produccion, 10).unwrap().len(), 2, "cada entorno tiene su situación");
        assert_eq!(base.ultimo_envio(EntornoAeat::Pruebas).unwrap(), Some(envio));
        assert_eq!(base.ultimo_envio(EntornoAeat::Produccion).unwrap(), None);
        assert_eq!(base.situaciones(EntornoAeat::Pruebas).unwrap(), situaciones);

        // Un segundo envío que repite el registro actualiza su situación.
        let mut otro = EnvioAeat { id: 0, fecha_hora: hora, error: Some("fallo".into()), estado: None, csv: None, ..base.ultimo_envio(EntornoAeat::Pruebas).unwrap().unwrap() };
        situaciones[0].estado = EstadoRegistroAeat::Correcto;
        base.anotar_envio(&mut otro, &mut situaciones).unwrap();
        assert_eq!(base.situaciones(EntornoAeat::Pruebas).unwrap()[0].envio_id, 2);
        assert_eq!(base.envios(EntornoAeat::Pruebas, 10).unwrap().len(), 2);
    }
}
