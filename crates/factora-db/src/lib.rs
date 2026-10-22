//! Persistencia de Factora en SQLite: un fichero por empresa.

mod agentes;
mod ajustes;
mod almacen;
mod articulos;
mod bancos;
mod catalogos;
mod clientes;
mod configuracion;
mod copias;
mod correo;
mod documentos;
mod empresa;
mod fiscal;
mod impresion;
mod proveedores;
mod envios_aeat;
mod verifactu;
mod remesas;
mod variantes;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use factora_app::{Aplicacion, ErrorRepositorio};
use rusqlite::Connection;

macro_rules! migracion {
    ($nombre:literal) => {
        ($nombre, include_str!(concat!("../migraciones/", $nombre, ".sql")))
    };
}

/// Migraciones del esquema. Se registran por nombre en la tabla `_migraciones` y se aplican las
/// que falten en orden de nombre, así que el orden de esta lista (y el de las fusiones de ramas)
/// no importa. Nunca se edita una migración ya publicada: se añade otra.
const MIGRACIONES: &[(&str, &str)] = &[
    migracion!("0001_clientes"),
    migracion!("0002_empresa"),
    migracion!("0003_documentos"),
    migracion!("0004_maestros"),
    migracion!("0005_fiscal"),
    migracion!("0006_bancos_utilidades"),
    migracion!("0008_impresion"),
    migracion!("0009_verifactu"),
    migracion!("0010_correo"),
    migracion!("0011_sepa"),
    migracion!("0012_variantes"),
    migracion!("0013_descuento_cliente"),
    migracion!("0016_recibos_devoluciones"),
    migracion!("0017_envio_aeat"),
    migracion!("0018_indice_rectifica"),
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
    conexion
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS _migraciones (
                 nombre   TEXT PRIMARY KEY,
                 aplicada TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
             )",
        )
        .map_err(error)?;
    let aplicadas: std::collections::HashSet<String> = {
        let mut consulta = conexion.prepare("SELECT nombre FROM _migraciones").map_err(error)?;
        let filas = consulta.query_map([], |f| f.get(0)).map_err(error)?;
        filas.collect::<Result<_, _>>().map_err(error)?
    };
    let mut pendientes: Vec<_> = MIGRACIONES.iter().filter(|(nombre, _)| !aplicadas.contains(*nombre)).collect();
    pendientes.sort();
    for (nombre, sql) in pendientes {
        let tx = conexion.transaction().map_err(error)?;
        tx.execute_batch(sql).map_err(|e| ErrorRepositorio(format!("migración {nombre}: {e}")))?;
        tx.execute("INSERT INTO _migraciones (nombre) VALUES (?1)", [nombre]).map_err(error)?;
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

/// Patrón LIKE «contiene» con los comodines del texto escapados (se usa con `ESCAPE '\'`).
fn patron_like(texto: &str) -> String {
    format!("%{}%", texto.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"))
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
        let aplicadas: i64 = conexion.query_row("SELECT COUNT(*) FROM _migraciones", [], |f| f.get(0)).unwrap();
        assert_eq!(aplicadas as usize, MIGRACIONES.len());
    }

    #[test]
    fn el_listado_de_documentos_usa_el_indice_de_rectificativas() {
        // Sin índice, «¿la rectifica alguien?» recorría toda la tabla por cada fila del listado.
        let base = BaseDatos::en_memoria().unwrap();
        let plan: Vec<String> = base
            .conexion()
            .prepare("EXPLAIN QUERY PLAN SELECT EXISTS (SELECT 1 FROM documentos r WHERE r.rectifica = ?1 AND r.estado <> 'anulado')")
            .unwrap()
            .query_map([1], |f| f.get::<_, String>(3))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(plan.iter().any(|p| p.contains("documentos_rectifica")), "{plan:?}");
    }

    #[test]
    fn todas_las_migraciones_estan_registradas() {
        let directorio = concat!(env!("CARGO_MANIFEST_DIR"), "/migraciones");
        let mut ficheros: Vec<String> = std::fs::read_dir(directorio)
            .unwrap()
            .filter_map(|e| e.unwrap().file_name().to_str()?.strip_suffix(".sql").map(str::to_string))
            .collect();
        ficheros.sort();
        let mut registradas: Vec<String> = MIGRACIONES.iter().map(|(n, _)| n.to_string()).collect();
        registradas.sort();
        assert_eq!(registradas, ficheros);
    }
}
