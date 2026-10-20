//! Persistencia de Factora en SQLite: un fichero por empresa.

mod almacen;
mod bancos;
mod clientes;
mod configuracion;
mod copias;
mod documentos;
mod empresa;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use factora_app::{Aplicacion, ErrorRepositorio};
use rusqlite::Connection;

/// Migraciones en orden; `PRAGMA user_version` guarda cuántas se han aplicado.
const MIGRACIONES: &[&str] = &[
    include_str!("../migraciones/0001_clientes.sql"),
    include_str!("../migraciones/0002_empresa.sql"),
    include_str!("../migraciones/0003_documentos.sql"),
    include_str!("../migraciones/0006_bancos_utilidades.sql"),
];

/// Conexión compartida a la base de datos de una empresa.
pub struct BaseDatos {
    conexion: Mutex<Connection>,
    /// Fichero de la base (`None` en memoria); las copias van por omisión junto a él.
    ruta: Option<PathBuf>,
}

impl BaseDatos {
    /// Abre (o crea) la base de datos y aplica las migraciones pendientes.
    /// Usa WAL para que la interfaz y el servidor MCP puedan abrir el mismo fichero a la vez.
    pub fn abrir(ruta: impl AsRef<Path>) -> Result<Self, ErrorRepositorio> {
        let ruta = ruta.as_ref().to_path_buf();
        let conexion = Connection::open(&ruta).map_err(error)?;
        conexion.busy_timeout(Duration::from_secs(5)).map_err(error)?;
        conexion
            .pragma_update_and_check(None, "journal_mode", "WAL", |f| f.get::<_, String>(0))
            .map_err(error)?;
        Self::preparar(conexion, Some(ruta))
    }

    /// Base de datos temporal, para pruebas.
    pub fn en_memoria() -> Result<Self, ErrorRepositorio> {
        Self::preparar(Connection::open_in_memory().map_err(error)?, None)
    }

    fn preparar(mut conexion: Connection, ruta: Option<PathBuf>) -> Result<Self, ErrorRepositorio> {
        conexion.pragma_update(None, "foreign_keys", true).map_err(error)?;
        migrar(&mut conexion)?;
        Ok(Self { conexion: Mutex::new(conexion), ruta })
    }

    fn conexion(&self) -> MutexGuard<'_, Connection> {
        self.conexion.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

pub use almacen::AlmacenSqlite;
pub use copias::DIRECTORIO_COPIAS;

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

/// Lee una columna TEXT con un decimal (los importes se guardan como texto para no perder precisión).
fn decimal(fila: &rusqlite::Row<'_>, columna: &str) -> rusqlite::Result<rust_decimal::Decimal> {
    let texto: String = fila.get(columna)?;
    texto.parse().map_err(|e| conversion(columna, e))
}

/// Lee una columna TEXT con JSON.
fn json<T: serde::de::DeserializeOwned>(fila: &rusqlite::Row<'_>, columna: &str) -> rusqlite::Result<T> {
    let texto: String = fila.get(columna)?;
    serde_json::from_str(&texto).map_err(|e| conversion(columna, e))
}

fn texto_json<T: serde::Serialize>(valor: &T) -> Result<String, ErrorRepositorio> {
    serde_json::to_string(valor).map_err(|e| ErrorRepositorio(e.to_string()))
}

fn conversion(columna: &str, e: impl std::error::Error + Send + Sync + 'static) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, format!("{columna}: {e}").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fichero_en_modo_wal_y_reabrible() {
        let ruta = std::env::temp_dir().join(format!("factora-test-{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&ruta);
        drop(BaseDatos::abrir(&ruta).unwrap());
        let base = BaseDatos::abrir(&ruta).unwrap();
        let modo: String = base.conexion().pragma_query_value(None, "journal_mode", |f| f.get(0)).unwrap();
        assert_eq!(modo, "wal");
        drop(base);
        for sufijo in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{sufijo}", ruta.display()));
        }
    }

    #[test]
    fn migrar_es_idempotente() {
        let base = BaseDatos::en_memoria().unwrap();
        let mut conexion = base.conexion();
        migrar(&mut conexion).unwrap();
        let version: u32 = conexion.pragma_query_value(None, "user_version", |f| f.get(0)).unwrap();
        assert_eq!(version as usize, MIGRACIONES.len());
    }
}
