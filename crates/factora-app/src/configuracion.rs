//! Configuración de funcionamiento de la empresa y la regla de límite de tiques.

use std::sync::Arc;

use factora_core::configuracion::Configuracion;
use factora_core::documento::{Documento, Estado, TipoDocumento};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reglas::ReglaDocumentos;

/// Puerto: configuración de la empresa abierta (una por base de datos).
pub trait RepositorioConfiguracion: Send + Sync {
    /// `None` si nunca se ha guardado (se usan los valores por omisión).
    fn obtener_configuracion(&self) -> Result<Option<Configuracion>, ErrorRepositorio>;
    fn guardar_configuracion(&self, configuracion: &Configuracion) -> Result<(), ErrorRepositorio>;
}

#[derive(Clone)]
pub struct ServicioConfiguracion {
    repositorio: Arc<dyn RepositorioConfiguracion>,
}

impl ServicioConfiguracion {
    pub fn new(repositorio: Arc<dyn RepositorioConfiguracion>) -> Self {
        Self { repositorio }
    }

    pub fn obtener(&self) -> Result<Configuracion, ErrorApp> {
        Ok(self.repositorio.obtener_configuracion()?.unwrap_or_default())
    }

    pub fn actualizar(&self, configuracion: Configuracion) -> Result<Configuracion, ErrorApp> {
        let configuracion = configuracion.validar()?;
        self.repositorio.guardar_configuracion(&configuracion)?;
        Ok(configuracion)
    }

    /// Vuelve a los valores por omisión.
    pub fn restablecer(&self) -> Result<Configuracion, ErrorApp> {
        self.actualizar(Configuracion::default())
    }
}

/// Impide guardar tiques por encima del límite de factura simplificada configurado.
pub struct ReglaLimiteTiques {
    repositorio: Arc<dyn RepositorioConfiguracion>,
}

impl ReglaLimiteTiques {
    pub fn new(repositorio: Arc<dyn RepositorioConfiguracion>) -> Self {
        Self { repositorio }
    }
}

impl ReglaDocumentos for ReglaLimiteTiques {
    fn comprobar(&self, _anterior: Option<&Documento>, nuevo: Option<&Documento>) -> Result<(), ErrorApp> {
        let Some(doc) = nuevo.filter(|d| d.datos.tipo == TipoDocumento::Tique && d.estado != Estado::Anulado) else {
            return Ok(());
        };
        let configuracion = self.repositorio.obtener_configuracion()?.unwrap_or_default();
        configuracion.comprobar_tique(doc.totales.total).map_err(|mensaje| ErrorApp::NoPermitido { mensaje })
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_core::documento::{DatosDocumento, Linea};
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::app_de_prueba;

    #[test]
    fn obtiene_valores_por_omision_y_guarda_validando() {
        let app = app_de_prueba();
        assert_eq!(app.configuracion.obtener().unwrap(), Configuracion::default());
        let c = Configuracion { texto_copia: " Copia ".into(), ..Default::default() };
        assert_eq!(app.configuracion.actualizar(c).unwrap().texto_copia, "Copia");
        assert_eq!(app.configuracion.obtener().unwrap().texto_copia, "Copia");
        let mal = Configuracion { sufijo_recibos: "x".into(), ..Default::default() };
        assert!(matches!(app.configuracion.actualizar(mal), Err(ErrorApp::Validacion { .. })));
        assert_eq!(app.configuracion.restablecer().unwrap().texto_copia, "COPIA");
    }

    fn tique(precio: rust_decimal::Decimal) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(TipoDocumento::Tique, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        d.lineas = vec![Linea { descripcion: "Venta".into(), precio, iva: dec!(21), ..Default::default() }];
        d
    }

    #[test]
    fn los_tiques_no_superan_el_limite_configurado() {
        let app = app_de_prueba();
        assert!(app.documentos.crear(tique(dec!(330)), true).is_ok(), "399,30 € con IVA");
        let error = app.documentos.crear(tique(dec!(331)), true).unwrap_err();
        assert!(matches!(&error, ErrorApp::NoPermitido { mensaje } if mensaje.contains("400")), "{error:?}");

        let borrador = app.documentos.crear(tique(dec!(10)), false).unwrap();
        assert!(app.documentos.actualizar(borrador.id, tique(dec!(1000))).is_err());

        let sin_limite = Configuracion { limite_tique: dec!(3000), ..Default::default() };
        app.configuracion.actualizar(sin_limite).unwrap();
        assert!(app.documentos.crear(tique(dec!(1000)), true).is_ok());
        let mut factura = tique(dec!(5000));
        factura.tipo = TipoDocumento::Factura;
        factura.tercero.nombre = "Cliente".into();
        factura.tercero.nif = "75546719E".into();
        assert!(app.documentos.crear(factura, true).is_ok(), "el límite solo afecta a los tiques");
    }
}
