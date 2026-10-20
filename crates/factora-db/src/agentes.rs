use factora_app::{ErrorRepositorio, RepositorioAgentes};
use factora_core::agente::{Agente, DatosAgente};
use rusqlite::{OptionalExtension, Row, named_params};

use crate::{BaseDatos, decimal, error, json, patron_like, texto_json};

const COLUMNAS: &str = "id, codigo, nombre, comision, rutas, notas";

fn desde_fila(fila: &Row<'_>) -> rusqlite::Result<Agente> {
    Ok(Agente {
        id: fila.get("id")?,
        datos: DatosAgente {
            codigo: fila.get("codigo")?,
            nombre: fila.get("nombre")?,
            comision: decimal(fila, "comision")?,
            rutas: json(fila, "rutas")?,
            notas: fila.get("notas")?,
        },
    })
}

impl RepositorioAgentes for BaseDatos {
    fn listar_agentes(&self, filtro: &str) -> Result<Vec<Agente>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion
            .prepare_cached(&format!(
                "SELECT {COLUMNAS} FROM agentes WHERE codigo LIKE :p ESCAPE '\\' OR nombre LIKE :p ESCAPE '\\' ORDER BY codigo"
            ))
            .map_err(error)?;
        let filas = consulta.query_map(named_params! { ":p": patron_like(filtro) }, desde_fila).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn obtener_agente(&self, id: i64) -> Result<Option<Agente>, ErrorRepositorio> {
        self.conexion()
            .query_row(&format!("SELECT {COLUMNAS} FROM agentes WHERE id = ?1"), [id], desde_fila)
            .optional()
            .map_err(error)
    }

    fn obtener_agente_por_codigo(&self, codigo: &str) -> Result<Option<Agente>, ErrorRepositorio> {
        self.conexion()
            .query_row(&format!("SELECT {COLUMNAS} FROM agentes WHERE codigo = ?1"), [codigo], desde_fila)
            .optional()
            .map_err(error)
    }

    fn codigos_agentes(&self) -> Result<Vec<String>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT codigo FROM agentes").map_err(error)?;
        let filas = consulta.query_map([], |f| f.get(0)).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)
    }

    fn insertar_agente(&self, d: &DatosAgente) -> Result<Agente, ErrorRepositorio> {
        let conexion = self.conexion();
        conexion
            .execute(
                "INSERT INTO agentes (codigo, nombre, comision, rutas, notas) VALUES (:codigo, :nombre, :comision, :rutas, :notas)",
                named_params! {
                    ":codigo": d.codigo, ":nombre": d.nombre, ":comision": d.comision.to_string(),
                    ":rutas": texto_json(&d.rutas)?, ":notas": d.notas,
                },
            )
            .map_err(error)?;
        Ok(Agente { id: conexion.last_insert_rowid(), datos: d.clone() })
    }

    fn actualizar_agente(&self, a: &Agente) -> Result<(), ErrorRepositorio> {
        let d = &a.datos;
        self.conexion()
            .execute(
                "UPDATE agentes SET codigo = :codigo, nombre = :nombre, comision = :comision, rutas = :rutas, notas = :notas
                 WHERE id = :id",
                named_params! {
                    ":id": a.id, ":codigo": d.codigo, ":nombre": d.nombre, ":comision": d.comision.to_string(),
                    ":rutas": texto_json(&d.rutas)?, ":notas": d.notas,
                },
            )
            .map(|_| ())
            .map_err(error)
    }

    fn borrar_agente(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        // `clientes.agente_id` tiene ON DELETE SET NULL: sus clientes quedan sin agente.
        self.conexion().execute("DELETE FROM agentes WHERE id = ?1", [id]).map(|n| n > 0).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use factora_app::RepositorioClientes;
    use factora_core::cliente::DatosCliente;
    use rust_decimal::Decimal;

    use super::*;

    #[test]
    fn ida_y_vuelta_y_borrado_que_libera_clientes() {
        let base = BaseDatos::en_memoria().unwrap();
        let d = DatosAgente {
            codigo: "001".into(),
            nombre: "Ana".into(),
            comision: Decimal::new(75, 1),
            rutas: vec!["Norte".into(), "Sur".into()],
            notas: String::new(),
        };
        let mut a = base.insertar_agente(&d).unwrap();
        assert_eq!(base.obtener_agente(a.id).unwrap(), Some(a.clone()));
        assert_eq!(base.listar_agentes("an").unwrap(), [a.clone()]);
        a.datos.rutas.pop();
        base.actualizar_agente(&a).unwrap();
        assert_eq!(base.obtener_agente_por_codigo("001").unwrap(), Some(a.clone()));
        assert_eq!(base.codigos_agentes().unwrap(), ["001"]);

        let cliente = DatosCliente {
            codigo: "000001".into(),
            nombre: "C".into(),
            pais: "ES".into(),
            tarifa: 1,
            agente_id: Some(a.id),
            comision: Decimal::new(5, 0),
            ruta: "Norte".into(),
            ..Default::default()
        };
        let c = base.insertar(&cliente).unwrap();
        assert_eq!(base.obtener(c.id).unwrap().unwrap().datos, cliente);
        assert!(base.borrar_agente(a.id).unwrap());
        assert_eq!(base.obtener(c.id).unwrap().unwrap().datos.agente_id, None);
        assert!(base.insertar(&DatosCliente { codigo: "000002".into(), agente_id: Some(99), ..cliente }).is_err(), "clave foránea");
    }
}
