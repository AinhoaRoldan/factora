//! Catálogos de la empresa: formas de pago y listas de sugerencias (familias, rutas).

use std::sync::Arc;

use factora_core::listas::{self, FormaPagoGuardada, Lista};
use factora_core::plazos::FormaPago;

use crate::error::{ErrorApp, ErrorRepositorio};

const ENTIDAD: &str = "forma de pago";

/// Puerto de persistencia del catálogo de formas de pago.
pub trait RepositorioFormasPago: Send + Sync {
    /// Todas, en el orden en que se crearon.
    fn listar_formas_pago(&self) -> Result<Vec<FormaPagoGuardada>, ErrorRepositorio>;
    fn obtener_forma_pago(&self, id: i64) -> Result<Option<FormaPagoGuardada>, ErrorRepositorio>;
    /// Busca por nombre sin distinguir mayúsculas.
    fn obtener_forma_pago_por_nombre(&self, nombre: &str) -> Result<Option<FormaPagoGuardada>, ErrorRepositorio>;
    fn insertar_forma_pago(&self, forma: &FormaPago) -> Result<FormaPagoGuardada, ErrorRepositorio>;
    fn actualizar_forma_pago(&self, forma: &FormaPagoGuardada) -> Result<(), ErrorRepositorio>;
    fn borrar_forma_pago(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Puerto de persistencia de las listas de sugerencias.
pub trait RepositorioListas: Send + Sync {
    fn obtener_lista(&self, lista: Lista) -> Result<Vec<String>, ErrorRepositorio>;
    /// Sustituye todos los elementos de la lista.
    fn guardar_lista(&self, lista: Lista, valores: &[String]) -> Result<(), ErrorRepositorio>;
}

/// Casos de uso del catálogo de formas de pago (Configurar › Listas › Formas de pago).
#[derive(Clone)]
pub struct ServicioFormasPago {
    repositorio: Arc<dyn RepositorioFormasPago>,
}

impl ServicioFormasPago {
    pub fn new(repositorio: Arc<dyn RepositorioFormasPago>) -> Self {
        Self { repositorio }
    }

    pub fn listar(&self) -> Result<Vec<FormaPagoGuardada>, ErrorApp> {
        Ok(self.repositorio.listar_formas_pago()?)
    }

    pub fn obtener(&self, id: i64) -> Result<FormaPagoGuardada, ErrorApp> {
        self.repositorio.obtener_forma_pago(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    /// Da de alta una forma de pago. Sin vencimientos, se interpretan a partir del nombre.
    pub fn crear(&self, forma: FormaPago) -> Result<FormaPagoGuardada, ErrorApp> {
        let forma = listas::validar_forma_pago(forma)?;
        self.comprobar_nombre_libre(&forma.nombre, None)?;
        Ok(self.repositorio.insertar_forma_pago(&forma)?)
    }

    pub fn actualizar(&self, id: i64, forma: FormaPago) -> Result<FormaPagoGuardada, ErrorApp> {
        self.obtener(id)?;
        let forma = listas::validar_forma_pago(forma)?;
        self.comprobar_nombre_libre(&forma.nombre, Some(id))?;
        let guardada = FormaPagoGuardada { id, forma };
        self.repositorio.actualizar_forma_pago(&guardada)?;
        Ok(guardada)
    }

    /// Los documentos guardan una copia de su forma de pago, así que borrarla no les afecta.
    pub fn borrar(&self, id: i64) -> Result<(), ErrorApp> {
        if self.repositorio.borrar_forma_pago(id)? { Ok(()) } else { Err(ErrorApp::NoEncontrado { entidad: ENTIDAD, id }) }
    }

    fn comprobar_nombre_libre(&self, nombre: &str, propio: Option<i64>) -> Result<(), ErrorApp> {
        match self.repositorio.obtener_forma_pago_por_nombre(nombre)? {
            Some(otra) if Some(otra.id) != propio => {
                Err(ErrorApp::Duplicado { entidad: ENTIDAD, campo: "nombre", valor: nombre.to_string() })
            }
            _ => Ok(()),
        }
    }
}

/// Casos de uso de las listas de familias y rutas.
#[derive(Clone)]
pub struct ServicioListas {
    repositorio: Arc<dyn RepositorioListas>,
}

impl ServicioListas {
    pub fn new(repositorio: Arc<dyn RepositorioListas>) -> Self {
        Self { repositorio }
    }

    pub fn obtener(&self, lista: Lista) -> Result<Vec<String>, ErrorApp> {
        Ok(self.repositorio.obtener_lista(lista)?)
    }

    /// Sustituye la lista: se recortan los elementos y se quitan vacíos y repetidos.
    pub fn guardar(&self, lista: Lista, valores: Vec<String>) -> Result<Vec<String>, ErrorApp> {
        let valores = listas::validar_lista(valores)?;
        self.repositorio.guardar_lista(lista, &valores)?;
        Ok(valores)
    }
}

#[cfg(test)]
mod tests {
    use factora_core::plazos::Vencimiento;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;

    #[test]
    fn formas_de_pago_con_nombre_unico() {
        let s = ServicioFormasPago::new(Arc::new(RepositoriosEnMemoria::default()));
        let f = s.crear(FormaPago { nombre: "30/60".into(), vencimientos: vec![] }).unwrap();
        assert_eq!(f.forma.vencimientos, [Vencimiento::Meses(1), Vencimiento::Meses(2)]);
        let repetida = FormaPago { nombre: "30/60".into(), vencimientos: vec![Vencimiento::Dias(10)] };
        assert!(matches!(s.crear(repetida.clone()), Err(ErrorApp::Duplicado { campo: "nombre", .. })));
        let cambiada = s.actualizar(f.id, repetida).unwrap();
        assert_eq!(cambiada.forma.vencimientos, [Vencimiento::Dias(10)]);
        assert_eq!(s.listar().unwrap().len(), 1);
        s.borrar(f.id).unwrap();
        assert!(matches!(s.obtener(f.id), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn listas_normalizadas() {
        let s = ServicioListas::new(Arc::new(RepositoriosEnMemoria::default()));
        assert!(s.obtener(Lista::Rutas).unwrap().is_empty());
        let guardada = s.guardar(Lista::Rutas, vec!["Norte ".into(), "norte".into(), "Sur".into()]).unwrap();
        assert_eq!(guardada, ["Norte", "Sur"]);
        assert_eq!(s.obtener(Lista::Rutas).unwrap(), guardada);
        assert!(s.obtener(Lista::Familias).unwrap().is_empty());
    }
}
