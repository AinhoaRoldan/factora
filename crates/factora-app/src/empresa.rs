use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use factora_core::empresa::{self, DatosEmpresa, ResumenEmpresa};

use crate::copias::ArchivoCopias;
use crate::error::{ErrorApp, ErrorRepositorio};
use crate::{Aplicacion, ClienteAeat, EnviadorCorreo, GestorCertificados, Maquetador};

/// Puerto: datos de la empresa abierta (uno por base de datos).
pub trait RepositorioEmpresa: Send + Sync {
    fn obtener_empresa(&self) -> Result<Option<DatosEmpresa>, ErrorRepositorio>;
    fn guardar_empresa(&self, datos: &DatosEmpresa) -> Result<(), ErrorRepositorio>;
}

/// Casos de uso sobre los datos de la empresa abierta.
#[derive(Clone)]
pub struct ServicioEmpresa {
    repositorio: Arc<dyn RepositorioEmpresa>,
}

impl ServicioEmpresa {
    pub fn new(repositorio: Arc<dyn RepositorioEmpresa>) -> Self {
        Self { repositorio }
    }

    pub fn obtener(&self) -> Result<DatosEmpresa, ErrorApp> {
        self.repositorio.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })
    }

    /// Actualiza los datos; el código no cambia porque identifica el fichero de la empresa.
    pub fn actualizar(&self, mut datos: DatosEmpresa) -> Result<DatosEmpresa, ErrorApp> {
        datos.codigo = self.obtener()?.codigo;
        let datos = datos.validar()?;
        self.repositorio.guardar_empresa(&datos)?;
        Ok(datos)
    }
}

/// Puerto: almacén de empresas (un fichero por empresa en un directorio, en SQLite).
pub trait AlmacenEmpresas: Send + Sync {
    fn listar(&self) -> Result<Vec<ResumenEmpresa>, ErrorRepositorio>;
    fn existe(&self, codigo: &str) -> Result<bool, ErrorRepositorio>;
    /// Crea la empresa con sus datos (ya validados) y la deja abierta.
    fn crear(&self, datos: &DatosEmpresa) -> Result<Aplicacion, ErrorRepositorio>;
    fn abrir(&self, codigo: &str) -> Result<Aplicacion, ErrorRepositorio>;
    /// Copias de seguridad de las empresas del almacén, si las admite.
    fn copias(&self) -> Option<&dyn ArchivoCopias> {
        None
    }
}

/// Alta, listado y apertura de empresas.
#[derive(Clone)]
pub struct GestorEmpresas {
    pub(crate) almacen: Arc<dyn AlmacenEmpresas>,
    maquetador: Option<Arc<dyn Maquetador>>,
    enviador: Option<Arc<dyn EnviadorCorreo>>,
    envio_aeat: Option<(GestorCertificados, Arc<dyn ClienteAeat>)>,
    /// Sube cada vez que aparece una empresa nueva (alta, importación, restauración): quien guarda
    /// la lista de empresas sabe así cuándo ya no vale.
    generacion: Arc<AtomicU64>,
}

impl GestorEmpresas {
    pub fn new(almacen: Arc<dyn AlmacenEmpresas>) -> Self {
        Self { almacen, maquetador: None, enviador: None, envio_aeat: None, generacion: Arc::default() }
    }

    /// Maquetador de PDF que se inyecta en cada empresa que se abre o crea.
    pub fn con_maquetador(self, maquetador: Arc<dyn Maquetador>) -> Self {
        Self { maquetador: Some(maquetador), ..self }
    }

    /// Transporte de correo que se inyecta en cada empresa que se abre o crea.
    pub fn con_enviador_correo(self, enviador: Arc<dyn EnviadorCorreo>) -> Self {
        Self { enviador: Some(enviador), ..self }
    }

    /// Almacén de certificados y cliente de la AEAT que se inyectan en cada empresa que se abre o crea.
    pub fn con_envio_aeat(self, certificados: GestorCertificados, cliente: Arc<dyn ClienteAeat>) -> Self {
        Self { envio_aeat: Some((certificados, cliente)), ..self }
    }

    fn preparar(&self, mut app: Aplicacion) -> Aplicacion {
        if let Some((certificados, cliente)) = &self.envio_aeat {
            app = app.con_envio_aeat(certificados.clone(), cliente.clone());
        }
        if let Some(m) = &self.maquetador {
            app = app.con_maquetador(m.clone());
        }
        if let Some(e) = &self.enviador {
            app = app.con_enviador_correo(e.clone());
        }
        app
    }

    /// Número que cambia cuando se crea o restaura una empresa (los clones del gestor lo comparten).
    pub fn generacion(&self) -> u64 {
        self.generacion.load(Ordering::SeqCst)
    }

    pub(crate) fn empresa_nueva(&self) {
        self.generacion.fetch_add(1, Ordering::SeqCst);
    }

    pub fn listar(&self) -> Result<Vec<ResumenEmpresa>, ErrorApp> {
        Ok(self.almacen.listar()?)
    }

    pub fn siguiente_codigo(&self) -> Result<String, ErrorApp> {
        let mayor = self.almacen.listar()?.iter().filter_map(|e| e.codigo.parse::<u32>().ok()).max();
        Ok(format!("{:05}", mayor.map_or(1, |n| n + 1)))
    }

    pub fn crear(&self, mut datos: DatosEmpresa) -> Result<Aplicacion, ErrorApp> {
        if datos.codigo.trim().is_empty() {
            datos.codigo = self.siguiente_codigo()?;
        }
        let datos = datos.validar()?;
        if self.almacen.existe(&datos.codigo)? {
            return Err(ErrorApp::Duplicado { entidad: "empresa", campo: "codigo", valor: datos.codigo });
        }
        let app = self.almacen.crear(&datos)?;
        self.empresa_nueva();
        Ok(self.preparar(app))
    }

    pub fn abrir(&self, codigo: &str) -> Result<Aplicacion, ErrorApp> {
        if !empresa::es_codigo_empresa(codigo) || !self.almacen.existe(codigo)? {
            return Err(ErrorApp::NoEncontrado { entidad: "empresa", id: codigo.parse().unwrap_or_default() });
        }
        Ok(self.preparar(self.almacen.abrir(codigo)?))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;

    /// Almacén en memoria: cada empresa es un juego de repositorios en memoria.
    #[derive(Default)]
    struct AlmacenEnMemoria(Mutex<BTreeMap<String, Arc<RepositoriosEnMemoria>>>);

    impl AlmacenEmpresas for AlmacenEnMemoria {
        fn listar(&self) -> Result<Vec<ResumenEmpresa>, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().values().filter_map(|r| r.obtener_empresa().unwrap()).map(|e| e.resumen()).collect())
        }
        fn existe(&self, codigo: &str) -> Result<bool, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().contains_key(codigo))
        }
        fn crear(&self, datos: &DatosEmpresa) -> Result<Aplicacion, ErrorRepositorio> {
            let repos = Arc::new(RepositoriosEnMemoria::default());
            repos.guardar_empresa(datos)?;
            self.0.lock().unwrap().insert(datos.codigo.clone(), repos.clone());
            Ok(Aplicacion::new(repos))
        }
        fn abrir(&self, codigo: &str) -> Result<Aplicacion, ErrorRepositorio> {
            Ok(Aplicacion::new(self.0.lock().unwrap()[codigo].clone()))
        }
    }

    fn datos(nombre: &str) -> DatosEmpresa {
        DatosEmpresa { nombre: nombre.into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() }
    }

    #[test]
    fn crea_empresas_con_codigos_correlativos_y_las_abre() {
        let gestor = GestorEmpresas::new(Arc::new(AlmacenEnMemoria::default()));
        let primera = gestor.crear(datos("ACME")).unwrap();
        assert_eq!(primera.empresa.obtener().unwrap().codigo, "00001");
        gestor.crear(datos("Beta")).unwrap();
        assert_eq!(gestor.listar().unwrap().iter().map(|e| e.nombre.as_str()).collect::<Vec<_>>(), ["ACME", "Beta"]);
        assert_eq!(gestor.abrir("00002").unwrap().empresa.obtener().unwrap().nombre, "Beta");
    }

    #[test]
    fn errores_de_alta_y_apertura() {
        let gestor = GestorEmpresas::new(Arc::new(AlmacenEnMemoria::default()));
        gestor.crear(datos("ACME")).unwrap();
        let repetida = DatosEmpresa { codigo: "00001".into(), ..datos("Otra") };
        assert!(matches!(gestor.crear(repetida), Err(ErrorApp::Duplicado { .. })));
        assert!(matches!(gestor.crear(DatosEmpresa::default()), Err(ErrorApp::Validacion { .. })));
        assert!(matches!(gestor.abrir("00009"), Err(ErrorApp::NoEncontrado { entidad: "empresa", id: 9 })));
    }

    #[test]
    fn actualizar_conserva_el_codigo() {
        let gestor = GestorEmpresas::new(Arc::new(AlmacenEnMemoria::default()));
        let app = gestor.crear(datos("ACME")).unwrap();
        let cambio = DatosEmpresa { codigo: "99999".into(), nombre: "ACME SL".into(), ..datos("x") };
        let guardada = app.empresa.actualizar(cambio).unwrap();
        assert_eq!((guardada.codigo.as_str(), guardada.nombre.as_str()), ("00001", "ACME SL"));
    }
}
