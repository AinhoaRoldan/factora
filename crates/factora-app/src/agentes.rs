use std::sync::Arc;

use factora_core::agente::{self, Agente, DatosAgente};

use crate::error::{ErrorApp, ErrorRepositorio};

const ENTIDAD: &str = "agente";

/// Puerto de persistencia de agentes y vendedores.
pub trait RepositorioAgentes: Send + Sync {
    /// Agentes cuyo código o nombre contienen `filtro`, ordenados por código. Vacío = todos.
    fn listar_agentes(&self, filtro: &str) -> Result<Vec<Agente>, ErrorRepositorio>;
    fn obtener_agente(&self, id: i64) -> Result<Option<Agente>, ErrorRepositorio>;
    fn obtener_agente_por_codigo(&self, codigo: &str) -> Result<Option<Agente>, ErrorRepositorio>;
    fn codigos_agentes(&self) -> Result<Vec<String>, ErrorRepositorio>;
    fn insertar_agente(&self, datos: &DatosAgente) -> Result<Agente, ErrorRepositorio>;
    fn actualizar_agente(&self, agente: &Agente) -> Result<(), ErrorRepositorio>;
    /// Devuelve `false` si no existía. Sus clientes se quedan sin agente.
    fn borrar_agente(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Casos de uso del fichero de agentes y vendedores.
#[derive(Clone)]
pub struct ServicioAgentes {
    repositorio: Arc<dyn RepositorioAgentes>,
}

impl ServicioAgentes {
    pub fn new(repositorio: Arc<dyn RepositorioAgentes>) -> Self {
        Self { repositorio }
    }

    pub fn listar(&self, filtro: &str) -> Result<Vec<Agente>, ErrorApp> {
        Ok(self.repositorio.listar_agentes(filtro.trim())?)
    }

    pub fn obtener(&self, id: i64) -> Result<Agente, ErrorApp> {
        self.repositorio.obtener_agente(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    pub fn siguiente_codigo(&self) -> Result<String, ErrorApp> {
        let codigos = self.repositorio.codigos_agentes()?;
        Ok(agente::siguiente_codigo(codigos.iter().map(String::as_str)))
    }

    /// Da de alta un agente. Si no trae código se le asigna el siguiente libre ("001"…).
    pub fn crear(&self, mut datos: DatosAgente) -> Result<Agente, ErrorApp> {
        if datos.codigo.trim().is_empty() {
            datos.codigo = self.siguiente_codigo()?;
        }
        let datos = datos.validar()?;
        self.comprobar_codigo_libre(&datos.codigo, None)?;
        Ok(self.repositorio.insertar_agente(&datos)?)
    }

    pub fn actualizar(&self, id: i64, datos: DatosAgente) -> Result<Agente, ErrorApp> {
        self.obtener(id)?;
        let datos = datos.validar()?;
        self.comprobar_codigo_libre(&datos.codigo, Some(id))?;
        let agente = Agente { id, datos };
        self.repositorio.actualizar_agente(&agente)?;
        Ok(agente)
    }

    pub fn borrar(&self, id: i64) -> Result<(), ErrorApp> {
        if self.repositorio.borrar_agente(id)? { Ok(()) } else { Err(ErrorApp::NoEncontrado { entidad: ENTIDAD, id }) }
    }

    fn comprobar_codigo_libre(&self, codigo: &str, propio: Option<i64>) -> Result<(), ErrorApp> {
        match self.repositorio.obtener_agente_por_codigo(codigo)? {
            Some(otro) if Some(otro.id) != propio => {
                Err(ErrorApp::Duplicado { entidad: ENTIDAD, campo: "codigo", valor: codigo.to_string() })
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;

    #[test]
    fn alta_modificacion_y_borrado() {
        let s = ServicioAgentes::new(Arc::new(RepositoriosEnMemoria::default()));
        let a = s.crear(DatosAgente { nombre: "Ana".into(), comision: dec!(5), rutas: vec!["Norte".into()], ..Default::default() }).unwrap();
        assert_eq!(a.datos.codigo, "001");
        assert_eq!(s.siguiente_codigo().unwrap(), "002");
        let cambio = DatosAgente { comision: dec!(7.5), ..a.datos.clone() };
        assert_eq!(s.actualizar(a.id, cambio).unwrap().datos.comision, dec!(7.5));
        assert!(matches!(s.crear(DatosAgente { codigo: "001".into(), nombre: "B".into(), ..Default::default() }), Err(ErrorApp::Duplicado { .. })));
        s.borrar(a.id).unwrap();
        assert!(s.borrar(a.id).is_err());
    }
}
