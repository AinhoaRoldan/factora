//! Dobles de prueba: implementación en memoria de todos los puertos de persistencia.
//! Cada módulo nuevo añade aquí su repositorio para que los casos de uso se prueben sin SQLite.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::NaiveDate;
use factora_core::banco::{Apunte, Cuenta, DatosApunte, DatosCuenta};
use factora_core::configuracion::Configuracion;
use factora_core::ejercicio::EjercicioCerrado;

use factora_core::cliente::{Cliente, DatosCliente};
use factora_core::documento::{Documento, FiltroDocumentos, ResumenDocumento, TipoDocumento};
use factora_core::empresa::DatosEmpresa;

use crate::{ErrorRepositorio, RepositorioClientes, RepositorioDocumentos, RepositorioEmpresa};
use crate::{
    Aplicacion, DatosCopia, InfoCopia, InformeOptimizacion, MantenimientoBase, ManifiestoCopia, RelojFijo,
    RepositorioBancos, RepositorioConfiguracion, RepositorioEjercicios,
};

#[derive(Default)]
pub struct RepositoriosEnMemoria {
    empresa: Mutex<Option<DatosEmpresa>>,
    clientes: Mutex<Vec<Cliente>>,
    documentos: Mutex<Vec<Documento>>,
    cuentas: Mutex<Vec<Cuenta>>,
    apuntes: Mutex<Vec<Apunte>>,
    configuracion: Mutex<Option<Configuracion>>,
    cerrados: Mutex<Vec<EjercicioCerrado>>,
    /// Copias pedidas a `MantenimientoBase` (destino y datos).
    pub copias: Mutex<Vec<(Option<PathBuf>, DatosCopia)>>,
}

pub fn fecha_de(anio: i32, mes: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(anio, mes, dia).unwrap()
}

/// Fecha de 2026.
pub fn fecha(dia: u32, mes: u32) -> NaiveDate {
    fecha_de(2026, mes, dia)
}

/// Empresa ACME (ejercicio 2026) en memoria con el reloj a 20/10/2026.
pub fn app_y_repositorios() -> (Aplicacion, Arc<RepositoriosEnMemoria>) {
    let repos = Arc::new(RepositoriosEnMemoria::default());
    repos
        .guardar_empresa(&DatosEmpresa {
            codigo: "00001".into(),
            nombre: "ACME".into(),
            nif: "12345671F".into(),
            ejercicio: 2026,
            ..Default::default()
        })
        .unwrap();
    (Aplicacion::con_reloj(repos.clone(), Arc::new(RelojFijo(fecha(20, 10)))), repos)
}

pub fn app_de_prueba() -> Aplicacion {
    app_y_repositorios().0
}

impl RepositorioEmpresa for RepositoriosEnMemoria {
    fn obtener_empresa(&self) -> Result<Option<DatosEmpresa>, ErrorRepositorio> {
        Ok(self.empresa.lock().unwrap().clone())
    }
    fn guardar_empresa(&self, datos: &DatosEmpresa) -> Result<(), ErrorRepositorio> {
        *self.empresa.lock().unwrap() = Some(datos.clone());
        Ok(())
    }
}

impl RepositorioClientes for RepositoriosEnMemoria {
    fn listar(&self, filtro: &str) -> Result<Vec<Cliente>, ErrorRepositorio> {
        let filtro = filtro.to_lowercase();
        let clientes = self.clientes.lock().unwrap();
        Ok(clientes.iter().filter(|c| c.datos.nombre.to_lowercase().contains(&filtro)).cloned().collect())
    }
    fn obtener(&self, id: i64) -> Result<Option<Cliente>, ErrorRepositorio> {
        Ok(self.clientes.lock().unwrap().iter().find(|c| c.id == id).cloned())
    }
    fn obtener_por_codigo(&self, codigo: &str) -> Result<Option<Cliente>, ErrorRepositorio> {
        Ok(self.clientes.lock().unwrap().iter().find(|c| c.datos.codigo == codigo).cloned())
    }
    fn codigos(&self) -> Result<Vec<String>, ErrorRepositorio> {
        Ok(self.clientes.lock().unwrap().iter().map(|c| c.datos.codigo.clone()).collect())
    }
    fn insertar(&self, datos: &DatosCliente) -> Result<Cliente, ErrorRepositorio> {
        let mut clientes = self.clientes.lock().unwrap();
        let cliente = Cliente { id: clientes.iter().map(|c| c.id).max().unwrap_or(0) + 1, datos: datos.clone() };
        clientes.push(cliente.clone());
        Ok(cliente)
    }
    fn actualizar(&self, cliente: &Cliente) -> Result<(), ErrorRepositorio> {
        if let Some(c) = self.clientes.lock().unwrap().iter_mut().find(|c| c.id == cliente.id) {
            *c = cliente.clone();
        }
        Ok(())
    }
    fn borrar(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut clientes = self.clientes.lock().unwrap();
        let antes = clientes.len();
        clientes.retain(|c| c.id != id);
        Ok(clientes.len() != antes)
    }
}

impl RepositorioDocumentos for RepositoriosEnMemoria {
    fn listar_documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<ResumenDocumento>, ErrorRepositorio> {
        Ok(self.documentos(filtro)?.iter().map(ResumenDocumento::from).collect())
    }
    fn documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<Documento>, ErrorRepositorio> {
        Ok(self.documentos.lock().unwrap().iter().filter(|d| filtro.admite(d)).cloned().collect())
    }
    fn obtener_documento(&self, id: i64) -> Result<Option<Documento>, ErrorRepositorio> {
        Ok(self.documentos.lock().unwrap().iter().find(|d| d.id == id).cloned())
    }
    fn ultimo_numero(&self, tipo: TipoDocumento, serie: &str, ejercicio: i32) -> Result<Option<u32>, ErrorRepositorio> {
        let documentos = self.documentos.lock().unwrap();
        Ok(documentos
            .iter()
            .filter(|d| d.datos.tipo == tipo && d.datos.serie == serie && d.ejercicio == ejercicio)
            .filter_map(|d| d.numero)
            .max())
    }
    fn series(&self, tipo: TipoDocumento) -> Result<Vec<String>, ErrorRepositorio> {
        let mut series: Vec<_> =
            self.documentos.lock().unwrap().iter().filter(|d| d.datos.tipo == tipo).map(|d| d.datos.serie.clone()).collect();
        series.sort();
        series.dedup();
        Ok(series)
    }
    fn guardar_documentos(&self, lote: &mut [Documento]) -> Result<(), ErrorRepositorio> {
        let mut documentos = self.documentos.lock().unwrap();
        let mut insertado = None;
        for doc in lote.iter_mut() {
            if doc.destino == Some(0) {
                doc.destino = insertado;
            }
            if doc.id == 0 {
                doc.id = documentos.iter().map(|d| d.id).max().unwrap_or(0) + 1;
                insertado.get_or_insert(doc.id);
                documentos.push(doc.clone());
            } else if let Some(d) = documentos.iter_mut().find(|d| d.id == doc.id) {
                *d = doc.clone();
            }
        }
        Ok(())
    }
    fn borrar_documento(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut documentos = self.documentos.lock().unwrap();
        let antes = documentos.len();
        documentos.retain(|d| d.id != id);
        documentos.iter_mut().filter(|d| d.destino == Some(id)).for_each(|d| d.destino = None);
        Ok(documentos.len() != antes)
    }
}

impl RepositorioBancos for RepositoriosEnMemoria {
    fn listar_cuentas(&self) -> Result<Vec<Cuenta>, ErrorRepositorio> {
        let mut cuentas = self.cuentas.lock().unwrap().clone();
        cuentas.sort_by(|a, b| a.datos.nombre.cmp(&b.datos.nombre));
        Ok(cuentas)
    }
    fn obtener_cuenta(&self, id: i64) -> Result<Option<Cuenta>, ErrorRepositorio> {
        Ok(self.cuentas.lock().unwrap().iter().find(|c| c.id == id).cloned())
    }
    fn cuenta_por_nombre(&self, nombre: &str) -> Result<Option<Cuenta>, ErrorRepositorio> {
        Ok(self.cuentas.lock().unwrap().iter().find(|c| c.datos.nombre.eq_ignore_ascii_case(nombre)).cloned())
    }
    fn insertar_cuenta(&self, datos: &DatosCuenta) -> Result<Cuenta, ErrorRepositorio> {
        let mut cuentas = self.cuentas.lock().unwrap();
        let cuenta = Cuenta { id: cuentas.iter().map(|c| c.id).max().unwrap_or(0) + 1, datos: datos.clone() };
        cuentas.push(cuenta.clone());
        Ok(cuenta)
    }
    fn actualizar_cuenta(&self, cuenta: &Cuenta) -> Result<(), ErrorRepositorio> {
        self.cuentas.lock().unwrap().iter_mut().filter(|c| c.id == cuenta.id).for_each(|c| *c = cuenta.clone());
        Ok(())
    }
    fn borrar_cuenta(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut cuentas = self.cuentas.lock().unwrap();
        let antes = cuentas.len();
        cuentas.retain(|c| c.id != id);
        self.apuntes.lock().unwrap().retain(|a| a.cuenta_id != id);
        Ok(cuentas.len() != antes)
    }
    fn apuntes(&self, cuenta_id: i64, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Vec<Apunte>, ErrorRepositorio> {
        let mut apuntes: Vec<Apunte> = self
            .apuntes
            .lock()
            .unwrap()
            .iter()
            .filter(|a| a.cuenta_id == cuenta_id)
            .filter(|a| desde.is_none_or(|d| a.datos.fecha >= d) && hasta.is_none_or(|h| a.datos.fecha <= h))
            .cloned()
            .collect();
        apuntes.sort_by_key(|a| (a.datos.fecha, a.id));
        Ok(apuntes)
    }
    fn obtener_apunte(&self, id: i64) -> Result<Option<Apunte>, ErrorRepositorio> {
        Ok(self.apuntes.lock().unwrap().iter().find(|a| a.id == id).cloned())
    }
    fn insertar_apunte(&self, cuenta_id: i64, datos: &DatosApunte) -> Result<Apunte, ErrorRepositorio> {
        let mut apuntes = self.apuntes.lock().unwrap();
        let apunte = Apunte { id: apuntes.iter().map(|a| a.id).max().unwrap_or(0) + 1, cuenta_id, datos: datos.clone() };
        apuntes.push(apunte.clone());
        Ok(apunte)
    }
    fn actualizar_apunte(&self, apunte: &Apunte) -> Result<(), ErrorRepositorio> {
        self.apuntes.lock().unwrap().iter_mut().filter(|a| a.id == apunte.id).for_each(|a| *a = apunte.clone());
        Ok(())
    }
    fn borrar_apunte(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut apuntes = self.apuntes.lock().unwrap();
        let antes = apuntes.len();
        apuntes.retain(|a| a.id != id);
        Ok(apuntes.len() != antes)
    }
}

impl RepositorioConfiguracion for RepositoriosEnMemoria {
    fn obtener_configuracion(&self) -> Result<Option<Configuracion>, ErrorRepositorio> {
        Ok(self.configuracion.lock().unwrap().clone())
    }
    fn guardar_configuracion(&self, configuracion: &Configuracion) -> Result<(), ErrorRepositorio> {
        *self.configuracion.lock().unwrap() = Some(configuracion.clone());
        Ok(())
    }
}

impl RepositorioEjercicios for RepositoriosEnMemoria {
    fn ejercicios_cerrados(&self) -> Result<Vec<EjercicioCerrado>, ErrorRepositorio> {
        Ok(self.cerrados.lock().unwrap().clone())
    }
    fn cerrar_ejercicio(&self, cierre: &EjercicioCerrado) -> Result<(), ErrorRepositorio> {
        self.cerrados.lock().unwrap().push(cierre.clone());
        Ok(())
    }
    fn ejercicios_con_documentos(&self) -> Result<Vec<i32>, ErrorRepositorio> {
        Ok(self.documentos.lock().unwrap().iter().map(|d| d.ejercicio).collect())
    }
}

impl MantenimientoBase for RepositoriosEnMemoria {
    fn exportar_copia(&self, destino: Option<&Path>, datos: &DatosCopia) -> Result<InfoCopia, ErrorRepositorio> {
        self.copias.lock().unwrap().push((destino.map(Path::to_path_buf), datos.clone()));
        Ok(InfoCopia {
            ruta: destino.map_or_else(|| "copias/copia.factora".into(), |d| d.display().to_string()),
            tamano: 0,
            manifiesto: ManifiestoCopia {
                formato: "factora-copia".into(),
                version_formato: 1,
                version_aplicacion: String::new(),
                version_esquema: 0,
                creada: datos.creada,
                empresa: datos.empresa.clone(),
                ejercicio: datos.ejercicio,
            },
        })
    }
    fn optimizar(&self) -> Result<InformeOptimizacion, ErrorRepositorio> {
        Ok(InformeOptimizacion { integra: true, mensajes: vec!["ok".into()], tamano_antes: 0, tamano_despues: 0, paginas_libres: 0 })
    }
}
