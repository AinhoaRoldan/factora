use chrono::{DateTime, NaiveDate};
use factora_app::{ErrorRepositorio, RepositorioVerifactu};
use factora_core::verifactu::{EstadoAeatFiltro, FiltroRegistros, PaginaRegistros, RegistroFacturacion, TipoFactura, TipoRegistro};
use factora_core::verifactu_xml::DatosEnvio;
use rusqlite::{OptionalExtension, Row, named_params};

use crate::documentos::texto_enum;
use crate::{BaseDatos, conversion, decimal, error};

pub(crate) fn registro_desde_fila(f: &Row<'_>) -> rusqlite::Result<RegistroFacturacion> {
    let tipo: String = f.get("tipo")?;
    let tipo_factura: Option<String> = f.get("tipo_factura")?;
    let fecha: String = f.get("fecha_expedicion")?;
    let fecha_hora: String = f.get("fecha_hora")?;
    Ok(RegistroFacturacion {
        id: f.get("id")?,
        documento_id: f.get("documento_id")?,
        tipo: serde_json::from_value(serde_json::Value::String(tipo)).map_err(|e| conversion("tipo", e))?,
        nif_emisor: f.get("nif_emisor")?,
        num_serie: f.get("num_serie")?,
        fecha_expedicion: fecha.parse::<NaiveDate>().map_err(|e| conversion("fecha_expedicion", e))?,
        tipo_factura: tipo_factura
            .map(|t| serde_json::from_value::<TipoFactura>(serde_json::Value::String(t)).map_err(|e| conversion("tipo_factura", e)))
            .transpose()?,
        cuota_total: decimal(f, "cuota_total")?,
        importe_total: decimal(f, "importe_total")?,
        huella_anterior: f.get("huella_anterior")?,
        huella: f.get("huella")?,
        fecha_hora: DateTime::parse_from_rfc3339(&fecha_hora).map_err(|e| conversion("fecha_hora", e))?,
    })
}

/// Último registro de la cadena, leído con la conexión (o transacción) dada.
pub(crate) fn ultimo_registro_en(conexion: &rusqlite::Connection) -> Result<Option<RegistroFacturacion>, ErrorRepositorio> {
    conexion
        .query_row("SELECT * FROM registros_facturacion ORDER BY id DESC LIMIT 1", [], registro_desde_fila)
        .optional()
        .map_err(error)
}

/// Añade un registro con la conexión (o transacción) dada y le pone su id.
pub(crate) fn anadir_registro_en(
    conexion: &rusqlite::Connection,
    r: &mut RegistroFacturacion,
    datos: &DatosEnvio,
) -> Result<(), ErrorRepositorio> {
    let datos_envio = serde_json::to_string(datos).map_err(|e| ErrorRepositorio(e.to_string()))?;
    {
        conexion
            .execute(
                "INSERT INTO registros_facturacion (documento_id, tipo, nif_emisor, num_serie, fecha_expedicion,
                    tipo_factura, cuota_total, importe_total, huella_anterior, huella, fecha_hora, datos_envio)
                 VALUES (:documento_id, :tipo, :nif, :num_serie, :fecha, :tipo_factura, :cuota, :importe,
                    :huella_anterior, :huella, :fecha_hora, :datos_envio)",
                named_params! {
                    ":documento_id": r.documento_id, ":tipo": texto_enum(&r.tipo), ":nif": r.nif_emisor,
                    ":num_serie": r.num_serie, ":fecha": r.fecha_expedicion.to_string(),
                    ":tipo_factura": r.tipo_factura.map(|t| texto_enum(&t)), ":cuota": r.cuota_total.to_string(),
                    ":importe": r.importe_total.to_string(), ":huella_anterior": r.huella_anterior,
                    ":huella": r.huella, ":fecha_hora": r.fecha_hora.to_rfc3339(), ":datos_envio": datos_envio,
                },
            )
            .map_err(error)?;
        r.id = conexion.last_insert_rowid();
        Ok(())
    }
}

impl RepositorioVerifactu for BaseDatos {
    fn ultimo_registro(&self) -> Result<Option<RegistroFacturacion>, ErrorRepositorio> {
        ultimo_registro_en(&self.conexion())
    }

    fn anadir_registro(&self, r: &mut RegistroFacturacion, datos: &DatosEnvio) -> Result<(), ErrorRepositorio> {
        anadir_registro_en(&self.conexion(), r, datos)
    }

    fn registros(&self, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Vec<RegistroFacturacion>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached(
                "SELECT * FROM registros_facturacion
                 WHERE (?1 IS NULL OR fecha_expedicion >= ?1) AND (?2 IS NULL OR fecha_expedicion <= ?2)
                 ORDER BY id",
            )
            .map_err(error)?;
        let filas = consulta
            .query_map([desde.map(|d| d.to_string()), hasta.map(|h| h.to_string())], registro_desde_fila)
            .map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn buscar_registros(&self, filtro: &FiltroRegistros) -> Result<PaginaRegistros, ErrorRepositorio> {
        let conexion = self.conexion();
        let estado = filtro.estado.map(|e| match e {
            EstadoAeatFiltro::Pendiente => "pendiente",
            EstadoAeatFiltro::Aceptado => "correcto",
            EstadoAeatFiltro::ConErrores => "aceptado_con_errores",
            EstadoAeatFiltro::Rechazado => "incorrecto",
        });
        // Misma definición que `FiltroRegistros::coincide`; `instr` evita los comodines de LIKE.
        const DONDE: &str = "FROM registros_facturacion r
             LEFT JOIN situacion_registros_aeat s ON s.registro_id = r.id AND s.entorno = :entorno
             WHERE (:desde IS NULL OR r.fecha_expedicion >= :desde) AND (:hasta IS NULL OR r.fecha_expedicion <= :hasta)
               AND (:estado IS NULL OR COALESCE(s.estado, 'pendiente') = :estado)
               AND (:texto IS NULL OR instr(lower(r.num_serie), lower(:texto)) > 0 OR instr(r.importe_total, :importe) > 0)";
        let entorno = texto_enum(&filtro.entorno);
        let desde = filtro.desde.map(|d| d.to_string());
        let hasta = filtro.hasta.map(|h| h.to_string());
        let texto = filtro.texto_limpio();
        let importe = filtro.texto_importe();
        let total: i64 = conexion
            .query_row(
                &format!("SELECT COUNT(*) {DONDE}"),
                named_params! { ":entorno": entorno, ":desde": desde, ":hasta": hasta, ":estado": estado, ":texto": texto, ":importe": importe },
                |f| f.get(0),
            )
            .map_err(error)?;
        let mut consulta = conexion
            .prepare_cached(&format!("SELECT r.* {DONDE} ORDER BY r.id DESC LIMIT :limite OFFSET :desplazamiento"))
            .map_err(error)?;
        let registros: Vec<RegistroFacturacion> = consulta
            .query_map(
                named_params! {
                    ":entorno": entorno, ":desde": desde, ":hasta": hasta, ":estado": estado, ":texto": texto, ":importe": importe,
                    ":limite": filtro.limite_efectivo() as i64, ":desplazamiento": filtro.desplazamiento as i64,
                },
                registro_desde_fila,
            )
            .map_err(error)?
            .collect::<Result<_, _>>()
            .map_err(error)?;
        // Situación (en el entorno del filtro) de los registros de la página, para pintarla sin otra consulta.
        let ids = registros.iter().map(|r| r.id.to_string()).collect::<Vec<_>>().join(",");
        let mut consulta = conexion
            .prepare(&format!("SELECT * FROM situacion_registros_aeat WHERE entorno = ?1 AND registro_id IN ({ids})"))
            .map_err(error)?;
        let situaciones = consulta
            .query_map([&entorno], crate::envios_aeat::situacion_desde_fila)
            .map_err(error)?
            .collect::<Result<_, _>>()
            .map_err(error)?;
        Ok(PaginaRegistros { total: total as usize, registros, situaciones })
    }

    fn datos_envio(&self, registro_id: i64) -> Result<Option<DatosEnvio>, ErrorRepositorio> {
        let texto: Option<Option<String>> = self
            .conexion()
            .query_row("SELECT datos_envio FROM registros_facturacion WHERE id = ?1", [registro_id], |f| f.get(0))
            .optional()
            .map_err(error)?;
        texto
            .flatten()
            .map(|t| serde_json::from_str(&t).map_err(|e| ErrorRepositorio(e.to_string())))
            .transpose()
    }

    fn anadir_registro_encadenado(
        &self,
        generador: &dyn Fn(Option<&RegistroFacturacion>) -> (RegistroFacturacion, DatosEnvio),
    ) -> Result<RegistroFacturacion, ErrorRepositorio> {
        let mut conexion = self.conexion();
        let tx = conexion.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(error)?;
        let anterior = ultimo_registro_en(&tx)?;
        let (mut registro, datos) = generador(anterior.as_ref());
        anadir_registro_en(&tx, &mut registro, &datos)?;
        tx.commit().map_err(error)?;
        Ok(registro)
    }

    fn registro_alta(&self, documento_id: i64) -> Result<Option<RegistroFacturacion>, ErrorRepositorio> {
        self.conexion()
            .query_row(
                "SELECT * FROM registros_facturacion WHERE documento_id = ?1 AND tipo = ?2 ORDER BY id LIMIT 1",
                rusqlite::params![documento_id, texto_enum(&TipoRegistro::Alta)],
                registro_desde_fila,
            )
            .optional()
            .map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::*;

    fn registro(documento_id: i64, anterior: &str) -> RegistroFacturacion {
        let mut r = RegistroFacturacion {
            id: 0,
            documento_id,
            tipo: TipoRegistro::Alta,
            nif_emisor: "12345671F".into(),
            num_serie: format!("260000{documento_id}"),
            fecha_expedicion: NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
            tipo_factura: Some(TipoFactura::F1),
            cuota_total: Decimal::new(2100, 2),
            importe_total: Decimal::new(12100, 2),
            huella_anterior: anterior.into(),
            huella: String::new(),
            fecha_hora: DateTime::parse_from_rfc3339("2026-10-20T12:00:00+01:00").unwrap(),
        };
        r.huella = factora_core::verifactu::huella(&r);
        r
    }

    #[test]
    fn cadena_de_solo_adicion() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut r1 = registro(1, "");
        base.anadir_registro(&mut r1, &DatosEnvio::default()).unwrap();
        let mut r2 = registro(2, &r1.huella);
        base.anadir_registro(&mut r2, &DatosEnvio::default()).unwrap();
        assert_eq!(base.ultimo_registro().unwrap(), Some(r2.clone()));
        assert_eq!(base.registros(None, None).unwrap(), [r1.clone(), r2]);
        assert_eq!(base.registro_alta(1).unwrap(), Some(r1));
        assert!(factora_core::verifactu::verificar(&base.registros(None, None).unwrap()).is_empty());

        let conexion = base.conexion();
        assert!(conexion.execute("UPDATE registros_facturacion SET importe_total = '1'", []).is_err());
        assert!(conexion.execute("DELETE FROM registros_facturacion", []).is_err());
    }
}
