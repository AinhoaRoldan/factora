use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::NaiveDateTime;
use factora_app::{AlmacenEmpresas, Aplicacion, ArchivoCopias, ErrorRepositorio, RepositorioAjustes, RepositorioEmpresa};
use factora_core::empresa::{self, DatosEmpresa, ResumenEmpresa};

use crate::BaseDatos;

/// Empresas como ficheros `<codigo>.sqlite` dentro de un directorio.
pub struct AlmacenSqlite {
    directorio: PathBuf,
}

impl AlmacenSqlite {
    pub fn new(directorio: impl Into<PathBuf>) -> Result<Self, ErrorRepositorio> {
        let directorio = directorio.into();
        std::fs::create_dir_all(&directorio).map_err(|e| ErrorRepositorio(e.to_string()))?;
        Ok(Self { directorio })
    }

    pub fn directorio(&self) -> &Path {
        &self.directorio
    }

    pub fn ruta(&self, codigo: &str) -> PathBuf {
        self.directorio.join(format!("{codigo}.sqlite"))
    }

    /// Última escritura en la empresa, en hora local: la más reciente entre el fichero y su diario
    /// WAL (mientras la empresa está abierta, las escrituras van al diario). Se lee de los
    /// metadatos del fichero, sin abrir la base: es barato aunque haya cientos de empresas.
    fn modificada(&self, codigo: &str) -> Option<NaiveDateTime> {
        let base = self.ruta(codigo);
        [base.clone(), PathBuf::from(format!("{}-wal", base.display()))]
            .iter()
            .filter_map(|r| std::fs::metadata(r).and_then(|m| m.modified()).ok())
            .max()
            .map(|t| chrono::DateTime::<chrono::Local>::from(t).naive_local())
    }
}

impl AlmacenEmpresas for AlmacenSqlite {
    fn codigos(&self) -> Result<Vec<String>, ErrorRepositorio> {
        let mut codigos: Vec<String> = std::fs::read_dir(&self.directorio)
            .map_err(|e| ErrorRepositorio(e.to_string()))?
            .filter_map(Result::ok)
            .filter_map(|e| e.file_name().to_str()?.strip_suffix(".sqlite").map(str::to_string))
            .filter(|c| empresa::es_codigo_empresa(c))
            .collect();
        codigos.sort();
        Ok(codigos)
    }

    fn listar(&self) -> Result<Vec<ResumenEmpresa>, ErrorRepositorio> {
        let codigos = self.codigos()?;
        let mut empresas = Vec::with_capacity(codigos.len());
        for codigo in codigos {
            // Antes de abrir: abrir una base en modo WAL crea y borra su diario y falsearía la fecha.
            let modificada = self.modificada(&codigo);
            if let Some(datos) = BaseDatos::abrir(self.ruta(&codigo))?.obtener_empresa()? {
                empresas.push(ResumenEmpresa { modificada, ..datos.resumen() });
            }
        }
        Ok(empresas)
    }

    fn existe(&self, codigo: &str) -> Result<bool, ErrorRepositorio> {
        Ok(self.ruta(codigo).exists())
    }

    fn crear(&self, datos: &DatosEmpresa) -> Result<Aplicacion, ErrorRepositorio> {
        let base = BaseDatos::abrir(self.ruta(&datos.codigo))?;
        base.guardar_empresa(datos)?;
        Ok(Aplicacion::new(Arc::new(base)))
    }

    fn abrir(&self, codigo: &str) -> Result<Aplicacion, ErrorRepositorio> {
        Ok(Aplicacion::new(Arc::new(BaseDatos::abrir(self.ruta(codigo))?)))
    }

    fn copias(&self) -> Option<&dyn ArchivoCopias> {
        Some(self)
    }

    fn ajustes(&self) -> Option<&dyn RepositorioAjustes> {
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use factora_app::GestorEmpresas;

    use super::*;

    #[test]
    fn crea_lista_y_abre_empresas_en_disco() {
        let dir = std::env::temp_dir().join(format!("factora-almacen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let gestor = GestorEmpresas::new(Arc::new(AlmacenSqlite::new(&dir).unwrap()));
        let datos = |nombre: &str| DatosEmpresa {
            nombre: nombre.into(),
            nif: "12345671F".into(),
            ejercicio: 2026,
            ..Default::default()
        };
        gestor.crear(datos("ACME")).unwrap();
        gestor.crear(datos("Beta")).unwrap();
        std::fs::write(dir.join("notas.txt"), "no es una empresa").unwrap();

        let nombres: Vec<_> = gestor.listar().unwrap().into_iter().map(|e| (e.codigo, e.nombre)).collect();
        assert_eq!(nombres, [("00001".into(), "ACME".into()), ("00002".to_string(), "Beta".to_string())]);
        assert_eq!(gestor.abrir("00002").unwrap().empresa.obtener().unwrap().nombre, "Beta");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
