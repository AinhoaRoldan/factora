//! Ajustes globales de la aplicación: un fichero JSON junto a las empresas (no dentro de una).

use std::path::PathBuf;

use factora_app::{ErrorRepositorio, RepositorioAjustes};
use factora_core::copias_programadas::AjustesCopias;

use crate::AlmacenSqlite;

/// Nombre del fichero de ajustes de las copias programadas, en la carpeta de las empresas.
pub const FICHERO_AJUSTES_COPIAS: &str = "ajustes-copias.json";

fn fallo(e: impl std::fmt::Display) -> ErrorRepositorio {
    ErrorRepositorio(e.to_string())
}

impl AlmacenSqlite {
    fn ruta_ajustes_copias(&self) -> PathBuf {
        self.directorio().join(FICHERO_AJUSTES_COPIAS)
    }
}

impl RepositorioAjustes for AlmacenSqlite {
    fn ajustes_copias(&self) -> Result<AjustesCopias, ErrorRepositorio> {
        let ruta = self.ruta_ajustes_copias();
        match std::fs::read_to_string(&ruta) {
            Ok(texto) => serde_json::from_str(&texto)
                .map_err(|e| fallo(format!("el fichero de ajustes {} no es válido: {e}", ruta.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(AjustesCopias::default()),
            Err(e) => Err(fallo(format!("no se puede leer {}: {e}", ruta.display()))),
        }
    }

    fn guardar_ajustes_copias(&self, ajustes: &AjustesCopias) -> Result<(), ErrorRepositorio> {
        let ruta = self.ruta_ajustes_copias();
        // Se escribe aparte y se renombra: un corte a medias no deja el fichero truncado.
        let parcial = ruta.with_extension("json.parcial");
        std::fs::write(&parcial, serde_json::to_string_pretty(ajustes).map_err(fallo)?).map_err(fallo)?;
        std::fs::rename(&parcial, &ruta).map_err(fallo)
    }
}

#[cfg(test)]
mod tests {
    use factora_core::copias_programadas::FrecuenciaCopia;

    use super::*;

    #[test]
    fn sin_fichero_son_los_de_por_omision_y_se_guardan_aparte_de_las_empresas() {
        let dir = tempfile::tempdir().unwrap();
        let almacen = AlmacenSqlite::new(dir.path()).unwrap();
        assert_eq!(almacen.ajustes_copias().unwrap(), AjustesCopias::default());
        let ajustes = AjustesCopias { activadas: true, frecuencia: FrecuenciaCopia::Semanal, conservar: 3, ..Default::default() };
        almacen.guardar_ajustes_copias(&ajustes).unwrap();
        assert_eq!(almacen.ajustes_copias().unwrap(), ajustes);
        assert!(dir.path().join(FICHERO_AJUSTES_COPIAS).exists());
        // No es una empresa: el listado de empresas no lo ve.
        assert!(factora_app::AlmacenEmpresas::listar(&almacen).unwrap().is_empty());
    }

    #[test]
    fn un_fichero_roto_es_un_error_claro() {
        let dir = tempfile::tempdir().unwrap();
        let almacen = AlmacenSqlite::new(dir.path()).unwrap();
        std::fs::write(dir.path().join(FICHERO_AJUSTES_COPIAS), "{ no es json").unwrap();
        assert!(almacen.ajustes_copias().unwrap_err().0.contains("no es válido"));
    }
}
