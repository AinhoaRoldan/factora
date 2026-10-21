//! Avisos al abrir la empresa: albaranes sin facturar próximos al plazo legal de facturación
//! (opciones `aviso_albaranes` y `dias_aviso_albaranes` de la configuración).

use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::albaranes::{self, AlbaranPorFacturar};
use factora_core::documento::{Estado, FiltroDocumentos, TipoDocumento};
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::reloj::Reloj;
use crate::{RepositorioConfiguracion, RepositorioDocumentos};

/// Albaranes por facturar cuyo límite legal llega en `dias` días o menos (o ya ha pasado).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct AvisoAlbaranes {
    /// La opción de avisar al abrir la empresa está activada.
    pub activo: bool,
    /// Días de antelación con que se ha hecho la consulta.
    pub dias: u32,
    pub hoy: NaiveDate,
    /// Del más urgente al menos.
    pub albaranes: Vec<AlbaranPorFacturar>,
}

#[derive(Clone)]
pub struct ServicioAvisos {
    documentos: Arc<dyn RepositorioDocumentos>,
    configuracion: Arc<dyn RepositorioConfiguracion>,
    reloj: Arc<dyn Reloj>,
}

impl ServicioAvisos {
    pub fn new(documentos: Arc<dyn RepositorioDocumentos>, configuracion: Arc<dyn RepositorioConfiguracion>, reloj: Arc<dyn Reloj>) -> Self {
        Self { documentos, configuracion, reloj }
    }

    /// El aviso que se muestra al abrir la empresa: sin albaranes si la opción está desactivada.
    pub fn albaranes_al_abrir(&self) -> Result<AvisoAlbaranes, ErrorApp> {
        let aviso = self.albaranes_por_facturar(None)?;
        Ok(if aviso.activo { aviso } else { AvisoAlbaranes { albaranes: Vec::new(), ..aviso } })
    }

    /// Albaranes por facturar con `dias` de antelación (por omisión, los de la configuración),
    /// aunque el aviso al abrir esté desactivado.
    pub fn albaranes_por_facturar(&self, dias: Option<u32>) -> Result<AvisoAlbaranes, ErrorApp> {
        let configuracion = self.configuracion.obtener_configuracion()?.unwrap_or_default();
        let dias = dias.unwrap_or(configuracion.dias_aviso_albaranes);
        let hoy = self.reloj.hoy();
        let filtro = FiltroDocumentos { estado: Some(Estado::Emitido), sin_convertir: true, ..FiltroDocumentos::de(TipoDocumento::Albaran) };
        let documentos = self.documentos.documentos(&filtro)?;
        Ok(AvisoAlbaranes {
            activo: configuracion.aviso_albaranes,
            dias,
            hoy,
            albaranes: albaranes::por_facturar(&documentos, hoy, dias),
        })
    }
}

#[cfg(test)]
mod tests {
    use factora_core::configuracion::Configuracion;
    use factora_core::documento::{DatosDocumento, Linea};
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::{app_de_prueba, fecha};

    fn albaran(app: &crate::Aplicacion, f: NaiveDate) -> i64 {
        let mut d = DatosDocumento::nuevo(TipoDocumento::Albaran, f);
        d.tercero.nombre = "Cliente 1".into();
        d.tercero.nif = "75546719E".into();
        d.lineas = vec![Linea { descripcion: "Entrega".into(), precio: dec!(100), iva: dec!(21), ..Default::default() }];
        app.documentos.crear(d, true).unwrap().id
    }

    #[test]
    fn avisa_al_abrir_solo_con_la_opcion_activada() {
        // Hoy es 20/10/2026: lo entregado en septiembre debía facturarse hasta el 15/10.
        let app = app_de_prueba();
        let septiembre = albaran(&app, fecha(28, 9));
        albaran(&app, fecha(5, 10)); // límite 15/11: lejos
        assert!(app.avisos.albaranes_al_abrir().unwrap().albaranes.is_empty(), "desactivado por omisión");

        app.configuracion.actualizar(Configuracion { aviso_albaranes: true, ..Default::default() }).unwrap();
        let aviso = app.avisos.albaranes_al_abrir().unwrap();
        assert_eq!((aviso.activo, aviso.dias, aviso.hoy), (true, 5, fecha(20, 10)));
        assert_eq!(aviso.albaranes.iter().map(|a| (a.id, a.dias)).collect::<Vec<_>>(), [(septiembre, -5)]);

        let a_mes_vista = app.avisos.albaranes_por_facturar(Some(26)).unwrap();
        assert_eq!(a_mes_vista.albaranes.len(), 2);
        app.documentos.convertir(&[septiembre], TipoDocumento::Factura, Default::default()).unwrap();
        assert!(app.avisos.albaranes_al_abrir().unwrap().albaranes.is_empty(), "ya facturado");
    }
}
