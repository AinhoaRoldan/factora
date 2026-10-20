//! Casos de uso del fichero de bienes de inversión: alta, modificación, baja, cuadro de
//! amortización y libro de bienes.

use std::sync::Arc;

use factora_core::documento::TipoDocumento;
use factora_core::fiscal::bienes::{Bien, CuadroAmortizacion, DatosBien, LibroBienes};

use crate::RepositorioDocumentos;
use crate::error::{ErrorApp, ErrorRepositorio};

const ENTIDAD: &str = "bien de inversión";

/// Puerto de persistencia de los bienes de inversión.
pub trait RepositorioBienes: Send + Sync {
    fn listar_bienes(&self) -> Result<Vec<Bien>, ErrorRepositorio>;
    fn obtener_bien(&self, id: i64) -> Result<Option<Bien>, ErrorRepositorio>;
    fn insertar_bien(&self, datos: &DatosBien) -> Result<Bien, ErrorRepositorio>;
    fn actualizar_bien(&self, bien: &Bien) -> Result<(), ErrorRepositorio>;
    fn borrar_bien(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

#[derive(Clone)]
pub struct ServicioBienes {
    bienes: Arc<dyn RepositorioBienes>,
    documentos: Arc<dyn RepositorioDocumentos>,
}

impl ServicioBienes {
    pub fn new(bienes: Arc<dyn RepositorioBienes>, documentos: Arc<dyn RepositorioDocumentos>) -> Self {
        Self { bienes, documentos }
    }

    pub fn listar(&self) -> Result<Vec<Bien>, ErrorApp> {
        Ok(self.bienes.listar_bienes()?)
    }

    pub fn obtener(&self, id: i64) -> Result<Bien, ErrorApp> {
        self.bienes.obtener_bien(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    pub fn crear(&self, datos: DatosBien) -> Result<Bien, ErrorApp> {
        let datos = self.preparar(datos, None)?;
        Ok(self.bienes.insertar_bien(&datos)?)
    }

    pub fn actualizar(&self, id: i64, datos: DatosBien) -> Result<Bien, ErrorApp> {
        self.obtener(id)?;
        let bien = Bien { id, datos: self.preparar(datos, Some(id))? };
        self.bienes.actualizar_bien(&bien)?;
        Ok(bien)
    }

    pub fn borrar(&self, id: i64) -> Result<(), ErrorApp> {
        if self.bienes.borrar_bien(id)? { Ok(()) } else { Err(ErrorApp::NoEncontrado { entidad: ENTIDAD, id }) }
    }

    pub fn cuadro(&self, id: i64) -> Result<CuadroAmortizacion, ErrorApp> {
        Ok(CuadroAmortizacion::de(self.obtener(id)?))
    }

    pub fn libro(&self, ejercicio: i32, solo_amortizaciones: bool) -> Result<LibroBienes, ErrorApp> {
        Ok(LibroBienes::new(ejercicio, &self.listar()?, solo_amortizaciones))
    }

    /// Valida y, si hay gasto de origen, comprueba que existe, que no tiene ya otro bien y
    /// completa proveedor y número de factura desde él.
    fn preparar(&self, datos: DatosBien, propio: Option<i64>) -> Result<DatosBien, ErrorApp> {
        let mut datos = datos.validar()?;
        if let Some(gasto_id) = datos.gasto_id {
            let gasto = self
                .documentos
                .obtener_documento(gasto_id)?
                .filter(|d| d.datos.tipo == TipoDocumento::Gasto)
                .ok_or(ErrorApp::NoEncontrado { entidad: "gasto", id: gasto_id })?;
            if self.listar()?.iter().any(|b| b.datos.gasto_id == Some(gasto_id) && Some(b.id) != propio) {
                return Err(ErrorApp::Duplicado { entidad: ENTIDAD, campo: "gasto_id", valor: gasto.numero_visible() });
            }
            if datos.proveedor.is_empty() {
                datos.proveedor = gasto.datos.tercero.nombre.clone();
            }
            if datos.referencia_factura.is_empty() {
                datos.referencia_factura = gasto.datos.referencia_externa.clone();
            }
        }
        Ok(datos)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_core::documento::{DatosDocumento, Linea, Tercero};
    use factora_core::empresa::DatosEmpresa;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, RelojFijo, RepositorioEmpresa};

    fn fecha(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn app() -> Aplicacion {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos.guardar_empresa(&DatosEmpresa { codigo: "00001".into(), nombre: "ACME".into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() }).unwrap();
        Aplicacion::con_reloj(repos, Arc::new(RelojFijo(fecha(10, 20))))
    }

    #[test]
    fn alta_con_gasto_de_origen_cuadro_y_libro() {
        let app = app();
        let mut g = DatosDocumento::nuevo(TipoDocumento::Gasto, fecha(7, 1));
        g.tercero = Tercero { nombre: "Informática SL".into(), nif: "B12345674".into(), ..Default::default() };
        g.referencia_externa = "F-88".into();
        g.lineas = vec![Linea { descripcion: "Ordenador".into(), precio: dec!(1200), iva: dec!(21), ..Default::default() }];
        let gasto = app.documentos.crear(g, true).unwrap();

        let datos = DatosBien { gasto_id: Some(gasto.id), iva: dec!(21), ..DatosBien::nuevo("Ordenador", fecha(7, 1), dec!(1200), dec!(25)) };
        let bien = app.bienes.crear(datos.clone()).unwrap();
        assert_eq!((bien.datos.proveedor.as_str(), bien.datos.referencia_factura.as_str()), ("Informática SL", "F-88"));
        assert!(matches!(app.bienes.crear(datos), Err(ErrorApp::Duplicado { .. })));

        let cuadro = app.bienes.cuadro(bien.id).unwrap();
        assert_eq!(cuadro.cuota_anual, dec!(300.00));
        assert_eq!(cuadro.filas[0].cuota, dec!(151.23));
        assert_eq!(app.bienes.libro(2026, false).unwrap().sumas.amortizacion_ejercicio, dec!(151.23));
        assert!(app.bienes.libro(2025, false).unwrap().filas.is_empty());

        let baja = DatosBien { fecha_baja: Some(fecha(12, 31)), importe_venta: dec!(1000), ..bien.datos.clone() };
        let bien = app.bienes.actualizar(bien.id, baja).unwrap();
        assert_eq!(app.bienes.cuadro(bien.id).unwrap().variacion_patrimonial, Some(dec!(-48.77)));
        app.bienes.borrar(bien.id).unwrap();
        assert!(matches!(app.bienes.borrar(bien.id), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn gasto_de_origen_inexistente_y_validacion() {
        let app = app();
        let datos = DatosBien { gasto_id: Some(99), ..DatosBien::nuevo("Mesa", fecha(1, 1), dec!(100), dec!(10)) };
        assert!(matches!(app.bienes.crear(datos), Err(ErrorApp::NoEncontrado { entidad: "gasto", .. })));
        assert!(matches!(app.bienes.crear(DatosBien::nuevo("", fecha(1, 1), dec!(100), dec!(10))), Err(ErrorApp::Validacion { .. })));
    }
}
