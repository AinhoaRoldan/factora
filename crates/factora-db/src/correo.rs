use chrono::DateTime;
use factora_app::{ErrorRepositorio, RepositorioCorreo};
use factora_core::correo::{Adjunto, ConfiguracionCorreo, DatosMensaje, EstadoMensaje, Mensaje, PlantillaCorreo};
use factora_core::documento::TipoDocumento;
use rusqlite::{Connection, OptionalExtension, Row, named_params, params};

use crate::documentos::texto_enum;
use crate::{BaseDatos, conversion, error, json, texto_json};

fn cabecera(f: &Row<'_>) -> rusqlite::Result<Mensaje> {
    let estado: String = f.get("estado")?;
    let creado: String = f.get("creado")?;
    let enviado: Option<String> = f.get("enviado")?;
    Ok(Mensaje {
        id: f.get("id")?,
        datos: DatosMensaje { para: json(f, "para")?, cc: json(f, "cc")?, asunto: f.get("asunto")?, cuerpo: f.get("cuerpo")? },
        adjuntos: Vec::new(),
        estado: serde_json::from_value(serde_json::Value::String(estado)).map_err(|e| conversion("estado", e))?,
        error: f.get("error")?,
        documento_id: f.get("documento_id")?,
        creado: DateTime::parse_from_rfc3339(&creado).map_err(|e| conversion("creado", e))?,
        enviado: enviado.map(|e| DateTime::parse_from_rfc3339(&e).map_err(|e| conversion("enviado", e))).transpose()?,
    })
}

fn adjuntos(conexion: &Connection, id: i64, con_contenido: bool) -> rusqlite::Result<Vec<Adjunto>> {
    let mut consulta = conexion.prepare_cached(
        "SELECT nombre, tipo_mime, contenido, length(contenido) AS tamano FROM adjuntos WHERE mensaje_id = ?1 ORDER BY orden",
    )?;
    let filas = consulta.query_map([id], |f| {
        Ok(Adjunto {
            nombre: f.get("nombre")?,
            tipo_mime: f.get("tipo_mime")?,
            contenido: if con_contenido { f.get("contenido")? } else { Vec::new() },
            tamano: f.get::<_, i64>("tamano")? as usize,
        })
    })?;
    filas.collect()
}

impl RepositorioCorreo for BaseDatos {
    fn configuracion_correo(&self) -> Result<Option<ConfiguracionCorreo>, ErrorRepositorio> {
        self.conexion()
            .query_row("SELECT datos FROM configuracion_correo WHERE id = 1", [], |f| json(f, "datos"))
            .optional()
            .map_err(error)
    }

    fn guardar_configuracion_correo(&self, configuracion: &ConfiguracionCorreo) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO configuracion_correo (id, datos) VALUES (1, ?1) ON CONFLICT (id) DO UPDATE SET datos = excluded.datos",
                [texto_json(configuracion)?],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn plantilla_correo(&self, tipo: TipoDocumento) -> Result<Option<PlantillaCorreo>, ErrorRepositorio> {
        self.conexion()
            .query_row("SELECT asunto, cuerpo FROM plantillas_correo WHERE tipo = ?1", [texto_enum(&tipo)], |f| {
                Ok(PlantillaCorreo { asunto: f.get(0)?, cuerpo: f.get(1)? })
            })
            .optional()
            .map_err(error)
    }

    fn guardar_plantilla_correo(&self, tipo: TipoDocumento, plantilla: Option<&PlantillaCorreo>) -> Result<(), ErrorRepositorio> {
        let conexion = self.conexion();
        match plantilla {
            Some(p) => conexion.execute(
                "INSERT INTO plantillas_correo (tipo, asunto, cuerpo) VALUES (?1, ?2, ?3)
                 ON CONFLICT (tipo) DO UPDATE SET asunto = excluded.asunto, cuerpo = excluded.cuerpo",
                params![texto_enum(&tipo), p.asunto, p.cuerpo],
            ),
            None => conexion.execute("DELETE FROM plantillas_correo WHERE tipo = ?1", [texto_enum(&tipo)]),
        }
        .map(|_| ())
        .map_err(error)
    }

    fn mensajes(&self, estado: Option<&EstadoMensaje>, texto: Option<&str>) -> Result<Vec<Mensaje>, ErrorRepositorio> {
        let conexion = self.conexion();
        // Misma definición que `DatosMensaje::coincide` (`instr` evita los comodines de LIKE). Los
        // destinatarios se guardan como lista JSON, que contiene sus direcciones tal cual.
        let mut consulta = conexion
            .prepare_cached(
                "SELECT * FROM mensajes
                 WHERE (?1 IS NULL OR estado = ?1)
                   AND (?2 IS NULL OR instr(lower(asunto), lower(?2)) > 0 OR instr(lower(para), lower(?2)) > 0 OR instr(lower(cc), lower(?2)) > 0)
                 ORDER BY id DESC",
            )
            .map_err(error)?;
        let mut mensajes: Vec<Mensaje> = consulta
            .query_map(params![estado.map(texto_enum), texto], cabecera)
            .map_err(error)?
            .collect::<Result<_, _>>()
            .map_err(error)?;
        for m in &mut mensajes {
            m.adjuntos = adjuntos(&conexion, m.id, false).map_err(error)?;
        }
        Ok(mensajes)
    }

    fn mensaje(&self, id: i64) -> Result<Option<Mensaje>, ErrorRepositorio> {
        let conexion = self.conexion();
        let Some(mut mensaje) = conexion.query_row("SELECT * FROM mensajes WHERE id = ?1", [id], cabecera).optional().map_err(error)? else {
            return Ok(None);
        };
        mensaje.adjuntos = adjuntos(&conexion, id, true).map_err(error)?;
        Ok(Some(mensaje))
    }

    fn guardar_mensaje(&self, m: &mut Mensaje) -> Result<(), ErrorRepositorio> {
        let mut conexion = self.conexion();
        let tx = conexion.transaction().map_err(error)?;
        let parametros = named_params! {
            ":para": texto_json(&m.datos.para)?, ":cc": texto_json(&m.datos.cc)?, ":asunto": m.datos.asunto,
            ":cuerpo": m.datos.cuerpo, ":estado": texto_enum(&m.estado), ":error": m.error,
            ":documento_id": m.documento_id, ":creado": m.creado.to_rfc3339(),
            ":enviado": m.enviado.map(|e| e.to_rfc3339()),
        };
        if m.id == 0 {
            tx.execute(
                "INSERT INTO mensajes (para, cc, asunto, cuerpo, estado, error, documento_id, creado, enviado)
                 VALUES (:para, :cc, :asunto, :cuerpo, :estado, :error, :documento_id, :creado, :enviado)",
                parametros,
            )
            .map_err(error)?;
            m.id = tx.last_insert_rowid();
            for (orden, a) in m.adjuntos.iter().enumerate() {
                tx.execute(
                    "INSERT INTO adjuntos (mensaje_id, orden, nombre, tipo_mime, contenido) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![m.id, orden as i64, a.nombre, a.tipo_mime, a.contenido],
                )
                .map_err(error)?;
            }
        } else {
            let mut con_id = parametros.to_vec();
            con_id.push((":id", &m.id));
            tx.execute(
                "UPDATE mensajes SET para = :para, cc = :cc, asunto = :asunto, cuerpo = :cuerpo, estado = :estado,
                    error = :error, documento_id = :documento_id, creado = :creado, enviado = :enviado WHERE id = :id",
                con_id.as_slice(),
            )
            .map_err(error)?;
        }
        tx.commit().map_err(error)
    }

    fn borrar_mensaje(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM mensajes WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mensaje() -> Mensaje {
        Mensaje {
            id: 0,
            datos: DatosMensaje { para: vec!["ana@x.es".into()], cc: vec![], asunto: "Factura".into(), cuerpo: "Hola".into() },
            adjuntos: vec![Adjunto { nombre: "f.pdf".into(), tipo_mime: "application/pdf".into(), contenido: b"%PDF-1".to_vec(), tamano: 6 }],
            estado: EstadoMensaje::Pendiente,
            error: String::new(),
            documento_id: Some(3),
            creado: DateTime::parse_from_rfc3339("2026-10-20T12:00:00+01:00").unwrap(),
            enviado: None,
        }
    }

    #[test]
    fn bandeja_con_adjuntos() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut m = mensaje();
        base.guardar_mensaje(&mut m).unwrap();
        assert_eq!(base.mensaje(m.id).unwrap(), Some(m.clone()));
        let resumen = &base.mensajes(None, None).unwrap()[0];
        assert_eq!((resumen.adjuntos[0].tamano, resumen.adjuntos[0].contenido.len()), (6, 0), "el listado no carga el contenido");

        m.estado = EstadoMensaje::Enviado;
        m.enviado = Some(m.creado);
        base.guardar_mensaje(&mut m).unwrap();
        assert!(base.mensajes(Some(&EstadoMensaje::Pendiente), None).unwrap().is_empty());
        assert_eq!(base.mensaje(m.id).unwrap().unwrap().adjuntos.len(), 1, "actualizar no duplica adjuntos");
        assert!(base.borrar_mensaje(m.id).unwrap());
    }

    #[test]
    fn busca_mensajes_por_destinatario_o_asunto_con_estado() {
        let base = BaseDatos::en_memoria().unwrap();
        let datos = [
            ("ana@x.es", "Factura 2600017", EstadoMensaje::Pendiente),
            ("luis@Lopez.es", "Presupuesto", EstadoMensaje::Enviado),
            ("pedro@y.es", "100% garantizado", EstadoMensaje::Pendiente),
        ];
        for (para, asunto, estado) in datos {
            let mut m = mensaje();
            m.datos.para = vec![para.into()];
            m.datos.asunto = asunto.into();
            m.estado = estado;
            base.guardar_mensaje(&mut m).unwrap();
        }
        let asuntos = |estado: Option<&EstadoMensaje>, texto: Option<&str>| {
            base.mensajes(estado, texto).unwrap().into_iter().map(|m| m.datos.asunto).collect::<Vec<_>>()
        };
        assert_eq!(asuntos(None, None).len(), 3);
        assert_eq!(asuntos(None, Some("lopez")), ["Presupuesto"], "destinatario, sin distinguir mayúsculas");
        assert_eq!(asuntos(None, Some("2600017")), ["Factura 2600017"], "asunto");
        assert_eq!(asuntos(Some(&EstadoMensaje::Enviado), Some("factura")), Vec::<String>::new(), "se combina con el estado");
        assert_eq!(asuntos(Some(&EstadoMensaje::Pendiente), Some("y.es")), ["100% garantizado"]);
        assert_eq!(asuntos(None, Some("100%")), ["100% garantizado"], "el % no es un comodín");
        assert_eq!(asuntos(None, Some("%")), ["100% garantizado"]);
        let mut con_copia = mensaje();
        con_copia.datos.cc = vec!["asesor@gestoria.es".into()];
        con_copia.datos.asunto = "Con copia".into();
        base.guardar_mensaje(&mut con_copia).unwrap();
        assert_eq!(asuntos(None, Some("gestoria")), ["Con copia"], "también la copia");
    }

    #[test]
    fn configuracion_y_plantillas() {
        let base = BaseDatos::en_memoria().unwrap();
        assert_eq!(base.configuracion_correo().unwrap(), None);
        let c = ConfiguracionCorreo { servidor: "smtp.acme.es".into(), puerto: 587, ..Default::default() };
        base.guardar_configuracion_correo(&c).unwrap();
        assert_eq!(base.configuracion_correo().unwrap(), Some(c));
        let p = PlantillaCorreo { asunto: "a".into(), cuerpo: "b".into() };
        base.guardar_plantilla_correo(TipoDocumento::Albaran, Some(&p)).unwrap();
        assert_eq!(base.plantilla_correo(TipoDocumento::Albaran).unwrap(), Some(p));
        base.guardar_plantilla_correo(TipoDocumento::Albaran, None).unwrap();
        assert_eq!(base.plantilla_correo(TipoDocumento::Albaran).unwrap(), None);
    }
}
