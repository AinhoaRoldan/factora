use std::collections::HashMap;

use factora_app::{ErrorRepositorio, RepositorioArticulos};
use factora_core::articulo::{Articulo, DatosArticulo};
use rust_decimal::Decimal;
use rusqlite::{Connection, OptionalExtension, Row, named_params};

use crate::{BaseDatos, decimal, error, json, patron_like, texto_json};

const COLUMNAS: &str = "id, codigo, descripcion, familia, proveedor_id, referencia_proveedor, precio_compra, tarifas, \
    iva, iva_incluido, descuento, sin_descuento, comision, existencias_iniciales, existencias_minimas, codigo_barras, notas";

fn desde_fila(fila: &Row<'_>) -> rusqlite::Result<(i64, DatosArticulo)> {
    Ok((
        fila.get("id")?,
        DatosArticulo {
            codigo: fila.get("codigo")?,
            descripcion: fila.get("descripcion")?,
            familia: fila.get("familia")?,
            proveedor_id: fila.get("proveedor_id")?,
            referencia_proveedor: fila.get("referencia_proveedor")?,
            precio_compra: decimal(fila, "precio_compra")?,
            tarifas: json(fila, "tarifas")?,
            iva: decimal(fila, "iva")?,
            iva_incluido: fila.get("iva_incluido")?,
            descuento: decimal(fila, "descuento")?,
            sin_descuento: fila.get("sin_descuento")?,
            comision: decimal(fila, "comision")?,
            existencias_iniciales: decimal(fila, "existencias_iniciales")?,
            existencias_minimas: decimal(fila, "existencias_minimas")?,
            codigo_barras: fila.get("codigo_barras")?,
            notas: fila.get("notas")?,
        },
    ))
}

/// Suma de los movimientos de existencias por artículo: cantidad de cada línea que mueve
/// existencias por el signo de su documento (−1 salida, +1 entrada, 0 sin efecto; ver
/// `Documento::signo_stock`, que se guarda en `documentos.signo_stock`). Con `articulo` solo ese.
fn movimientos(conexion: &Connection, articulo: Option<i64>) -> rusqlite::Result<HashMap<i64, Decimal>> {
    let mut consulta = conexion.prepare_cached(
        "SELECT l.articulo_id, l.cantidad, d.signo_stock
         FROM lineas l JOIN documentos d ON d.id = l.documento_id
         WHERE l.articulo_id IS NOT NULL AND l.mueve_stock = 1 AND l.comentario = 0 AND d.signo_stock <> 0
           AND (?1 IS NULL OR l.articulo_id = ?1)",
    )?;
    let mut sumas: HashMap<i64, Decimal> = HashMap::new();
    let filas = consulta.query_map([articulo], |f| Ok((f.get::<_, i64>(0)?, decimal(f, "cantidad")?, f.get::<_, i64>(2)?)))?;
    for fila in filas {
        let (id, cantidad, signo) = fila?;
        *sumas.entry(id).or_default() += cantidad * Decimal::from(signo);
    }
    Ok(sumas)
}

fn con_existencias((id, datos): (i64, DatosArticulo), movimientos: &HashMap<i64, Decimal>) -> Articulo {
    let existencias = datos.existencias_iniciales + movimientos.get(&id).copied().unwrap_or_default();
    Articulo { id, datos, existencias }
}

fn uno(conexion: &Connection, condicion: &str, valor: &dyn rusqlite::ToSql) -> rusqlite::Result<Option<Articulo>> {
    let Some(fila) = conexion.query_row(&format!("SELECT {COLUMNAS} FROM articulos WHERE {condicion}"), [valor], desde_fila).optional()?
    else {
        return Ok(None);
    };
    let movimientos = movimientos(conexion, Some(fila.0))?;
    Ok(Some(con_existencias(fila, &movimientos)))
}

fn parametros<'a>(d: &'a DatosArticulo, textos: &'a [String; 7]) -> Vec<(&'static str, &'a dyn rusqlite::ToSql)> {
    vec![
        (":codigo", &d.codigo),
        (":descripcion", &d.descripcion),
        (":familia", &d.familia),
        (":proveedor_id", &d.proveedor_id),
        (":referencia_proveedor", &d.referencia_proveedor),
        (":precio_compra", &textos[0]),
        (":tarifas", &textos[1]),
        (":iva", &textos[2]),
        (":iva_incluido", &d.iva_incluido),
        (":descuento", &textos[3]),
        (":sin_descuento", &d.sin_descuento),
        (":comision", &textos[4]),
        (":existencias_iniciales", &textos[5]),
        (":existencias_minimas", &textos[6]),
        (":codigo_barras", &d.codigo_barras),
        (":notas", &d.notas),
    ]
}

/// Decimales y JSON de un artículo como texto, en el orden que usa [`parametros`].
fn textos(d: &DatosArticulo) -> Result<[String; 7], ErrorRepositorio> {
    Ok([
        d.precio_compra.to_string(),
        texto_json(&d.tarifas)?,
        d.iva.to_string(),
        d.descuento.to_string(),
        d.comision.to_string(),
        d.existencias_iniciales.to_string(),
        d.existencias_minimas.to_string(),
    ])
}

fn columnas_sin_id() -> Vec<&'static str> {
    COLUMNAS.split(',').map(str::trim).filter(|c| *c != "id").collect()
}

impl RepositorioArticulos for BaseDatos {
    fn listar_articulos(&self, texto: &str) -> Result<Vec<Articulo>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached(&format!(
                "SELECT {COLUMNAS} FROM articulos
                 WHERE codigo LIKE :p ESCAPE '\\' OR descripcion LIKE :p ESCAPE '\\'
                    OR referencia_proveedor LIKE :p ESCAPE '\\' OR codigo_barras LIKE :p ESCAPE '\\'
                 ORDER BY codigo"
            ))
            .map_err(error)?;
        let filas: Vec<_> = consulta
            .query_map(named_params! { ":p": patron_like(texto) }, desde_fila)
            .map_err(error)?
            .collect::<Result<_, _>>()
            .map_err(error)?;
        let movimientos = movimientos(&conexion, None).map_err(error)?;
        Ok(filas.into_iter().map(|f| con_existencias(f, &movimientos)).collect())
    }

    fn obtener_articulo(&self, id: i64) -> Result<Option<Articulo>, ErrorRepositorio> {
        uno(&self.conexion(), "id = ?1", &id).map_err(error)
    }

    fn obtener_articulo_por_codigo(&self, codigo: &str) -> Result<Option<Articulo>, ErrorRepositorio> {
        uno(&self.conexion(), "codigo = ?1", &codigo).map_err(error)
    }

    fn insertar_articulo(&self, d: &DatosArticulo) -> Result<Articulo, ErrorRepositorio> {
        let textos = textos(d)?;
        let columnas = columnas_sin_id();
        let sql = format!(
            "INSERT INTO articulos ({}) VALUES ({})",
            columnas.join(", "),
            columnas.iter().map(|c| format!(":{c}")).collect::<Vec<_>>().join(", ")
        );
        let conexion = self.conexion();
        conexion.execute(&sql, parametros(d, &textos).as_slice()).map_err(error)?;
        let id = conexion.last_insert_rowid();
        Ok(con_existencias((id, d.clone()), &movimientos(&conexion, Some(id)).map_err(error)?))
    }

    fn actualizar_articulos(&self, articulos: &[Articulo]) -> Result<(), ErrorRepositorio> {
        let sql = format!(
            "UPDATE articulos SET {} WHERE id = :id",
            columnas_sin_id().iter().map(|c| format!("{c} = :{c}")).collect::<Vec<_>>().join(", ")
        );
        let mut conexion = self.conexion();
        let tx = conexion.transaction().map_err(error)?;
        {
            let mut sentencia = tx.prepare_cached(&sql).map_err(error)?;
            for a in articulos {
                let textos = textos(&a.datos)?;
                let mut params = parametros(&a.datos, &textos);
                params.push((":id", &a.id));
                sentencia.execute(params.as_slice()).map_err(error)?;
            }
        }
        tx.commit().map_err(error)
    }

    fn borrar_articulo(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM articulos WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_app::{RepositorioDocumentos, RepositorioProveedores};
    use factora_core::articulo::Tarifa;
    use factora_core::calculo::{RecargoVigente, calcular};
    use factora_core::documento::{DatosDocumento, Documento, Estado, Linea, TipoDocumento};
    use factora_core::proveedor::DatosProveedor;
    use rust_decimal_macros::dec;

    use super::*;

    fn datos(codigo: &str) -> DatosArticulo {
        let mut d = DatosArticulo {
            codigo: codigo.into(),
            descripcion: format!("Artículo {codigo}"),
            familia: "Tornillería".into(),
            precio_compra: dec!(30.0543),
            existencias_iniciales: dec!(10.5),
            existencias_minimas: dec!(2),
            codigo_barras: "4006381333931".into(),
            ..Default::default()
        };
        d.tarifas[0] = Tarifa { margen: Some(dec!(30)), precio: dec!(39.0706) };
        d.tarifas[2] = Tarifa { margen: None, precio: dec!(50) };
        d
    }

    fn documento(tipo: TipoDocumento, estado: Estado, lineas: Vec<Linea>) -> Documento {
        let mut datos = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        datos.lineas = lineas;
        let totales = calcular(&datos.lineas_calculo(), &datos.condiciones, &RecargoVigente);
        Documento {
            id: 0,
            ejercicio: 2026,
            numero: None,
            estado,
            pendiente: Decimal::ZERO,
            totales,
            datos,
            origenes: vec![],
            destino: None,
            rectifica: None,
            motivo: String::new(),
        }
    }

    fn linea(articulo: i64, cantidad: Decimal, mueve_stock: bool) -> Linea {
        Linea { articulo_id: Some(articulo), descripcion: "x".into(), cantidad, mueve_stock, ..Default::default() }
    }

    #[test]
    fn ida_y_vuelta_completa() {
        let base = BaseDatos::en_memoria().unwrap();
        let p = base.insertar_proveedor(&DatosProveedor { codigo: "000001".into(), nombre: "Sur".into(), ..Default::default() }).unwrap();
        let mut d = datos("TOR6");
        d.proveedor_id = Some(p.id);
        let a = base.insertar_articulo(&d).unwrap();
        assert_eq!(a.existencias, dec!(10.5));
        assert_eq!(base.obtener_articulo(a.id).unwrap(), Some(a.clone()));
        assert_eq!(base.obtener_articulo_por_codigo("TOR6").unwrap(), Some(a.clone()));
        assert!(base.insertar_articulo(&datos("TOR6")).is_err(), "código único");

        base.borrar_proveedor(p.id).unwrap();
        assert_eq!(base.obtener_articulo(a.id).unwrap().unwrap().datos.proveedor_id, None, "el artículo se queda sin proveedor");
    }

    #[test]
    fn existencias_segun_los_documentos() {
        let base = BaseDatos::en_memoria().unwrap();
        let a = base.insertar_articulo(&datos("A")).unwrap();
        let b = base.insertar_articulo(&datos("B")).unwrap();
        let mut lote = [
            documento(TipoDocumento::Albaran, Estado::Emitido, vec![linea(a.id, dec!(3), true), linea(b.id, dec!(1), true)]),
            documento(TipoDocumento::Gasto, Estado::Emitido, vec![linea(a.id, dec!(0.25), true)]),
            documento(TipoDocumento::Factura, Estado::Emitido, vec![linea(a.id, dec!(3), false)]),
            documento(TipoDocumento::Factura, Estado::Borrador, vec![linea(a.id, dec!(100), true)]),
            documento(TipoDocumento::Presupuesto, Estado::Emitido, vec![linea(a.id, dec!(100), true)]),
            documento(TipoDocumento::Tique, Estado::Emitido, vec![Linea::comentario("nota"), linea(a.id, dec!(1), true)]),
        ];
        base.guardar_documentos(&mut lote).unwrap();
        assert_eq!(base.obtener_articulo(a.id).unwrap().unwrap().existencias, dec!(6.75));
        let lista = base.listar_articulos("").unwrap();
        assert_eq!(lista.iter().map(|x| x.existencias).collect::<Vec<_>>(), [dec!(6.75), dec!(9.5)]);

        base.borrar_documento(lote[0].id).unwrap();
        assert_eq!(base.obtener_articulo(a.id).unwrap().unwrap().existencias, dec!(9.75), "borrar revierte el efecto");
    }

    #[test]
    fn filtro_actualizacion_en_lote_y_borrado() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut a = base.insertar_articulo(&datos("A1")).unwrap();
        let mut b = base.insertar_articulo(&DatosArticulo { descripcion: "Pintura 100%".into(), ..datos("B1") }).unwrap();
        assert_eq!(base.listar_articulos("pintura").unwrap().len(), 1);
        assert_eq!(base.listar_articulos("%").unwrap()[0].datos.codigo, "B1");
        assert_eq!(base.listar_articulos("400638").unwrap().len(), 2, "busca también por código de barras");

        a.datos.comision = dec!(3);
        b.datos.tarifas[1] = Tarifa { margen: Some(dec!(10)), precio: dec!(33.0597) };
        base.actualizar_articulos(&[a.clone(), b.clone()]).unwrap();
        assert_eq!(base.obtener_articulo(a.id).unwrap().unwrap().datos.comision, dec!(3));
        assert_eq!(base.obtener_articulo(b.id).unwrap().unwrap().datos.tarifas, b.datos.tarifas);

        assert!(base.borrar_articulo(a.id).unwrap());
        let nuevo = base.insertar_articulo(&datos("C1")).unwrap();
        assert!(nuevo.id > b.id, "no se reutilizan ids de artículos borrados");
    }
}
