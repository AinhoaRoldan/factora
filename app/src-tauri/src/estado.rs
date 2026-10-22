//! Estado de la sesión de escritorio: gestor de empresas, empresa abierta y certificados.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

use factora_app::{Aplicacion, EnvioMultiempresa, ErrorApp, GestorCertificados, GestorEmpresas};

pub struct Estado {
    pub empresas: GestorEmpresas,
    /// Almacén de certificados, común a todas las empresas.
    pub certificados: GestorCertificados,
    /// Envío a la AEAT de todas las empresas (hilo de segundo plano y pantalla «Todas las empresas»).
    pub envio_empresas: EnvioMultiempresa,
    abierta: RwLock<Option<Aplicacion>>,
    /// Fichero donde se recuerda la última empresa abierta.
    ultima: PathBuf,
    /// Cerrojo de las operaciones sobre varias empresas (copiar todas, importar, cerrar ejercicios…):
    /// solo una a la vez, y la copia programada espera si hay otra en marcha.
    pub masiva: Arc<Mutex<()>>,
}

impl Estado {
    pub fn new(empresas: GestorEmpresas, certificados: GestorCertificados, envio_empresas: EnvioMultiempresa, ultima: PathBuf) -> Self {
        let estado = Self { empresas, certificados, envio_empresas, abierta: RwLock::new(None), ultima, masiva: Arc::new(Mutex::new(())) };
        estado.abrir_inicial();
        estado
    }

    /// Casos de uso de la empresa abierta.
    pub fn app(&self) -> Result<Aplicacion, ErrorApp> {
        self.abierta.read().unwrap_or_else(|e| e.into_inner()).clone().ok_or(ErrorApp::SinEmpresa)
    }

    pub fn abrir(&self, app: Aplicacion, codigo: &str) {
        *self.abierta.write().unwrap_or_else(|e| e.into_inner()) = Some(app);
        let _ = std::fs::write(&self.ultima, codigo);
    }

    pub fn cerrar(&self) {
        *self.abierta.write().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// Abre la última empresa usada o, si solo hay una, esa.
    fn abrir_inicial(&self) {
        let codigo = std::fs::read_to_string(&self.ultima).ok().map(|c| c.trim().to_string()).or_else(|| {
            match self.empresas.listar().ok()?.as_slice() {
                [unica] => Some(unica.codigo.clone()),
                _ => None,
            }
        });
        if let Some(codigo) = codigo
            && let Ok(app) = self.empresas.abrir(&codigo)
        {
            self.abrir(app, &codigo);
        }
    }
}
