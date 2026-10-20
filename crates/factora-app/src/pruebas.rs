//! Dobles de prueba: implementación en memoria de todos los puertos de persistencia.
//! Cada módulo nuevo añade aquí su repositorio para que los casos de uso se prueben sin SQLite.

use std::sync::Mutex;

use factora_core::cliente::{Cliente, DatosCliente};
use factora_core::empresa::DatosEmpresa;

use crate::{ErrorRepositorio, RepositorioClientes, RepositorioEmpresa};

#[derive(Default)]
pub struct RepositoriosEnMemoria {
    empresa: Mutex<Option<DatosEmpresa>>,
    clientes: Mutex<Vec<Cliente>>,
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
