//! Almacén de certificados en un directorio: `<huella>.p12` (el fichero original, cifrado con
//! su contraseña) y `<huella>.json` (sus datos públicos, para listarlos sin la contraseña).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use factora_app::{ArchivoCertificados, ErrorRepositorio, FicheroPorImportar, IndiceUsos};
use factora_core::certificado::DatosCertificado;

pub struct ArchivoEnDisco {
    directorio: PathBuf,
}

fn error(e: impl ToString) -> ErrorRepositorio {
    ErrorRepositorio(e.to_string())
}

impl ArchivoEnDisco {
    pub fn new(directorio: impl Into<PathBuf>) -> Result<Self, ErrorRepositorio> {
        let directorio = directorio.into();
        fs::create_dir_all(&directorio).map_err(error)?;
        solo_propietario(&directorio, 0o700)?;
        Ok(Self { directorio })
    }

    pub fn directorio(&self) -> &Path {
        &self.directorio
    }

    fn ruta(&self, huella: &str, extension: &str) -> Result<PathBuf, ErrorRepositorio> {
        if huella.is_empty() || !huella.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(error("huella de certificado no válida"));
        }
        Ok(self.directorio.join(format!("{}.{extension}", huella.to_lowercase())))
    }

    /// Escribe en un temporal y lo renombra: un corte no deja el fichero a medias.
    fn escribir(&self, ruta: &Path, datos: &[u8]) -> Result<(), ErrorRepositorio> {
        let temporal = ruta.with_extension("tmp");
        let mut fichero = abrir_privado(&temporal)?;
        fichero.write_all(datos).and_then(|_| fichero.sync_all()).map_err(error)?;
        fs::rename(&temporal, ruta).map_err(error)
    }
}

#[cfg(unix)]
fn abrir_privado(ruta: &Path) -> Result<fs::File, ErrorRepositorio> {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(ruta).map_err(error)
}

#[cfg(not(unix))]
fn abrir_privado(ruta: &Path) -> Result<fs::File, ErrorRepositorio> {
    fs::File::create(ruta).map_err(error)
}

#[cfg(unix)]
fn solo_propietario(ruta: &Path, modo: u32) -> Result<(), ErrorRepositorio> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(ruta, fs::Permissions::from_mode(modo)).map_err(error)
}

#[cfg(not(unix))]
fn solo_propietario(_: &Path, _: u32) -> Result<(), ErrorRepositorio> {
    Ok(())
}

impl ArchivoCertificados for ArchivoEnDisco {
    fn guardar(&self, datos: &DatosCertificado, pkcs12: &[u8]) -> Result<(), ErrorRepositorio> {
        let json = serde_json::to_vec_pretty(datos).map_err(error)?;
        self.escribir(&self.ruta(&datos.huella, "p12")?, pkcs12)?;
        self.escribir(&self.ruta(&datos.huella, "json")?, &json)
    }

    fn listar(&self) -> Result<Vec<DatosCertificado>, ErrorRepositorio> {
        let mut lista = Vec::new();
        for entrada in fs::read_dir(&self.directorio).map_err(error)? {
            let ruta = entrada.map_err(error)?.path();
            if ruta.extension().is_some_and(|e| e == "json") && ruta.with_extension("p12").exists() {
                let datos: DatosCertificado = serde_json::from_slice(&fs::read(&ruta).map_err(error)?).map_err(error)?;
                lista.push(datos);
            }
        }
        Ok(lista)
    }

    fn pkcs12(&self, huella: &str) -> Result<Option<Vec<u8>>, ErrorRepositorio> {
        let ruta = self.ruta(huella, "p12")?;
        if !ruta.exists() {
            return Ok(None);
        }
        fs::read(ruta).map(Some).map_err(error)
    }

    fn borrar(&self, huella: &str) -> Result<bool, ErrorRepositorio> {
        let p12 = self.ruta(huella, "p12")?;
        if !p12.exists() {
            return Ok(false);
        }
        fs::remove_file(p12).map_err(error)?;
        let _ = fs::remove_file(self.ruta(huella, "json")?);
        Ok(true)
    }

    fn leer_usos(&self) -> Result<Option<IndiceUsos>, ErrorRepositorio> {
        let ruta = self.directorio.join(FICHERO_USOS);
        if !ruta.exists() {
            return Ok(None);
        }
        // Un índice estropeado se trata como inexistente: se reconstruye.
        Ok(serde_json::from_slice(&fs::read(ruta).map_err(error)?).ok())
    }

    fn guardar_usos(&self, usos: &IndiceUsos) -> Result<(), ErrorRepositorio> {
        let json = serde_json::to_vec_pretty(usos).map_err(error)?;
        self.escribir(&self.directorio.join(FICHERO_USOS), &json)
    }
}

/// Índice de empresas que usan cada certificado. No tiene `.p12` hermano, así que `listar` lo ignora.
const FICHERO_USOS: &str = "usos.json";

/// Más de esto no es un certificado: se informa como ilegible sin leerlo entero.
const MAXIMO_BYTES: u64 = 2 * 1024 * 1024;

/// Lee los .p12 y .pfx de una carpeta (sin entrar en subcarpetas), ordenados por nombre. Un
/// fichero que no se pueda leer o sea enorme se entrega vacío: el importador lo contará como ilegible.
pub fn leer_carpeta(carpeta: &Path) -> Result<Vec<FicheroPorImportar>, ErrorRepositorio> {
    let mut rutas: Vec<PathBuf> = fs::read_dir(carpeta)
        .map_err(|e| error(format!("no se puede leer la carpeta {}: {e}", carpeta.display())))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|r| r.is_file())
        .filter(|r| r.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("p12") || e.eq_ignore_ascii_case("pfx")))
        .collect();
    rutas.sort();
    Ok(rutas
        .into_iter()
        .map(|r| {
            let pequeno = fs::metadata(&r).is_ok_and(|m| m.len() <= MAXIMO_BYTES);
            let contenido = if pequeno { fs::read(&r).unwrap_or_default() } else { Vec::new() };
            FicheroPorImportar { ruta: r.to_string_lossy().into_owned(), contenido }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn datos(huella: &str) -> DatosCertificado {
        DatosCertificado {
            huella: huella.into(),
            titular: "PRUEBA".into(),
            nif_titular: None,
            entidad: None,
            nif_entidad: None,
            emisor: "AC".into(),
            numero_serie: "01".into(),
            valido_desde: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            valido_hasta: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            autenticacion_cliente: true,
        }
    }

    #[test]
    fn guarda_lista_lee_y_borra() {
        let dir = tempfile::tempdir().unwrap();
        let archivo = ArchivoEnDisco::new(dir.path().join("certificados")).unwrap();
        archivo.guardar(&datos("ab01"), b"p12").unwrap();
        assert_eq!(archivo.listar().unwrap(), [datos("ab01")]);
        assert_eq!(archivo.pkcs12("ab01").unwrap().unwrap(), b"p12");
        assert_eq!(archivo.pkcs12("cd02").unwrap(), None);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo(archivo.directorio()), 0o700);
            assert_eq!(modo(&archivo.directorio().join("ab01.p12")), 0o600);
        }
        assert!(archivo.borrar("ab01").unwrap());
        assert!(!archivo.borrar("ab01").unwrap());
        assert!(archivo.listar().unwrap().is_empty());
    }

    #[test]
    fn el_indice_de_usos_se_guarda_aparte_y_no_se_lista_como_certificado() {
        let dir = tempfile::tempdir().unwrap();
        let archivo = ArchivoEnDisco::new(dir.path()).unwrap();
        assert_eq!(archivo.leer_usos().unwrap(), None);
        let usos = IndiceUsos::from([("ab01".to_string(), ["00001".to_string(), "00002".to_string()].into())]);
        archivo.guardar_usos(&usos).unwrap();
        assert_eq!(archivo.leer_usos().unwrap(), Some(usos));
        assert!(archivo.listar().unwrap().is_empty());
        fs::write(dir.path().join("usos.json"), b"{ roto").unwrap();
        assert_eq!(archivo.leer_usos().unwrap(), None, "un índice roto se reconstruye");
    }

    #[test]
    fn lee_solo_los_p12_y_pfx_de_una_carpeta() {
        let dir = tempfile::tempdir().unwrap();
        for (nombre, datos) in [("b.P12", "uno"), ("a.pfx", "dos"), ("c.txt", "no"), ("d.p12.bak", "no")] {
            fs::write(dir.path().join(nombre), datos).unwrap();
        }
        fs::create_dir(dir.path().join("sub.p12")).unwrap();
        let ficheros = leer_carpeta(dir.path()).unwrap();
        let nombres: Vec<_> = ficheros.iter().map(|f| Path::new(&f.ruta).file_name().unwrap().to_str().unwrap().to_string()).collect();
        assert_eq!(nombres, ["a.pfx", "b.P12"]);
        assert_eq!(ficheros[0].contenido, b"dos");
        assert!(leer_carpeta(&dir.path().join("no-existe")).is_err());
    }

    #[test]
    fn rechaza_huellas_que_no_son_hexadecimales() {
        let dir = tempfile::tempdir().unwrap();
        let archivo = ArchivoEnDisco::new(dir.path()).unwrap();
        assert!(archivo.pkcs12("../otro").is_err());
        assert!(archivo.guardar(&datos("../../x"), b"p12").is_err());
    }
}
