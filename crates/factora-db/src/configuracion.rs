use factora_app::{ErrorRepositorio, RepositorioConfiguracion, RepositorioEjercicios};
use factora_core::configuracion::Configuracion;
use factora_core::ejercicio::EjercicioCerrado;
use rusqlite::{OptionalExtension, params};

use crate::{BaseDatos, conversion, error, json, texto_json};

impl RepositorioConfiguracion for BaseDatos {
    fn obtener_configuracion(&self) -> Result<Option<Configuracion>, ErrorRepositorio> {
        self.conexion()
            .query_row("SELECT datos FROM configuracion WHERE id = 1", [], |f| json(f, "datos"))
            .optional()
            .map_err(error)
    }

    fn guardar_configuracion(&self, configuracion: &Configuracion) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO configuracion (id, datos) VALUES (1, ?1) ON CONFLICT (id) DO UPDATE SET datos = excluded.datos",
                [texto_json(configuracion)?],
            )
            .map(|_| ())
            .map_err(error)
    }
}

impl RepositorioEjercicios for BaseDatos {
    fn ejercicios_cerrados(&self) -> Result<Vec<EjercicioCerrado>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta = conexion.prepare_cached("SELECT * FROM ejercicios_cerrados ORDER BY ejercicio").map_err(error)?;
        consulta
            .query_map([], |f| {
                let fecha: String = f.get("fecha")?;
                Ok(EjercicioCerrado {
                    ejercicio: f.get("ejercicio")?,
                    fecha: fecha.parse().map_err(|e| conversion("fecha", e))?,
                    copia: f.get("copia")?,
                })
            })
            .and_then(Iterator::collect)
            .map_err(error)
    }

    fn cerrar_ejercicio(&self, cierre: &EjercicioCerrado) -> Result<(), ErrorRepositorio> {
        self.conexion()
            .execute(
                "INSERT INTO ejercicios_cerrados (ejercicio, fecha, copia) VALUES (?1, ?2, ?3)",
                params![cierre.ejercicio, cierre.fecha.to_string(), cierre.copia],
            )
            .map(|_| ())
            .map_err(error)
    }

    fn ejercicios_con_documentos(&self) -> Result<Vec<i32>, ErrorRepositorio> {
        let conexion = self.conexion();
        let mut consulta =
            conexion.prepare_cached("SELECT DISTINCT ejercicio FROM documentos ORDER BY ejercicio DESC").map_err(error)?;
        consulta.query_map([], |f| f.get(0)).and_then(Iterator::collect).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use rust_decimal_macros::dec;

    use super::*;

    #[test]
    fn configuracion_por_omision_y_guardada() {
        let base = BaseDatos::en_memoria().unwrap();
        assert_eq!(base.obtener_configuracion().unwrap(), None);
        let mut c = Configuracion { limite_tique: dec!(3000), ..Default::default() };
        base.guardar_configuracion(&c).unwrap();
        c.conceptos_bancarios.push("Bizum".into());
        base.guardar_configuracion(&c).unwrap();
        assert_eq!(base.obtener_configuracion().unwrap(), Some(c));
    }

    #[test]
    fn ejercicios_cerrados() {
        let base = BaseDatos::en_memoria().unwrap();
        let cierre = EjercicioCerrado { ejercicio: 2025, fecha: NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(), copia: "c.factora".into() };
        base.cerrar_ejercicio(&cierre).unwrap();
        assert!(base.cerrar_ejercicio(&cierre).is_err());
        assert_eq!(base.ejercicios_cerrados().unwrap(), [cierre]);
        assert!(base.ejercicios_con_documentos().unwrap().is_empty());
    }
}
