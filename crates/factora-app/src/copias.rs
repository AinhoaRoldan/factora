//! Copias de seguridad, restauración y optimización de la base de datos de una empresa.
//!
//! **Diferencia intencionada** con FactuCont: la copia se hace en caliente (sin cerrar el
//! programa) y la restauración puede crear una empresa nueva en lugar de sobrescribir.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::NaiveDateTime;
use factora_core::empresa::{self, ResumenEmpresa};
use serde::{Deserialize, Serialize};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reloj::Reloj;
use crate::{Aplicacion, GestorEmpresas, RepositorioEmpresa};

/// Extensión de los ficheros de copia (un zip con la base de datos y un manifiesto).
pub const EXTENSION_COPIA: &str = "factora";

/// Lo que el caso de uso sabe de una copia antes de hacerla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatosCopia {
    pub empresa: ResumenEmpresa,
    pub creada: NaiveDateTime,
    /// Ejercicio archivado con esta copia, si se hizo al archivarlo.
    pub ejercicio: Option<i32>,
    /// La hizo la copia automática programada (y es la única que se poda sola).
    pub programada: bool,
}

/// Metadatos guardados dentro de cada copia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ManifiestoCopia {
    pub formato: String,
    pub version_formato: u32,
    pub version_aplicacion: String,
    /// Número de migraciones aplicadas a la base copiada (tabla `_migraciones`).
    pub version_esquema: u32,
    pub creada: NaiveDateTime,
    pub empresa: ResumenEmpresa,
    #[serde(default)]
    pub ejercicio: Option<i32>,
    /// La hizo la copia automática programada: solo estas se poda al pasar de las que se conservan.
    #[serde(default)]
    pub programada: bool,
}

/// Fichero de copia y su manifiesto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InfoCopia {
    pub ruta: String,
    /// Bytes del fichero de copia.
    pub tamano: u64,
    pub manifiesto: ManifiestoCopia,
}

/// Resultado de optimizar la base de datos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeOptimizacion {
    /// `PRAGMA integrity_check` sin errores.
    pub integra: bool,
    /// Mensajes de la comprobación de integridad («ok» si no hay problemas).
    pub mensajes: Vec<String>,
    pub tamano_antes: u64,
    pub tamano_despues: u64,
    /// Páginas libres recuperadas por VACUUM.
    pub paginas_libres: u64,
}

/// Puerto: mantenimiento de la base de datos de la empresa abierta.
pub trait MantenimientoBase: Send + Sync {
    /// Copia consistente de la base abierta (aunque haya otras conexiones escribiendo).
    /// `destino` puede ser un fichero o un directorio; `None` = directorio de copias por omisión.
    fn exportar_copia(&self, destino: Option<&Path>, datos: &DatosCopia) -> Result<InfoCopia, ErrorRepositorio>;
    /// Comprueba la integridad, compacta (VACUUM) y actualiza las estadísticas (ANALYZE).
    fn optimizar(&self) -> Result<InformeOptimizacion, ErrorRepositorio>;
}

/// Puerto: lectura y restauración de ficheros de copia en un almacén de empresas.
pub trait ArchivoCopias: Send + Sync {
    fn leer_copia(&self, origen: &Path) -> Result<InfoCopia, ErrorRepositorio>;
    /// Copias de un directorio (`None` = el de copias por omisión), de la más reciente a la más antigua.
    fn listar_copias(&self, directorio: Option<&Path>) -> Result<Vec<InfoCopia>, ErrorRepositorio>;
    /// Sustituye (o crea) la empresa `codigo` con el contenido de la copia.
    fn restaurar_copia(&self, origen: &Path, codigo: &str) -> Result<(), ErrorRepositorio>;
    /// Borra una copia **programada** del directorio de copias por omisión. Nunca borra otra cosa:
    /// el adaptador rechaza las copias hechas a mano, las de archivar un ejercicio y los ficheros
    /// de fuera de ese directorio.
    fn borrar_copia_programada(&self, _ruta: &Path) -> Result<(), ErrorRepositorio> {
        Err(ErrorRepositorio("este almacén no permite borrar copias".into()))
    }
}

/// Copias y optimización de la empresa abierta.
#[derive(Clone)]
pub struct ServicioMantenimiento {
    base: Arc<dyn MantenimientoBase>,
    empresa: Arc<dyn RepositorioEmpresa>,
    reloj: Arc<dyn Reloj>,
}

impl ServicioMantenimiento {
    pub fn new(base: Arc<dyn MantenimientoBase>, empresa: Arc<dyn RepositorioEmpresa>, reloj: Arc<dyn Reloj>) -> Self {
        Self { base, empresa, reloj }
    }

    /// Hace una copia de seguridad de la empresa abierta.
    pub fn hacer_copia(&self, destino: Option<&str>) -> Result<InfoCopia, ErrorApp> {
        self.copia(destino, None)
    }

    /// Copia de la copia automática programada, en el directorio de copias por omisión.
    pub(crate) fn hacer_copia_programada(&self) -> Result<InfoCopia, ErrorApp> {
        self.copia_con(None, None, true)
    }

    pub(crate) fn copia(&self, destino: Option<&str>, ejercicio: Option<i32>) -> Result<InfoCopia, ErrorApp> {
        self.copia_con(destino, ejercicio, false)
    }

    fn copia_con(&self, destino: Option<&str>, ejercicio: Option<i32>, programada: bool) -> Result<InfoCopia, ErrorApp> {
        let empresa = self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })?;
        let datos = DatosCopia { empresa: empresa.resumen(), creada: self.reloj.ahora().naive_local(), ejercicio, programada };
        let destino = destino.map(str::trim).filter(|d| !d.is_empty()).map(PathBuf::from);
        Ok(self.base.exportar_copia(destino.as_deref(), &datos)?)
    }

    pub fn optimizar(&self) -> Result<InformeOptimizacion, ErrorApp> {
        Ok(self.base.optimizar()?)
    }
}

/// Cómo restaurar una copia.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesRestauracion {
    /// Fichero de copia.
    pub origen: String,
    /// Empresa de destino; vacío = una empresa nueva con el siguiente código libre.
    pub codigo: String,
    /// Confirmación para sustituir una empresa existente (sus datos actuales se pierden).
    pub sobrescribir: bool,
}

impl GestorEmpresas {
    pub(crate) fn archivo_copias(&self) -> Result<&dyn ArchivoCopias, ErrorApp> {
        self.almacen.copias().ok_or_else(|| ErrorApp::NoPermitido { mensaje: "este almacén de empresas no admite copias".into() })
    }

    pub fn listar_copias(&self, directorio: Option<&str>) -> Result<Vec<InfoCopia>, ErrorApp> {
        let directorio = directorio.map(str::trim).filter(|d| !d.is_empty()).map(Path::new);
        Ok(self.archivo_copias()?.listar_copias(directorio)?)
    }

    pub fn leer_copia(&self, origen: &str) -> Result<InfoCopia, ErrorApp> {
        Ok(self.archivo_copias()?.leer_copia(Path::new(origen.trim()))?)
    }

    /// Restaura una copia y deja abierta la empresa restaurada.
    pub fn restaurar_copia(&self, opciones: &OpcionesRestauracion) -> Result<Aplicacion, ErrorApp> {
        let archivo = self.archivo_copias()?;
        let origen = Path::new(opciones.origen.trim());
        archivo.leer_copia(origen)?;
        let codigo = match opciones.codigo.trim() {
            "" => self.siguiente_codigo()?,
            c if empresa::es_codigo_empresa(c) => c.to_string(),
            _ => {
                return Err(ErrorApp::Validacion {
                    errores: vec![factora_core::validacion::ErrorCampo { campo: "codigo", mensaje: "debe tener 5 dígitos".into() }],
                });
            }
        };
        if self.almacen.existe(&codigo)? && !opciones.sobrescribir {
            return Err(ErrorApp::NoPermitido {
                mensaje: format!("la empresa {codigo} ya existe: confirma que quieres sobrescribirla"),
            });
        }
        archivo.restaurar_copia(origen, &codigo)?;
        self.empresa_nueva();
        Ok(self.almacen.abrir(&codigo)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pruebas::{app_y_repositorios, fecha};

    #[test]
    fn la_copia_lleva_empresa_y_marca_de_tiempo() {
        let (app, repos) = app_y_repositorios();
        let info = app.mantenimiento.hacer_copia(Some("  /copias/acme.factora ")).unwrap();
        assert_eq!(info.ruta, "/copias/acme.factora");
        let hecha = repos.copias.lock().unwrap()[0].clone();
        assert_eq!(hecha.0.as_deref(), Some(Path::new("/copias/acme.factora")));
        assert_eq!(hecha.1.empresa.codigo, "00001");
        assert_eq!(hecha.1.creada, fecha(20, 10).and_hms_opt(12, 0, 0).unwrap());
        assert_eq!(hecha.1.ejercicio, None);
        app.mantenimiento.hacer_copia(Some(" ")).unwrap();
        assert_eq!(repos.copias.lock().unwrap()[1].0, None, "vacío = directorio por omisión");
        assert!(app.mantenimiento.optimizar().unwrap().integra);
    }
}
