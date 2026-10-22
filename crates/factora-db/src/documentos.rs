use chrono::NaiveDate;
use factora_app::{ErrorRepositorio, RepositorioDocumentos};
use factora_core::calculo::Totales;
use factora_core::documento::{
    DatosDocumento, Documento, FiltroDocumentos, Linea, ResumenDocumento, Tercero, TipoDocumento, numero_visible,
};
use factora_core::plazos::Plazo;
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, Row, named_params, params};

use crate::{BaseDatos, conversion, decimal, error, json, texto_json};

pub(crate) fn texto_enum<T: serde::Serialize>(valor: &T) -> String {
    serde_json::to_value(valor).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

fn enum_desde<T: serde::de::DeserializeOwned>(fila: &Row<'_>, columna: &str) -> rusqlite::Result<T> {
    let texto: String = fila.get(columna)?;
    serde_json::from_value(serde_json::Value::String(texto)).map_err(|e| conversion(columna, e))
}

fn fecha(fila: &Row<'_>, columna: &str) -> rusqlite::Result<NaiveDate> {
    let texto: String = fila.get(columna)?;
    texto.parse().map_err(|e| conversion(columna, e))
}

fn fecha_opcional(fila: &Row<'_>, columna: &str) -> rusqlite::Result<Option<NaiveDate>> {
    let texto: Option<String> = fila.get(columna)?;
    texto.map(|t| t.parse().map_err(|e| conversion(columna, e))).transpose()
}

/// Cabecera de un documento (sin líneas, plazos ni orígenes).
fn cabecera(fila: &Row<'_>) -> rusqlite::Result<Documento> {
    let forma_pago: Option<String> = fila.get("forma_pago")?;
    let totales: Totales = json(fila, "totales")?;
    Ok(Documento {
        id: fila.get("id")?,
        ejercicio: fila.get("ejercicio")?,
        numero: fila.get("numero")?,
        estado: enum_desde(fila, "estado")?,
        datos: DatosDocumento {
            tipo: enum_desde(fila, "tipo")?,
            serie: fila.get("serie")?,
            fecha: fecha(fila, "fecha")?,
            fecha_operacion: fecha_opcional(fila, "fecha_operacion")?,
            tercero: Tercero {
                id: fila.get("tercero_id")?,
                nombre: fila.get("tercero_nombre")?,
                nif: fila.get("tercero_nif")?,
                direccion: fila.get("tercero_direccion")?,
                codigo_postal: fila.get("tercero_cp")?,
                poblacion: fila.get("tercero_poblacion")?,
                provincia: fila.get("tercero_provincia")?,
                pais: fila.get("tercero_pais")?,
            },
            condiciones: json(fila, "condiciones")?,
            lineas: Vec::new(),
            forma_pago: forma_pago.map(|f| serde_json::from_str(&f).map_err(|e| conversion("forma_pago", e))).transpose()?,
            plazos: Vec::new(),
            agente_id: fila.get("agente_id")?,
            comision: decimal(fila, "comision")?,
            notas: fila.get("notas")?,
            referencia_externa: fila.get("referencia_externa")?,
            epigrafe: fila.get::<_, Option<i64>>("epigrafe")?.map(|e| e as usize),
            deducible: fila.get("deducible")?,
            recibido: fila.get("recibido")?,
        },
        totales,
        pendiente: decimal(fila, "pendiente")?,
        origenes: Vec::new(),
        destino: fila.get("destino")?,
        rectifica: fila.get("rectifica")?,
        motivo: fila.get("motivo")?,
    })
}

fn resumen(fila: &Row<'_>) -> rusqlite::Result<ResumenDocumento> {
    let serie: String = fila.get("serie")?;
    let ejercicio: i32 = fila.get("ejercicio")?;
    let numero: Option<u32> = fila.get("numero")?;
    Ok(ResumenDocumento {
        id: fila.get("id")?,
        tipo: enum_desde(fila, "tipo")?,
        numero_visible: numero_visible(&serie, ejercicio, numero),
        serie,
        ejercicio,
        numero,
        fecha: fecha(fila, "fecha")?,
        tercero_id: fila.get("tercero_id")?,
        tercero: fila.get("tercero_nombre")?,
        nif: fila.get("tercero_nif")?,
        base_imponible: decimal(fila, "base_imponible")?,
        total: decimal(fila, "total")?,
        pendiente: decimal(fila, "pendiente")?,
        estado: enum_desde(fila, "estado")?,
        convertido: fila.get::<_, Option<i64>>("destino")?.is_some(),
        vencimiento_pendiente: fecha_opcional(fila, "vencimiento_pendiente")?,
        rectificada: fila.get("rectificada")?,
        rectifica: fila.get("rectifica")?,
        situacion: Default::default(),
    })
}

/// Cláusula WHERE y parámetros para los campos estructurados del filtro; el texto se filtra después.
fn condiciones_sql(filtro: &FiltroDocumentos) -> (String, Vec<Value>) {
    let mut sql = vec!["1 = 1".to_string()];
    let mut valores: Vec<Value> = Vec::new();
    let mut anadir = |condicion: &str, valor: Value| {
        sql.push(format!("{condicion} ?{}", valores.len() + 1));
        valores.push(valor);
    };
    if let Some(t) = filtro.tipo {
        anadir("tipo =", texto_enum(&t).into());
    }
    if let Some(s) = &filtro.serie {
        anadir("serie =", s.trim().to_uppercase().into());
    }
    if let Some(e) = filtro.ejercicio {
        anadir("ejercicio =", i64::from(e).into());
    }
    if let Some(t) = filtro.tercero_id {
        anadir("tercero_id =", t.into());
    }
    if let Some(f) = filtro.desde {
        anadir("fecha >=", f.to_string().into());
    }
    if let Some(f) = filtro.hasta {
        anadir("fecha <=", f.to_string().into());
    }
    if let Some(e) = filtro.estado {
        anadir("estado =", texto_enum(&e).into());
    }
    if filtro.pendientes {
        sql.push("CAST(pendiente AS REAL) <> 0".into());
    }
    if filtro.sin_convertir {
        sql.push("destino IS NULL".into());
    }
    (sql.join(" AND "), valores)
}

fn coincide_texto(filtro: &FiltroDocumentos, r: &ResumenDocumento) -> bool {
    let texto = filtro.texto.trim().to_lowercase();
    texto.is_empty()
        || r.numero_visible.to_lowercase().contains(&texto)
        || r.tercero.to_lowercase().contains(&texto)
        || r.nif.to_lowercase().contains(&texto)
}

fn cargar(conexion: &Connection, id: i64) -> rusqlite::Result<Option<Documento>> {
    let Some(mut doc) = conexion.query_row("SELECT * FROM documentos WHERE id = ?1", [id], cabecera).optional()? else {
        return Ok(None);
    };
    let mut lineas = conexion.prepare_cached("SELECT * FROM lineas WHERE documento_id = ?1 ORDER BY orden")?;
    doc.datos.lineas = lineas
        .query_map([id], |f| {
            Ok(Linea {
                articulo_id: f.get("articulo_id")?,
                codigo: f.get("codigo")?,
                descripcion: f.get("descripcion")?,
                cantidad: decimal(f, "cantidad")?,
                precio: decimal(f, "precio")?,
                descuento: decimal(f, "descuento")?,
                iva: decimal(f, "iva")?,
                comentario: f.get("comentario")?,
                mueve_stock: f.get("mueve_stock")?,
                talla: f.get("talla")?,
                color: f.get("color")?,
                lote: f.get("lote")?,
                caducidad: fecha_opcional(f, "caducidad")?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let mut plazos = conexion.prepare_cached("SELECT * FROM plazos WHERE documento_id = ?1 ORDER BY numero")?;
    doc.datos.plazos = plazos
        .query_map([id], |f| {
            Ok(Plazo {
                numero: f.get("numero")?,
                vencimiento: fecha(f, "vencimiento")?,
                importe: decimal(f, "importe")?,
                pagado: f.get("pagado")?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let mut origenes = conexion.prepare_cached("SELECT origen_id FROM documento_origenes WHERE destino_id = ?1 ORDER BY origen_id")?;
    doc.origenes = origenes.query_map([id], |f| f.get(0))?.collect::<Result<_, _>>()?;
    Ok(Some(doc))
}

fn guardar(conexion: &Connection, doc: &mut Documento) -> Result<(), ErrorRepositorio> {
    let d = &doc.datos;
    let forma_pago = d.forma_pago.as_ref().map(texto_json).transpose()?;
    let parametros = named_params! {
        ":tipo": texto_enum(&d.tipo), ":serie": d.serie, ":ejercicio": doc.ejercicio, ":numero": doc.numero,
        ":estado": texto_enum(&doc.estado), ":fecha": d.fecha.to_string(),
        ":fecha_operacion": d.fecha_operacion.map(|f| f.to_string()),
        ":tercero_id": d.tercero.id, ":tercero_nombre": d.tercero.nombre, ":tercero_nif": d.tercero.nif,
        ":tercero_direccion": d.tercero.direccion, ":tercero_cp": d.tercero.codigo_postal,
        ":tercero_poblacion": d.tercero.poblacion, ":tercero_provincia": d.tercero.provincia,
        ":tercero_pais": d.tercero.pais, ":condiciones": texto_json(&d.condiciones)?, ":forma_pago": forma_pago,
        ":agente_id": d.agente_id, ":comision": d.comision.to_string(), ":notas": d.notas,
        ":referencia_externa": d.referencia_externa, ":epigrafe": d.epigrafe.map(|e| e as i64),
        ":deducible": d.deducible, ":recibido": d.recibido, ":totales": texto_json(&doc.totales)?,
        ":base_imponible": doc.totales.base_imponible.to_string(), ":total": doc.totales.total.to_string(),
        ":pendiente": doc.pendiente.to_string(), ":signo_stock": doc.signo_stock(), ":destino": doc.destino,
        ":rectifica": doc.rectifica, ":motivo": doc.motivo,
    };
    const COLUMNAS: &str = "tipo, serie, ejercicio, numero, estado, fecha, fecha_operacion, tercero_id, tercero_nombre,
        tercero_nif, tercero_direccion, tercero_cp, tercero_poblacion, tercero_provincia, tercero_pais, condiciones,
        forma_pago, agente_id, comision, notas, referencia_externa, epigrafe, deducible, recibido, totales,
        base_imponible, total, pendiente, signo_stock, destino, rectifica, motivo";
    if doc.id == 0 {
        let valores = COLUMNAS.split(',').map(|c| format!(":{}", c.trim())).collect::<Vec<_>>().join(", ");
        conexion.execute(&format!("INSERT INTO documentos ({COLUMNAS}) VALUES ({valores})"), parametros).map_err(error)?;
        doc.id = conexion.last_insert_rowid();
    } else {
        let asignaciones = COLUMNAS.split(',').map(|c| format!("{0} = :{0}", c.trim())).collect::<Vec<_>>().join(", ");
        let mut con_id = parametros.to_vec();
        con_id.push((":id", &doc.id));
        conexion.execute(&format!("UPDATE documentos SET {asignaciones} WHERE id = :id"), con_id.as_slice()).map_err(error)?;
    }

    let id = doc.id;
    conexion.execute("DELETE FROM lineas WHERE documento_id = ?1", [id]).map_err(error)?;
    let mut insertar_linea = conexion
        .prepare_cached(
            "INSERT INTO lineas (documento_id, orden, articulo_id, codigo, descripcion, cantidad, precio, descuento,
                iva, comentario, mueve_stock, talla, color, lote, caducidad)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        )
        .map_err(error)?;
    for (orden, l) in doc.datos.lineas.iter().enumerate() {
        insertar_linea
            .execute(params![
                id,
                orden as i64,
                l.articulo_id,
                l.codigo,
                l.descripcion,
                l.cantidad.to_string(),
                l.precio.to_string(),
                l.descuento.to_string(),
                l.iva.to_string(),
                l.comentario,
                l.mueve_stock,
                l.talla,
                l.color,
                l.lote,
                l.caducidad.map(|c| c.to_string())
            ])
            .map_err(error)?;
    }
    conexion.execute("DELETE FROM plazos WHERE documento_id = ?1", [id]).map_err(error)?;
    let mut insertar_plazo = conexion
        .prepare_cached("INSERT INTO plazos (documento_id, numero, vencimiento, importe, pagado) VALUES (?1, ?2, ?3, ?4, ?5)")
        .map_err(error)?;
    for p in &doc.datos.plazos {
        insertar_plazo.execute(params![id, p.numero, p.vencimiento.to_string(), p.importe.to_string(), p.pagado]).map_err(error)?;
    }
    conexion.execute("DELETE FROM documento_origenes WHERE destino_id = ?1", [id]).map_err(error)?;
    for origen in &doc.origenes {
        conexion
            .execute("INSERT INTO documento_origenes (destino_id, origen_id) VALUES (?1, ?2)", [id, *origen])
            .map_err(error)?;
    }
    Ok(())
}

impl RepositorioDocumentos for BaseDatos {
    fn listar_documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<ResumenDocumento>, ErrorRepositorio> {
        let (condicion, valores) = condiciones_sql(filtro);
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare(&format!(
                "SELECT d.*,
                    (SELECT MIN(p.vencimiento) FROM plazos p WHERE p.documento_id = d.id AND NOT p.pagado) AS vencimiento_pendiente,
                    EXISTS (SELECT 1 FROM documentos r WHERE r.rectifica = d.id AND r.estado <> 'anulado') AS rectificada
                 FROM documentos d WHERE {condicion} ORDER BY fecha DESC, ejercicio DESC, serie, numero DESC, id DESC"
            ))
            .map_err(error)?;
        let filas = consulta.query_map(rusqlite::params_from_iter(valores), resumen).map_err(error)?;
        let resumenes: Vec<ResumenDocumento> = filas.collect::<Result<_, _>>().map_err(error)?;
        Ok(resumenes.into_iter().filter(|r| coincide_texto(filtro, r)).collect())
    }

    fn documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<Documento>, ErrorRepositorio> {
        let ids: Vec<i64> = self.listar_documentos(filtro)?.into_iter().map(|r| r.id).collect();
        let conexion = self.conexion();
        let mut documentos = Vec::with_capacity(ids.len());
        for id in ids.into_iter().rev() {
            documentos.extend(cargar(&conexion, id).map_err(error)?);
        }
        Ok(documentos)
    }

    fn obtener_documento(&self, id: i64) -> Result<Option<Documento>, ErrorRepositorio> {
        cargar(&self.conexion(), id).map_err(error)
    }

    fn ultimo_numero(&self, tipo: TipoDocumento, serie: &str, ejercicio: i32) -> Result<Option<u32>, ErrorRepositorio> {
        self.conexion()
            .query_row(
                "SELECT MAX(numero) FROM documentos WHERE tipo = ?1 AND serie = ?2 AND ejercicio = ?3",
                params![texto_enum(&tipo), serie, ejercicio],
                |f| f.get(0),
            )
            .map_err(error)
    }

    fn series(&self, tipo: TipoDocumento) -> Result<Vec<String>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta =
            conexion.prepare_cached("SELECT DISTINCT serie FROM documentos WHERE tipo = ?1 ORDER BY serie").map_err(error)?;
        let filas = consulta.query_map([texto_enum(&tipo)], |f| f.get(0)).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn guardar_documentos(&self, lote: &mut [Documento]) -> Result<(), ErrorRepositorio> {
        let mut conexion = self.conexion();
        let tx = conexion.transaction().map_err(error)?;
        let mut insertado = None;
        for doc in lote.iter_mut() {
            if doc.destino == Some(0) {
                doc.destino = insertado;
            }
            let nuevo = doc.id == 0;
            guardar(&tx, doc)?;
            if nuevo {
                insertado.get_or_insert(doc.id);
            }
        }
        tx.commit().map_err(error)
    }

    fn guardar_documentos_con_registros(
        &self,
        lote: &mut [Documento],
        registros: Vec<Option<factora_app::GeneradorRegistro>>,
    ) -> Result<(), ErrorRepositorio> {
        if registros.len() != lote.len() {
            return Err(ErrorRepositorio("hace falta un generador de registro (o ninguno) por documento".into()));
        }
        let mut conexion = self.conexion();
        // Inmediata: toma el bloqueo de escritura antes de leer el último registro, así dos
        // procesos (la aplicación y el servidor MCP) no pueden bifurcar la cadena.
        let tx = conexion.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(error)?;
        let mut insertado = None;
        for (doc, generador) in lote.iter_mut().zip(registros) {
            if doc.destino == Some(0) {
                doc.destino = insertado;
            }
            let nuevo = doc.id == 0;
            guardar(&tx, doc)?;
            if nuevo {
                insertado.get_or_insert(doc.id);
            }
            if let Some(generador) = generador {
                let anterior = crate::verifactu::ultimo_registro_en(&tx)?;
                let (mut registro, datos) = generador(doc, anterior.as_ref());
                crate::verifactu::anadir_registro_en(&tx, &mut registro, &datos)?;
            }
        }
        tx.commit().map_err(error)
    }

    fn borrar_documento(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        // `destino` tiene ON DELETE SET NULL: los orígenes quedan libres en la misma sentencia.
        self.conexion().execute("DELETE FROM documentos WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use factora_core::calculo::{Condiciones, RecargoVigente, calcular};
    use factora_core::documento::Estado;
    use factora_core::plazos::FormaPago;
    use rust_decimal::Decimal;

    use super::*;

    fn documento(tipo: TipoDocumento, numero: Option<u32>) -> Documento {
        let mut datos = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        datos.tercero = Tercero { id: Some(1), nombre: "Ferretería Núñez".into(), nif: "75546719E".into(), ..Default::default() };
        datos.condiciones = Condiciones { descuento_general: Decimal::from(5), ..Default::default() };
        datos.forma_pago = Some(FormaPago::a_meses("30/60", &[1, 2]));
        datos.lineas = vec![
            Linea::comentario("Pedido urgente"),
            Linea {
                articulo_id: Some(7),
                codigo: "ART1".into(),
                descripcion: "Tornillo".into(),
                cantidad: Decimal::new(15, 1),
                precio: Decimal::new(19_99, 2),
                iva: Decimal::from(21),
                talla: "M".into(),
                color: "Azul".into(),
                lote: "AA-0001".into(),
                caducidad: NaiveDate::from_ymd_opt(2027, 1, 31),
                ..Default::default()
            },
        ];
        let totales = calcular(&datos.lineas_calculo(), &datos.condiciones, &RecargoVigente);
        datos.plazos = factora_core::plazos::generar(totales.total, datos.fecha, datos.forma_pago.as_ref().unwrap());
        Documento {
            id: 0,
            ejercicio: 2026,
            numero,
            estado: Estado::Emitido,
            pendiente: totales.total,
            totales,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    #[test]
    fn ida_y_vuelta_de_un_documento_completo() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut lote = [documento(TipoDocumento::Factura, Some(1))];
        base.guardar_documentos(&mut lote).unwrap();
        let guardado = base.obtener_documento(lote[0].id).unwrap().unwrap();
        assert_eq!(guardado, lote[0]);
        assert_eq!(base.ultimo_numero(TipoDocumento::Factura, "", 2026).unwrap(), Some(1));
        assert_eq!(base.ultimo_numero(TipoDocumento::Factura, "B", 2026).unwrap(), None);
    }

    #[test]
    fn el_numero_es_unico_por_tipo_serie_y_ejercicio() {
        let base = BaseDatos::en_memoria().unwrap();
        base.guardar_documentos(&mut [documento(TipoDocumento::Factura, Some(1))]).unwrap();
        assert!(base.guardar_documentos(&mut [documento(TipoDocumento::Factura, Some(1))]).is_err());
        base.guardar_documentos(&mut [documento(TipoDocumento::Albaran, Some(1))]).unwrap();
        base.guardar_documentos(&mut [documento(TipoDocumento::Factura, None), documento(TipoDocumento::Factura, None)]).unwrap();
    }

    #[test]
    fn conversion_atomica_y_borrado_que_libera_origenes() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut albaranes = [documento(TipoDocumento::Albaran, Some(1)), documento(TipoDocumento::Albaran, Some(2))];
        base.guardar_documentos(&mut albaranes).unwrap();

        let mut factura = documento(TipoDocumento::Factura, None);
        factura.origenes = albaranes.iter().map(|a| a.id).collect();
        let mut lote = vec![factura];
        for mut a in albaranes.clone() {
            a.destino = Some(0);
            lote.push(a);
        }
        base.guardar_documentos(&mut lote).unwrap();
        let id_factura = lote[0].id;
        assert_eq!(base.obtener_documento(albaranes[0].id).unwrap().unwrap().destino, Some(id_factura));
        assert_eq!(base.obtener_documento(id_factura).unwrap().unwrap().origenes, albaranes.map(|a| a.id));

        let sin_facturar = FiltroDocumentos { sin_convertir: true, ..FiltroDocumentos::de(TipoDocumento::Albaran) };
        assert!(base.listar_documentos(&sin_facturar).unwrap().is_empty());
        assert!(base.borrar_documento(id_factura).unwrap());
        assert_eq!(base.listar_documentos(&sin_facturar).unwrap().len(), 2);
    }

    #[test]
    fn filtros_y_resumenes() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut b = documento(TipoDocumento::Factura, Some(1));
        b.datos.serie = "B".into();
        let mut pagada = documento(TipoDocumento::Factura, Some(2));
        pagada.pendiente = Decimal::ZERO;
        base.guardar_documentos(&mut [documento(TipoDocumento::Factura, Some(1)), b, pagada, documento(TipoDocumento::Albaran, Some(1))])
            .unwrap();

        let facturas = |f: FiltroDocumentos| base.listar_documentos(&f).unwrap().into_iter().map(|r| r.numero_visible).collect::<Vec<_>>();
        assert_eq!(facturas(FiltroDocumentos::de(TipoDocumento::Factura)), ["2600002", "2600001", "B/2600001"]);
        assert_eq!(facturas(FiltroDocumentos { serie: Some("b".into()), ..FiltroDocumentos::de(TipoDocumento::Factura) }), ["B/2600001"]);
        assert_eq!(facturas(FiltroDocumentos { pendientes: true, ..FiltroDocumentos::de(TipoDocumento::Factura) }).len(), 2);
        assert_eq!(facturas(FiltroDocumentos { texto: "b/26".into(), ..Default::default() }), ["B/2600001"]);
        assert_eq!(facturas(FiltroDocumentos { texto: "núñez".into(), ..Default::default() }).len(), 4);
        assert_eq!(base.series(TipoDocumento::Factura).unwrap(), ["", "B"]);
        assert_eq!(base.documentos(&FiltroDocumentos::de(TipoDocumento::Albaran)).unwrap()[0].datos.lineas.len(), 2);
    }

    #[test]
    fn resumen_con_primer_vencimiento_pendiente_y_rectificada() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut f = [documento(TipoDocumento::Factura, Some(1))];
        f[0].datos.plazos[0].pagado = true;
        base.guardar_documentos(&mut f).unwrap();
        let resumen = || base.listar_documentos(&FiltroDocumentos::de(TipoDocumento::Factura)).unwrap().remove(0);
        assert_eq!(resumen().vencimiento_pendiente, Some(f[0].datos.plazos[1].vencimiento));
        assert!(!resumen().rectificada);

        let mut r = documento(TipoDocumento::Factura, Some(1));
        r.datos.serie = "R".into();
        r.rectifica = Some(f[0].id);
        base.guardar_documentos(std::slice::from_mut(&mut r)).unwrap();
        let original = base.listar_documentos(&FiltroDocumentos { serie: Some(String::new()), ..FiltroDocumentos::de(TipoDocumento::Factura) }).unwrap();
        assert!(original[0].rectificada);
        r.estado = Estado::Anulado;
        base.guardar_documentos(std::slice::from_mut(&mut r)).unwrap();
        let original = base.listar_documentos(&FiltroDocumentos { serie: Some(String::new()), ..FiltroDocumentos::de(TipoDocumento::Factura) }).unwrap();
        assert!(!original[0].rectificada, "una rectificativa anulada no cuenta");
    }

    /// Generador de registro como el del caso de uso, para probar la transacción.
    fn generador() -> factora_app::GeneradorRegistro {
        Box::new(|doc, anterior| {
            let ahora = chrono::DateTime::parse_from_rfc3339("2026-10-20T12:00:00+02:00").unwrap();
            let registro = factora_core::verifactu::registro(doc, factora_core::verifactu::Contexto::default(), "12345671F", anterior, ahora);
            (registro, factora_core::verifactu_xml::DatosEnvio::default())
        })
    }

    fn contar(base: &BaseDatos, tabla: &str) -> i64 {
        base.conexion().query_row(&format!("SELECT COUNT(*) FROM {tabla}"), [], |f| f.get(0)).unwrap()
    }

    #[test]
    fn la_factura_y_su_registro_se_guardan_juntos_o_no_se_guarda_ninguno() {
        use factora_app::RepositorioVerifactu;
        let base = BaseDatos::en_memoria().unwrap();
        let mut f1 = [documento(TipoDocumento::Factura, Some(1))];
        base.guardar_documentos_con_registros(&mut f1, vec![Some(generador())]).unwrap();
        let mut f2 = [documento(TipoDocumento::Factura, Some(2))];
        base.guardar_documentos_con_registros(&mut f2, vec![Some(generador())]).unwrap();
        let registros = base.registros(None, None).unwrap();
        assert_eq!((contar(&base, "documentos"), registros.len()), (2, 2));
        assert_eq!((registros[0].documento_id, registros[1].documento_id), (f1[0].id, f2[0].id));
        assert_eq!(registros[1].huella_anterior, registros[0].huella, "encadenado con el último registro firme");

        // Si el registro no se puede guardar, tampoco se guarda la factura.
        base.conexion()
            .execute_batch("CREATE TRIGGER rechaza BEFORE INSERT ON registros_facturacion BEGIN SELECT RAISE(ABORT, 'prueba'); END;")
            .unwrap();
        let mut f3 = [documento(TipoDocumento::Factura, Some(3))];
        assert!(base.guardar_documentos_con_registros(&mut f3, vec![Some(generador())]).is_err());
        assert_eq!((contar(&base, "documentos"), contar(&base, "registros_facturacion")), (2, 2), "se deshizo todo");
        // Un lote sin generador no toca la cadena, y un número de generadores distinto es un error.
        base.conexion().execute_batch("DROP TRIGGER rechaza").unwrap();
        base.guardar_documentos_con_registros(&mut [documento(TipoDocumento::Albaran, Some(1))], vec![None]).unwrap();
        assert_eq!((contar(&base, "documentos"), contar(&base, "registros_facturacion")), (3, 2));
        assert!(base.guardar_documentos_con_registros(&mut [documento(TipoDocumento::Albaran, Some(2))], vec![]).is_err());
    }

    /// Dos conexiones al mismo fichero (la aplicación y el servidor MCP) emitiendo a la vez: la
    /// cadena de registros sigue siendo una sola, sin bifurcaciones.
    #[test]
    fn dos_procesos_emitiendo_a_la_vez_no_bifurcan_la_cadena() {
        use factora_app::RepositorioVerifactu;
        let dir = tempfile::tempdir().unwrap();
        let ruta = dir.path().join("empresa.sqlite");
        let a = BaseDatos::abrir(&ruta).unwrap();
        let b = BaseDatos::abrir(&ruta).unwrap();
        let emitir = |base: BaseDatos, desde: u32| {
            std::thread::spawn(move || {
                for n in desde..desde + 15 {
                    let mut doc = [documento(TipoDocumento::Factura, Some(n))];
                    base.guardar_documentos_con_registros(&mut doc, vec![Some(generador())]).unwrap();
                }
                base
            })
        };
        let (ta, tb) = (emitir(a, 1), emitir(b, 100));
        let a = ta.join().unwrap();
        tb.join().unwrap();
        let registros = a.registros(None, None).unwrap();
        assert_eq!(registros.len(), 30);
        assert!(factora_core::verifactu::verificar(&registros).is_empty(), "cadena íntegra y lineal");
    }
}
