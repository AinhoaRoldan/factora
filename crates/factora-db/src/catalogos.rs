use factora_app::{ErrorRepositorio, RepositorioFormasPago, RepositorioListas};
use factora_core::listas::{FormaPagoGuardada, Lista};
use factora_core::plazos::FormaPago;
use rusqlite::{OptionalExtension, Row, params};

use crate::{BaseDatos, error, json, texto_json};

fn forma_desde_fila(fila: &Row<'_>) -> rusqlite::Result<FormaPagoGuardada> {
    Ok(FormaPagoGuardada {
        id: fila.get("id")?,
        forma: FormaPago { nombre: fila.get("nombre")?, vencimientos: json(fila, "vencimientos")? },
    })
}

impl RepositorioFormasPago for BaseDatos {
    fn listar_formas_pago(&self) -> Result<Vec<FormaPagoGuardada>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT * FROM formas_pago ORDER BY id").map_err(error)?;
        let filas = consulta.query_map([], forma_desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn obtener_forma_pago(&self, id: i64) -> Result<Option<FormaPagoGuardada>, ErrorRepositorio> {
        self.conexion().query_row("SELECT * FROM formas_pago WHERE id = ?1", [id], forma_desde_fila).optional().map_err(error)
    }

    fn obtener_forma_pago_por_nombre(&self, nombre: &str) -> Result<Option<FormaPagoGuardada>, ErrorRepositorio> {
        // En Rust y no con COLLATE NOCASE, que solo pliega mayúsculas ASCII («DÍAS» ≠ «días»).
        let nombre = nombre.to_lowercase();
        Ok(self.listar_formas_pago()?.into_iter().find(|f| f.forma.nombre.to_lowercase() == nombre))
    }

    fn insertar_forma_pago(&self, forma: &FormaPago) -> Result<FormaPagoGuardada, ErrorRepositorio> {
        let conexion = self.conexion();
        conexion
            .execute(
                "INSERT INTO formas_pago (nombre, vencimientos) VALUES (?1, ?2)",
                params![forma.nombre, texto_json(&forma.vencimientos)?],
            )
            .map_err(error)?;
        Ok(FormaPagoGuardada { id: conexion.last_insert_rowid(), forma: forma.clone() })
    }

    fn actualizar_forma_pago(&self, f: &FormaPagoGuardada) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "UPDATE formas_pago SET nombre = ?1, vencimientos = ?2 WHERE id = ?3",
                params![f.forma.nombre, texto_json(&f.forma.vencimientos)?, f.id],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_forma_pago(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        self.conexion().execute("DELETE FROM formas_pago WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

impl RepositorioListas for BaseDatos {
    fn obtener_lista(&self, lista: Lista) -> Result<Vec<String>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT valor FROM listas WHERE lista = ?1 ORDER BY orden").map_err(error)?;
        let filas = consulta.query_map([lista.clave()], |f| f.get(0)).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn guardar_lista(&self, lista: Lista, valores: &[String]) -> Result<(), ErrorRepositorio> {
        let mut conexion = self.conexion();
        let tx = conexion.transaction().map_err(error)?;
        tx.execute("DELETE FROM listas WHERE lista = ?1", [lista.clave()]).map_err(error)?;
        for (orden, valor) in valores.iter().enumerate() {
            tx.execute("INSERT INTO listas (lista, orden, valor) VALUES (?1, ?2, ?3)", params![lista.clave(), orden as i64, valor])
                .map_err(error)?;
        }
        tx.commit().map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use factora_core::listas::formas_pago_por_defecto;
    use factora_core::plazos::Vencimiento;

    use super::*;

    #[test]
    fn la_migracion_crea_las_formas_de_pago_de_factucont() {
        let base = BaseDatos::en_memoria().unwrap();
        let formas: Vec<FormaPago> = base.listar_formas_pago().unwrap().into_iter().map(|f| f.forma).collect();
        assert_eq!(formas, formas_pago_por_defecto());
    }

    #[test]
    fn alta_cambio_y_borrado_de_formas_de_pago() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut f = base.insertar_forma_pago(&FormaPago { nombre: "15 días".into(), vencimientos: vec![Vencimiento::Dias(15)] }).unwrap();
        assert_eq!(base.obtener_forma_pago_por_nombre("15 DÍAS").unwrap(), Some(f.clone()));
        assert!(base.insertar_forma_pago(&FormaPago { nombre: "contado".into(), vencimientos: vec![] }).is_err(), "nombre único");
        f.forma.vencimientos.push(Vencimiento::Meses(1));
        base.actualizar_forma_pago(&f).unwrap();
        assert_eq!(base.obtener_forma_pago(f.id).unwrap(), Some(f.clone()));
        assert!(base.borrar_forma_pago(f.id).unwrap());
        assert_eq!(base.obtener_forma_pago(f.id).unwrap(), None);
    }

    #[test]
    fn listas_en_orden_e_independientes() {
        let base = BaseDatos::en_memoria().unwrap();
        base.guardar_lista(Lista::Familias, &["Tornillería".into(), "Pinturas".into()]).unwrap();
        base.guardar_lista(Lista::Rutas, &["Norte".into()]).unwrap();
        base.guardar_lista(Lista::Familias, &["Pinturas".into(), "Adhesivos".into()]).unwrap();
        assert_eq!(base.obtener_lista(Lista::Familias).unwrap(), ["Pinturas", "Adhesivos"]);
        assert_eq!(base.obtener_lista(Lista::Rutas).unwrap(), ["Norte"]);
    }
}
