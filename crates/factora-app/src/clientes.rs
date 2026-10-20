use std::sync::Arc;

use factora_core::cliente::{self, Cliente, DatosCliente};

use crate::error::{ErrorApp, ErrorRepositorio};

const ENTIDAD: &str = "cliente";

/// Puerto de persistencia de clientes.
pub trait RepositorioClientes: Send + Sync {
    /// Clientes cuyo código, nombre, nombre fiscal o NIF contienen `filtro` (sin distinguir
    /// mayúsculas), ordenados por código. Filtro vacío = todos.
    fn listar(&self, filtro: &str) -> Result<Vec<Cliente>, ErrorRepositorio>;
    fn obtener(&self, id: i64) -> Result<Option<Cliente>, ErrorRepositorio>;
    fn obtener_por_codigo(&self, codigo: &str) -> Result<Option<Cliente>, ErrorRepositorio>;
    fn codigos(&self) -> Result<Vec<String>, ErrorRepositorio>;
    fn insertar(&self, datos: &DatosCliente) -> Result<Cliente, ErrorRepositorio>;
    fn actualizar(&self, cliente: &Cliente) -> Result<(), ErrorRepositorio>;
    /// Devuelve `false` si no existía.
    fn borrar(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Casos de uso del fichero de clientes.
#[derive(Clone)]
pub struct ServicioClientes {
    repositorio: Arc<dyn RepositorioClientes>,
}

impl ServicioClientes {
    pub fn new(repositorio: Arc<dyn RepositorioClientes>) -> Self {
        Self { repositorio }
    }

    pub fn listar(&self, filtro: &str) -> Result<Vec<Cliente>, ErrorApp> {
        Ok(self.repositorio.listar(filtro.trim())?)
    }

    pub fn obtener(&self, id: i64) -> Result<Cliente, ErrorApp> {
        self.repositorio.obtener(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    /// Código que se propone para un cliente nuevo.
    pub fn siguiente_codigo(&self) -> Result<String, ErrorApp> {
        let codigos = self.repositorio.codigos()?;
        Ok(cliente::siguiente_codigo(codigos.iter().map(String::as_str)))
    }

    /// Da de alta un cliente. Si no trae código se le asigna el siguiente libre.
    pub fn crear(&self, mut datos: DatosCliente) -> Result<Cliente, ErrorApp> {
        if datos.codigo.trim().is_empty() {
            datos.codigo = self.siguiente_codigo()?;
        }
        let datos = validar(datos)?;
        self.comprobar_codigo_libre(&datos.codigo, None)?;
        Ok(self.repositorio.insertar(&datos)?)
    }

    pub fn actualizar(&self, id: i64, datos: DatosCliente) -> Result<Cliente, ErrorApp> {
        self.obtener(id)?;
        let datos = validar(datos)?;
        self.comprobar_codigo_libre(&datos.codigo, Some(id))?;
        let cliente = Cliente { id, datos };
        self.repositorio.actualizar(&cliente)?;
        Ok(cliente)
    }

    pub fn borrar(&self, id: i64) -> Result<(), ErrorApp> {
        if self.repositorio.borrar(id)? { Ok(()) } else { Err(ErrorApp::NoEncontrado { entidad: ENTIDAD, id }) }
    }

    fn comprobar_codigo_libre(&self, codigo: &str, propio: Option<i64>) -> Result<(), ErrorApp> {
        match self.repositorio.obtener_por_codigo(codigo)? {
            Some(otro) if Some(otro.id) != propio => Err(ErrorApp::Duplicado {
                entidad: ENTIDAD,
                campo: "codigo",
                valor: codigo.to_string(),
            }),
            _ => Ok(()),
        }
    }
}

fn validar(datos: DatosCliente) -> Result<DatosCliente, ErrorApp> {
    datos.validar().map_err(|e| ErrorApp::Validacion { errores: e.0 })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// Repositorio en memoria para probar los casos de uso sin base de datos.
    #[derive(Default)]
    struct EnMemoria(Mutex<Vec<Cliente>>);

    impl RepositorioClientes for EnMemoria {
        fn listar(&self, filtro: &str) -> Result<Vec<Cliente>, ErrorRepositorio> {
            let filtro = filtro.to_lowercase();
            Ok(self.0.lock().unwrap().iter().filter(|c| c.datos.nombre.to_lowercase().contains(&filtro)).cloned().collect())
        }
        fn obtener(&self, id: i64) -> Result<Option<Cliente>, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().iter().find(|c| c.id == id).cloned())
        }
        fn obtener_por_codigo(&self, codigo: &str) -> Result<Option<Cliente>, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().iter().find(|c| c.datos.codigo == codigo).cloned())
        }
        fn codigos(&self) -> Result<Vec<String>, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().iter().map(|c| c.datos.codigo.clone()).collect())
        }
        fn insertar(&self, datos: &DatosCliente) -> Result<Cliente, ErrorRepositorio> {
            let mut clientes = self.0.lock().unwrap();
            let cliente = Cliente { id: clientes.len() as i64 + 1, datos: datos.clone() };
            clientes.push(cliente.clone());
            Ok(cliente)
        }
        fn actualizar(&self, cliente: &Cliente) -> Result<(), ErrorRepositorio> {
            let mut clientes = self.0.lock().unwrap();
            if let Some(c) = clientes.iter_mut().find(|c| c.id == cliente.id) {
                *c = cliente.clone();
            }
            Ok(())
        }
        fn borrar(&self, id: i64) -> Result<bool, ErrorRepositorio> {
            let mut clientes = self.0.lock().unwrap();
            let antes = clientes.len();
            clientes.retain(|c| c.id != id);
            Ok(clientes.len() != antes)
        }
    }

    fn servicio() -> ServicioClientes {
        ServicioClientes::new(Arc::new(EnMemoria::default()))
    }

    fn datos(nombre: &str) -> DatosCliente {
        DatosCliente { nombre: nombre.into(), ..Default::default() }
    }

    #[test]
    fn asigna_codigos_correlativos() {
        let s = servicio();
        assert_eq!(s.crear(datos("Uno")).unwrap().datos.codigo, "000001");
        assert_eq!(s.crear(datos("Dos")).unwrap().datos.codigo, "000002");
        assert_eq!(s.siguiente_codigo().unwrap(), "000003");
    }

    #[test]
    fn rechaza_codigo_duplicado() {
        let s = servicio();
        s.crear(datos("Uno")).unwrap();
        let repetido = DatosCliente { codigo: "000001".into(), ..datos("Otro") };
        assert!(matches!(s.crear(repetido), Err(ErrorApp::Duplicado { campo: "codigo", .. })));
    }

    #[test]
    fn actualizar_conserva_su_propio_codigo() {
        let s = servicio();
        let c = s.crear(datos("Uno")).unwrap();
        let cambiado = DatosCliente { nombre: "Uno bis".into(), ..c.datos.clone() };
        assert_eq!(s.actualizar(c.id, cambiado).unwrap().datos.nombre, "Uno bis");
    }

    #[test]
    fn errores_de_validacion_y_no_encontrado() {
        let s = servicio();
        assert!(matches!(s.crear(DatosCliente::default()), Err(ErrorApp::Validacion { .. })));
        assert_eq!(s.borrar(99), Err(ErrorApp::NoEncontrado { entidad: "cliente", id: 99 }));
    }
}
