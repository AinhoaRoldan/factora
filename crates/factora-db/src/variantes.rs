use factora_app::{ErrorRepositorio, RepositorioLotes, RepositorioVariantes};
use factora_core::trazabilidad::LoteDefinido;
use factora_core::variantes::{ConfiguracionVariantes, VariantesArticulo};
use rusqlite::{OptionalExtension, params};

use crate::{BaseDatos, conversion, decimal, error, json, texto_json};

impl RepositorioVariantes for BaseDatos {
    fn obtener_configuracion_variantes(&self) -> Result<Option<ConfiguracionVariantes>, ErrorRepositorio> {
        self.conexion()
            .query_row("SELECT datos FROM configuracion_variantes WHERE id = 1", [], |f| json(f, "datos"))
            .optional()
            .map_err(error)
    }

    fn guardar_configuracion_variantes(&self, configuracion: &ConfiguracionVariantes) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO configuracion_variantes (id, datos) VALUES (1, ?1)
                 ON CONFLICT (id) DO UPDATE SET datos = excluded.datos",
                [texto_json(configuracion)?],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn variantes_articulo(&self, articulo_id: i64) -> Result<Option<VariantesArticulo>, ErrorRepositorio> {
        self.conexion()
            .query_row("SELECT datos FROM variantes_articulos WHERE articulo_id = ?1", [articulo_id], |f| json(f, "datos"))
            .optional()
            .map_err(error)
    }

    fn todas_variantes_articulos(&self) -> Result<Vec<(i64, VariantesArticulo)>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT articulo_id, datos FROM variantes_articulos ORDER BY articulo_id").map_err(error)?;
        consulta.query_map([], |f| Ok((f.get(0)?, json(f, "datos")?))).and_then(Iterator::collect).map_err(error)
    }

    fn guardar_variantes_articulo(&self, articulo_id: i64, variantes: &VariantesArticulo) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO variantes_articulos (articulo_id, datos) VALUES (?1, ?2)
                 ON CONFLICT (articulo_id) DO UPDATE SET datos = excluded.datos",
                params![articulo_id, texto_json(variantes)?],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_variantes_articulo(&self, articulo_id: i64) -> Result<(), ErrorRepositorio> {
        self.conexion().execute("DELETE FROM variantes_articulos WHERE articulo_id = ?1", [articulo_id]).map(|_| ()).map_err(error)
    }
}

impl RepositorioLotes for BaseDatos {
    fn articulos_con_trazabilidad(&self) -> Result<Vec<i64>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT articulo_id FROM trazabilidad_articulos ORDER BY articulo_id").map_err(error)?;
        consulta.query_map([], |f| f.get(0)).and_then(Iterator::collect).map_err(error)
    }

    fn fijar_trazabilidad_articulo(&self, articulo_id: i64, activa: bool) -> Result<(), ErrorRepositorio> {
        let sql = if activa {
            "INSERT OR IGNORE INTO trazabilidad_articulos (articulo_id) VALUES (?1)"
        } else {
            "DELETE FROM trazabilidad_articulos WHERE articulo_id = ?1"
        };
        self.conexion().execute(sql, [articulo_id]).map(|_| ()).map_err(error)
    }

    fn lotes_definidos(&self, articulo_id: Option<i64>) -> Result<Vec<LoteDefinido>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached("SELECT * FROM lotes WHERE ?1 IS NULL OR articulo_id = ?1 ORDER BY articulo_id, lote")
            .map_err(error)?;
        consulta
            .query_map([articulo_id], |f| {
                let caducidad: Option<String> = f.get("caducidad")?;
                Ok(LoteDefinido {
                    articulo_id: f.get("articulo_id")?,
                    lote: f.get("lote")?,
                    caducidad: caducidad.map(|c| c.parse().map_err(|e| conversion("caducidad", e))).transpose()?,
                    existencias_iniciales: decimal(f, "existencias_iniciales")?,
                })
            })
            .and_then(Iterator::collect)
            .map_err(error)
    }

    fn guardar_lote(&self, lote: &LoteDefinido) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO lotes (articulo_id, lote, caducidad, existencias_iniciales) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (articulo_id, lote) DO UPDATE SET caducidad = excluded.caducidad,
                    existencias_iniciales = excluded.existencias_iniciales",
                params![lote.articulo_id, lote.lote, lote.caducidad.map(|c| c.to_string()), lote.existencias_iniciales.to_string()],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_lote(&self, articulo_id: i64, lote: &str) -> Result<bool, ErrorRepositorio> {
        self.conexion()
            .execute("DELETE FROM lotes WHERE articulo_id = ?1 AND lote = ?2", params![articulo_id, lote])
            .map(|n| n > 0)
            .map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_app::RepositorioArticulos;
    use factora_core::articulo::DatosArticulo;
    use factora_core::variantes::Combinacion;
    use rust_decimal_macros::dec;

    use super::*;

    fn con_articulo() -> (BaseDatos, i64) {
        let base = BaseDatos::en_memoria().unwrap();
        let id = base.insertar_articulo(&DatosArticulo { codigo: "A".into(), descripcion: "A".into(), ..Default::default() }).unwrap().id;
        (base, id)
    }

    #[test]
    fn configuracion_y_combinaciones() {
        let (base, id) = con_articulo();
        assert_eq!(base.obtener_configuracion_variantes().unwrap(), None);
        let config = ConfiguracionVariantes { usar_tallas: true, ..Default::default() };
        base.guardar_configuracion_variantes(&config).unwrap();
        base.guardar_configuracion_variantes(&config).unwrap();
        assert_eq!(base.obtener_configuracion_variantes().unwrap(), Some(config));

        let v = VariantesArticulo {
            tallas: vec!["S".into()],
            combinaciones: vec![Combinacion { talla: "S".into(), existencias_iniciales: dec!(2.5), ..Default::default() }],
            ..Default::default()
        };
        base.guardar_variantes_articulo(id, &v).unwrap();
        assert_eq!(base.variantes_articulo(id).unwrap(), Some(v.clone()));
        assert_eq!(base.todas_variantes_articulos().unwrap(), [(id, v)]);
        base.borrar_variantes_articulo(id).unwrap();
        assert!(base.todas_variantes_articulos().unwrap().is_empty());
    }

    #[test]
    fn lotes_y_trazabilidad_se_borran_con_el_articulo() {
        let (base, id) = con_articulo();
        base.fijar_trazabilidad_articulo(id, true).unwrap();
        base.fijar_trazabilidad_articulo(id, true).unwrap();
        assert_eq!(base.articulos_con_trazabilidad().unwrap(), [id]);
        let lote = LoteDefinido { articulo_id: id, lote: "L1".into(), caducidad: NaiveDate::from_ymd_opt(2026, 12, 1), existencias_iniciales: dec!(3) };
        base.guardar_lote(&lote).unwrap();
        base.guardar_lote(&LoteDefinido { existencias_iniciales: dec!(4), ..lote.clone() }).unwrap();
        assert_eq!(base.lotes_definidos(Some(id)).unwrap()[0].existencias_iniciales, dec!(4));
        assert_eq!(base.lotes_definidos(None).unwrap().len(), 1);
        assert!(base.lotes_definidos(Some(id + 1)).unwrap().is_empty());
        base.guardar_variantes_articulo(id, &VariantesArticulo::default()).unwrap();
        base.borrar_articulo(id).unwrap();
        assert!(base.articulos_con_trazabilidad().unwrap().is_empty());
        assert!(base.lotes_definidos(None).unwrap().is_empty());
        assert!(base.todas_variantes_articulos().unwrap().is_empty());
        assert!(!base.borrar_lote(id, "L1").unwrap());
    }
}
