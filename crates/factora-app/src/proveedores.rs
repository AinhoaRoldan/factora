use std::sync::Arc;

use factora_core::proveedor::{self, DatosProveedor, Proveedor};

use crate::error::{ErrorApp, ErrorRepositorio};

const ENTIDAD: &str = "proveedor";

/// Puerto de persistencia de proveedores.
pub trait RepositorioProveedores: Send + Sync {
    /// Proveedores cuyo código, nombre, nombre fiscal o NIF contienen `filtro` (sin distinguir
    /// mayúsculas), ordenados por código. Filtro vacío = todos.
    fn listar_proveedores(&self, filtro: &str) -> Result<Vec<Proveedor>, ErrorRepositorio>;
    fn obtener_proveedor(&self, id: i64) -> Result<Option<Proveedor>, ErrorRepositorio>;
    fn obtener_proveedor_por_codigo(&self, codigo: &str) -> Result<Option<Proveedor>, ErrorRepositorio>;
    fn codigos_proveedores(&self) -> Result<Vec<String>, ErrorRepositorio>;
    fn insertar_proveedor(&self, datos: &DatosProveedor) -> Result<Proveedor, ErrorRepositorio>;
    fn actualizar_proveedor(&self, proveedor: &Proveedor) -> Result<(), ErrorRepositorio>;
    /// Devuelve `false` si no existía. Los artículos del proveedor se quedan sin proveedor.
    fn borrar_proveedor(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Casos de uso del fichero de proveedores.
#[derive(Clone)]
pub struct ServicioProveedores {
    repositorio: Arc<dyn RepositorioProveedores>,
}

impl ServicioProveedores {
    pub fn new(repositorio: Arc<dyn RepositorioProveedores>) -> Self {
        Self { repositorio }
    }

    pub fn listar(&self, filtro: &str) -> Result<Vec<Proveedor>, ErrorApp> {
        Ok(self.repositorio.listar_proveedores(filtro.trim())?)
    }

    pub fn obtener(&self, id: i64) -> Result<Proveedor, ErrorApp> {
        self.repositorio.obtener_proveedor(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    pub fn siguiente_codigo(&self) -> Result<String, ErrorApp> {
        let codigos = self.repositorio.codigos_proveedores()?;
        Ok(proveedor::siguiente_codigo(codigos.iter().map(String::as_str)))
    }

    /// Da de alta un proveedor. Si no trae código se le asigna el siguiente libre.
    pub fn crear(&self, mut datos: DatosProveedor) -> Result<Proveedor, ErrorApp> {
        if datos.codigo.trim().is_empty() {
            datos.codigo = self.siguiente_codigo()?;
        }
        let datos = datos.validar()?;
        self.comprobar_codigo_libre(&datos.codigo, None)?;
        Ok(self.repositorio.insertar_proveedor(&datos)?)
    }

    pub fn actualizar(&self, id: i64, datos: DatosProveedor) -> Result<Proveedor, ErrorApp> {
        self.obtener(id)?;
        let datos = datos.validar()?;
        self.comprobar_codigo_libre(&datos.codigo, Some(id))?;
        let proveedor = Proveedor { id, datos };
        self.repositorio.actualizar_proveedor(&proveedor)?;
        Ok(proveedor)
    }

    pub fn borrar(&self, id: i64) -> Result<(), ErrorApp> {
        if self.repositorio.borrar_proveedor(id)? { Ok(()) } else { Err(ErrorApp::NoEncontrado { entidad: ENTIDAD, id }) }
    }

    fn comprobar_codigo_libre(&self, codigo: &str, propio: Option<i64>) -> Result<(), ErrorApp> {
        match self.repositorio.obtener_proveedor_por_codigo(codigo)? {
            Some(otro) if Some(otro.id) != propio => {
                Err(ErrorApp::Duplicado { entidad: ENTIDAD, campo: "codigo", valor: codigo.to_string() })
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;

    fn servicio() -> ServicioProveedores {
        ServicioProveedores::new(Arc::new(RepositoriosEnMemoria::default()))
    }

    fn datos(nombre: &str) -> DatosProveedor {
        DatosProveedor { nombre: nombre.into(), ..Default::default() }
    }

    #[test]
    fn alta_con_codigo_correlativo_y_duplicados() {
        let s = servicio();
        assert_eq!(s.crear(datos("Uno")).unwrap().datos.codigo, "000001");
        assert_eq!(s.siguiente_codigo().unwrap(), "000002");
        let repetido = DatosProveedor { codigo: "000001".into(), ..datos("Otro") };
        assert!(matches!(s.crear(repetido), Err(ErrorApp::Duplicado { .. })));
    }

    #[test]
    fn actualizar_valida_el_iban() {
        let s = servicio();
        let p = s.crear(datos("Uno")).unwrap();
        let mal = DatosProveedor { iban: "ES0000".into(), ..p.datos.clone() };
        assert!(matches!(s.actualizar(p.id, mal), Err(ErrorApp::Validacion { .. })));
        let bien = DatosProveedor { iban: "ES91 2100 0418 4502 0005 1332".into(), ..p.datos };
        assert_eq!(s.actualizar(p.id, bien).unwrap().datos.iban, "ES9121000418450200051332");
        s.borrar(p.id).unwrap();
        assert!(matches!(s.obtener(p.id), Err(ErrorApp::NoEncontrado { .. })));
    }
}
