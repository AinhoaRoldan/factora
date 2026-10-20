//! Persistencia de Factora en SQLite: un fichero por empresa.

mod clientes;

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use factora_app::{Aplicacion, ErrorRepositorio};
use rusqlite::Connection;

/// Migraciones en orden; `PRAGMA user_version` guarda cuántas se han aplicado.
const MIGRACIONES: &[&str] = &[include_str!("../migraciones/0001_clientes.sql")];

/// Conexión compartida a la base de datos de una empresa.
pub struct BaseDatos {
    conexion: Mutex<Connection>,
}

impl BaseDatos {
    /// Abre (o crea) la base de datos y aplica las migraciones pendientes.
    pub fn abrir(ruta: impl AsRef<Path>) -> Result<Self, ErrorRepositorio> {
        Self::preparar(Connection::open(ruta).map_err(error)?)
    }

    /// Base de datos temporal, para pruebas.
    pub fn en_memoria() -> Result<Self, ErrorRepositorio> {
        Self::preparar(Connection::open_in_memory().map_err(error)?)
    }

    fn preparar(mut conexion: Connection) -> Result<Self, ErrorRepositorio> {
        conexion.pragma_update(None, "foreign_keys", true).map_err(error)?;
        migrar(&mut conexion)?;
        Ok(Self { conexion: Mutex::new(conexion) })
    }

    fn conexion(&self) -> MutexGuard<'_, Connection> {
        self.conexion.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Raíz de composición: conecta los casos de uso con los repositorios SQLite.
pub fn aplicacion(base: BaseDatos) -> Aplicacion {
    Aplicacion::new(Arc::new(base))
}

fn migrar(conexion: &mut Connection) -> Result<(), ErrorRepositorio> {
    let aplicadas: u32 = conexion.pragma_query_value(None, "user_version", |f| f.get(0)).map_err(error)?;
    for (version, sql) in (1u32..).zip(MIGRACIONES).skip(aplicadas as usize) {
        let tx = conexion.transaction().map_err(error)?;
        tx.execute_batch(sql).map_err(error)?;
        tx.pragma_update(None, "user_version", version).map_err(error)?;
        tx.commit().map_err(error)?;
    }
    Ok(())
}

fn error(e: rusqlite::Error) -> ErrorRepositorio {
    ErrorRepositorio(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrar_es_idempotente() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut conexion = base.conexion();
        migrar(&mut conexion).unwrap();
        let version: u32 = conexion.pragma_query_value(None, "user_version", |f| f.get(0)).unwrap();
        assert_eq!(version as usize, MIGRACIONES.len());
    }
}
