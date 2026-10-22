//! Copias de seguridad (`.factora`: un zip con `manifiesto.json` y `empresa.sqlite`),
//! restauración y optimización.
//!
//! La copia usa la API de *backup* de SQLite sobre la conexión abierta, de modo que es
//! consistente aunque la interfaz y el servidor MCP estén escribiendo (modo WAL). La
//! restauración también escribe a través de SQLite, así que las conexiones abiertas a la
//! empresa ven el contenido restaurado.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use factora_app::{
    ArchivoCopias, DatosCopia, EXTENSION_COPIA, ErrorRepositorio, InfoCopia, InformeOptimizacion, MantenimientoBase,
    ManifiestoCopia,
};
use rusqlite::Connection;
use zip::write::SimpleFileOptions;

use crate::{AlmacenSqlite, BaseDatos, MIGRACIONES, error};

const FORMATO: &str = "factora-copia";
const VERSION_FORMATO: u32 = 1;
const ENTRADA_MANIFIESTO: &str = "manifiesto.json";
const ENTRADA_BASE: &str = "empresa.sqlite";
/// Subdirectorio del almacén donde se guardan las copias si no se indica otro destino.
pub const DIRECTORIO_COPIAS: &str = "copias";

fn fallo(e: impl std::fmt::Display) -> ErrorRepositorio {
    ErrorRepositorio(e.to_string())
}

/// Fichero temporal junto a `ruta` (mismo disco, para poder renombrarlo).
fn temporal(ruta: &Path, sufijo: &str) -> PathBuf {
    let nombre = ruta.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    ruta.with_file_name(format!(".{nombre}.{}.{sufijo}", std::process::id()))
}

fn borrar_sqlite(ruta: &Path) {
    for sufijo in ["", "-wal", "-shm", "-journal"] {
        let _ = std::fs::remove_file(format!("{}{sufijo}", ruta.display()));
    }
}

fn nombre_copia(datos: &DatosCopia) -> String {
    let momento = datos.creada.format("%Y%m%d-%H%M%S");
    let marca = if datos.programada { "-programada" } else { "" };
    match datos.ejercicio {
        Some(e) => format!("{}-ejercicio-{e}-{momento}{marca}.{EXTENSION_COPIA}", datos.empresa.codigo),
        None => format!("{}-{momento}{marca}.{EXTENSION_COPIA}", datos.empresa.codigo),
    }
}

/// Primer nombre libre: el automático lleva la hora al segundo, así que dos copias seguidas de la
/// misma empresa (a mano y programada, o en un mismo segundo) llegarían a coincidir y la segunda
/// pisaría a la primera. Se añade `-2`, `-3`… antes de la extensión.
fn sin_pisar(ruta: PathBuf) -> PathBuf {
    if !ruta.exists() {
        return ruta;
    }
    let base = ruta.with_extension("");
    (2..)
        .map(|n| PathBuf::from(format!("{}-{n}.{EXTENSION_COPIA}", base.display())))
        .find(|candidata| !candidata.exists())
        .expect("hay algún nombre libre")
}

/// Ruta final de la copia: un fichero, o un nombre automático dentro de un directorio.
fn ruta_destino(destino: Option<&Path>, por_omision: Option<PathBuf>, datos: &DatosCopia) -> Result<PathBuf, ErrorRepositorio> {
    let ruta = match destino {
        None => sin_pisar(por_omision.ok_or_else(|| fallo("indica dónde guardar la copia"))?.join(nombre_copia(datos))),
        Some(d) if d.is_dir() || d.to_string_lossy().ends_with(std::path::MAIN_SEPARATOR) => sin_pisar(d.join(nombre_copia(datos))),
        Some(d) if d.extension().is_none() => d.with_extension(EXTENSION_COPIA),
        Some(d) => d.to_path_buf(),
    };
    if let Some(padre) = ruta.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(padre).map_err(|e| fallo(format!("no se puede crear {}: {e}", padre.display())))?;
    }
    Ok(ruta)
}

fn escribir_zip(ruta: &Path, manifiesto: &ManifiestoCopia, base: &Path) -> Result<(), ErrorRepositorio> {
    let parcial = temporal(ruta, "parcial");
    let resultado = (|| -> Result<(), ErrorRepositorio> {
        let mut zip = zip::ZipWriter::new(File::create(&parcial).map_err(fallo)?);
        let opciones = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        zip.start_file(ENTRADA_MANIFIESTO, opciones).map_err(fallo)?;
        zip.write_all(serde_json::to_string_pretty(manifiesto).map_err(fallo)?.as_bytes()).map_err(fallo)?;
        zip.start_file(ENTRADA_BASE, opciones.large_file(true)).map_err(fallo)?;
        std::io::copy(&mut File::open(base).map_err(fallo)?, &mut zip).map_err(fallo)?;
        zip.finish().map_err(fallo)?.sync_all().map_err(fallo)?;
        std::fs::rename(&parcial, ruta).map_err(fallo)
    })();
    if resultado.is_err() {
        let _ = std::fs::remove_file(&parcial);
    }
    resultado
}

fn leer_manifiesto(ruta: &Path) -> Result<InfoCopia, ErrorRepositorio> {
    let no_valida = |motivo: String| fallo(format!("{} no es una copia de Factora válida: {motivo}", ruta.display()));
    let fichero = File::open(ruta).map_err(|e| fallo(format!("no se puede abrir {}: {e}", ruta.display())))?;
    let tamano = fichero.metadata().map_err(fallo)?.len();
    let mut zip = zip::ZipArchive::new(fichero).map_err(|e| no_valida(e.to_string()))?;
    let mut texto = String::new();
    zip.by_name(ENTRADA_MANIFIESTO)
        .map_err(|e| no_valida(e.to_string()))?
        .read_to_string(&mut texto)
        .map_err(|e| no_valida(e.to_string()))?;
    let manifiesto: ManifiestoCopia = serde_json::from_str(&texto).map_err(|e| no_valida(e.to_string()))?;
    if manifiesto.formato != FORMATO || manifiesto.version_formato > VERSION_FORMATO {
        return Err(no_valida(format!("formato {} {}", manifiesto.formato, manifiesto.version_formato)));
    }
    zip.by_name(ENTRADA_BASE).map_err(|e| no_valida(e.to_string()))?;
    Ok(InfoCopia { ruta: ruta.display().to_string(), tamano, manifiesto })
}

fn tamano(conexion: &Connection) -> rusqlite::Result<u64> {
    let paginas: i64 = conexion.pragma_query_value(None, "page_count", |f| f.get(0))?;
    let pagina: i64 = conexion.pragma_query_value(None, "page_size", |f| f.get(0))?;
    Ok((paginas * pagina).unsigned_abs())
}

fn integridad(conexion: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut consulta = conexion.prepare("PRAGMA integrity_check")?;
    consulta.query_map([], |f| f.get(0))?.collect()
}

impl MantenimientoBase for BaseDatos {
    fn exportar_copia(&self, destino: Option<&Path>, datos: &DatosCopia) -> Result<InfoCopia, ErrorRepositorio> {
        let por_omision = self.ruta.as_deref().and_then(Path::parent).map(|d| d.join(DIRECTORIO_COPIAS));
        let ruta = ruta_destino(destino, por_omision, datos)?;
        let base = temporal(&ruta, "sqlite");
        let resultado = (|| -> Result<InfoCopia, ErrorRepositorio> {
            self.conexion().backup(rusqlite::MAIN_DB, &base, None).map_err(error)?;
            let copia = Connection::open(&base).map_err(error)?;
            // Un único fichero autocontenido, sin diario WAL.
            copia.pragma_update_and_check(None, "journal_mode", "DELETE", |f| f.get::<_, String>(0)).map_err(error)?;
            // Versión del esquema = número de migraciones aplicadas (registradas por nombre).
            let version_esquema = copia.query_row("SELECT COUNT(*) FROM _migraciones", [], |f| f.get::<_, u32>(0)).map_err(error)?;
            drop(copia);
            let manifiesto = ManifiestoCopia {
                formato: FORMATO.into(),
                version_formato: VERSION_FORMATO,
                version_aplicacion: env!("CARGO_PKG_VERSION").into(),
                version_esquema,
                creada: datos.creada,
                empresa: datos.empresa.clone(),
                ejercicio: datos.ejercicio,
                programada: datos.programada,
            };
            escribir_zip(&ruta, &manifiesto, &base)?;
            leer_manifiesto(&ruta)
        })();
        borrar_sqlite(&base);
        resultado
    }

    fn optimizar(&self) -> Result<InformeOptimizacion, ErrorRepositorio> {
        let conexion = self.conexion();
        let tamano_antes = tamano(&conexion).map_err(error)?;
        let paginas_libres = conexion.pragma_query_value(None, "freelist_count", |f| f.get::<_, i64>(0)).map_err(error)?.unsigned_abs();
        let mensajes = integridad(&conexion).map_err(error)?;
        let integra = mensajes == ["ok"];
        // Con la base dañada no se compacta: primero hay que restaurar una copia.
        if integra {
            conexion.execute_batch("ANALYZE; PRAGMA optimize; VACUUM;").map_err(error)?;
            conexion.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())).map_err(error)?;
        }
        Ok(InformeOptimizacion { integra, mensajes, tamano_antes, tamano_despues: tamano(&conexion).map_err(error)?, paginas_libres })
    }
}

impl ArchivoCopias for AlmacenSqlite {
    fn leer_copia(&self, origen: &Path) -> Result<InfoCopia, ErrorRepositorio> {
        leer_manifiesto(origen)
    }

    fn listar_copias(&self, directorio: Option<&Path>) -> Result<Vec<InfoCopia>, ErrorRepositorio> {
        let directorio = directorio.map_or_else(|| self.directorio().join(DIRECTORIO_COPIAS), Path::to_path_buf);
        let Ok(entradas) = std::fs::read_dir(&directorio) else { return Ok(Vec::new()) };
        let mut copias: Vec<InfoCopia> = entradas
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == EXTENSION_COPIA || x == "zip"))
            .filter_map(|p| leer_manifiesto(&p).ok())
            .collect();
        // A igual hora, la de nombre más largo es posterior (`…-2.factora` tras `….factora`).
        copias.sort_by(|a, b| {
            b.manifiesto.creada.cmp(&a.manifiesto.creada).then_with(|| (b.ruta.len(), &b.ruta).cmp(&(a.ruta.len(), &a.ruta)))
        });
        Ok(copias)
    }

    fn borrar_copia_programada(&self, ruta: &Path) -> Result<(), ErrorRepositorio> {
        let directorio = self.directorio().join(DIRECTORIO_COPIAS);
        if ruta.parent() != Some(directorio.as_path()) {
            return Err(fallo(format!("{} no está en la carpeta de copias: no se borra", ruta.display())));
        }
        if !leer_manifiesto(ruta)?.manifiesto.programada {
            return Err(fallo(format!("{} no es una copia programada: no se borra", ruta.display())));
        }
        std::fs::remove_file(ruta).map_err(|e| fallo(format!("no se puede borrar {}: {e}", ruta.display())))
    }

    fn restaurar_copia(&self, origen: &Path, codigo: &str) -> Result<(), ErrorRepositorio> {
        let info = leer_manifiesto(origen)?;
        if info.manifiesto.version_esquema as usize > MIGRACIONES.len() {
            return Err(fallo("la copia es de una versión más reciente de Factora: actualiza el programa"));
        }
        let destino = self.ruta(codigo);
        let extraida = temporal(&destino, "restaurando");
        let resultado = (|| -> Result<(), ErrorRepositorio> {
            let mut zip = zip::ZipArchive::new(File::open(origen).map_err(fallo)?).map_err(fallo)?;
            std::io::copy(&mut zip.by_name(ENTRADA_BASE).map_err(fallo)?, &mut File::create(&extraida).map_err(fallo)?)
                .map_err(fallo)?;
            let copia = Connection::open(&extraida).map_err(error)?;
            let mensajes = integridad(&copia).map_err(|e| fallo(format!("la copia está dañada: {e}")))?;
            if mensajes != ["ok"] {
                return Err(fallo(format!("la copia está dañada: {}", mensajes.join("; "))));
            }
            // El código identifica el fichero: la empresa restaurada adopta el de destino.
            copia.execute("UPDATE empresa SET codigo = ?1", [codigo]).map_err(error)?;
            drop(copia);
            let mut conexion = Connection::open(&destino).map_err(error)?;
            conexion.busy_timeout(std::time::Duration::from_secs(5)).map_err(error)?;
            conexion.restore(rusqlite::MAIN_DB, &extraida, None::<fn(rusqlite::backup::Progress)>).map_err(error)?;
            drop(conexion);
            // Aplica las migraciones que falten si la copia es de una versión anterior.
            BaseDatos::abrir(&destino).map(drop)
        })();
        borrar_sqlite(&extraida);
        resultado
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use factora_app::{GestorEmpresas, OpcionesRestauracion, RepositorioClientes};
    use factora_core::cliente::DatosCliente;
    use factora_core::empresa::DatosEmpresa;

    use super::*;

    fn gestor(dir: &Path) -> GestorEmpresas {
        GestorEmpresas::new(Arc::new(AlmacenSqlite::new(dir).unwrap()))
    }

    fn empresa(nombre: &str) -> DatosEmpresa {
        DatosEmpresa { nombre: nombre.into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() }
    }

    #[test]
    fn copia_en_caliente_listado_y_restauracion_como_empresa_nueva_o_encima() {
        let dir = tempfile::tempdir().unwrap();
        let gestor = gestor(dir.path());
        let app = gestor.crear(empresa("ACME")).unwrap();
        app.clientes.crear(DatosCliente { nombre: "Antes de la copia".into(), ..Default::default() }).unwrap();

        // Otra conexión abierta escribiendo a la vez (como la interfaz y el MCP).
        let otra = BaseDatos::abrir(dir.path().join("00001.sqlite")).unwrap();
        let info = app.mantenimiento.hacer_copia(None).unwrap();
        otra.insertar(&DatosCliente { codigo: "000002".into(), nombre: "Después".into(), tarifa: 1, ..Default::default() }).unwrap();
        assert!(info.ruta.contains("/copias/00001-"), "{}", info.ruta);
        assert!(info.ruta.ends_with(".factora"));
        assert_eq!(info.manifiesto.empresa.nombre, "ACME");
        assert_eq!(info.manifiesto.version_esquema as usize, MIGRACIONES.len());
        assert!(info.tamano > 0);

        let copias = gestor.listar_copias(None).unwrap();
        assert_eq!(copias.len(), 1);
        assert_eq!(gestor.leer_copia(&info.ruta).unwrap(), copias[0]);

        // Como empresa nueva: código siguiente libre.
        let nueva = gestor
            .restaurar_copia(&OpcionesRestauracion { origen: info.ruta.clone(), codigo: String::new(), sobrescribir: false })
            .unwrap();
        assert_eq!(nueva.empresa.obtener().unwrap().codigo, "00002");
        assert_eq!(nueva.clientes.listar("").unwrap().len(), 1);

        // Encima de la existente: exige confirmación y las conexiones abiertas ven lo restaurado.
        let encima = OpcionesRestauracion { origen: info.ruta.clone(), codigo: "00001".into(), sobrescribir: false };
        assert!(matches!(gestor.restaurar_copia(&encima), Err(factora_app::ErrorApp::NoPermitido { .. })));
        assert_eq!(app.clientes.listar("").unwrap().len(), 2);
        gestor.restaurar_copia(&OpcionesRestauracion { sobrescribir: true, ..encima }).unwrap();
        assert_eq!(app.clientes.listar("").unwrap().len(), 1, "la conexión abierta ve la copia restaurada");
        assert_eq!(app.empresa.obtener().unwrap().codigo, "00001");
    }

    #[test]
    fn destino_explicito_y_copias_no_validas() {
        let dir = tempfile::tempdir().unwrap();
        let gestor = gestor(dir.path());
        let app = gestor.crear(empresa("ACME")).unwrap();
        let fichero = dir.path().join("fuera").join("mi copia");
        let info = app.mantenimiento.hacer_copia(Some(fichero.to_str().unwrap())).unwrap();
        assert!(info.ruta.ends_with("mi copia.factora"));
        let en_directorio = app.mantenimiento.hacer_copia(Some(dir.path().join("fuera").to_str().unwrap())).unwrap();
        assert!(en_directorio.ruta.contains("00001-"));
        assert_eq!(gestor.listar_copias(Some(dir.path().join("fuera").to_str().unwrap())).unwrap().len(), 2);

        let falsa = dir.path().join("falsa.factora");
        std::fs::write(&falsa, "no es un zip").unwrap();
        let error = gestor.leer_copia(falsa.to_str().unwrap()).unwrap_err();
        assert!(error.to_string().contains("no es una copia de Factora válida"), "{error}");
        assert!(gestor.restaurar_copia(&OpcionesRestauracion { origen: falsa.display().to_string(), ..Default::default() }).is_err());
        assert_eq!(gestor.listar().unwrap().len(), 1, "una restauración fallida no crea empresas");
    }

    #[test]
    fn optimizar_compacta_y_comprueba_la_integridad() {
        let base = BaseDatos::en_memoria().unwrap();
        for i in 0..200 {
            base.insertar(&DatosCliente { codigo: format!("{i:06}"), nombre: "x".repeat(500), tarifa: 1, ..Default::default() }).unwrap();
        }
        for c in base.listar("").unwrap() {
            base.borrar(c.id).unwrap();
        }
        let informe = base.optimizar().unwrap();
        assert!(informe.integra);
        assert_eq!(informe.mensajes, ["ok"]);
        assert!(informe.paginas_libres > 0);
        assert!(informe.tamano_despues < informe.tamano_antes, "{informe:?}");
    }
}
