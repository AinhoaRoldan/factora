//! Registros de facturación Veri*factu (sin envío a la AEAT): alta y anulación encadenadas,
//! verificación de la cadena y URL del QR para imprimir.

use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::documento::{Documento, TipoDocumento};
use factora_core::verifactu::{self, Contexto, FiltroRegistros, PaginaRegistros, RegistroFacturacion};
use factora_core::verifactu_xml::{DatosEnvio, Relacionadas};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reloj::Reloj;
use crate::{RepositorioDocumentos, RepositorioEmpresa};

/// Puerto: registros de facturación (solo se añaden; nunca se modifican ni borran).
pub trait RepositorioVerifactu: Send + Sync {
    fn ultimo_registro(&self) -> Result<Option<RegistroFacturacion>, ErrorRepositorio>;
    /// Añade el registro con los datos para enviarlo a la AEAT (se guardan juntos).
    fn anadir_registro(&self, registro: &mut RegistroFacturacion, datos: &DatosEnvio) -> Result<(), ErrorRepositorio>;
    /// Registros en orden de la cadena, opcionalmente por fecha de expedición.
    fn registros(&self, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Vec<RegistroFacturacion>, ErrorRepositorio>;
    /// Una página de registros que cumplen el filtro (fechas, texto en nº de factura o importe y
    /// estado ante la AEAT), los más recientes primero, y cuántos cumplen el filtro en total. El
    /// filtro y la paginación los resuelve el almacén, no el llamador.
    fn buscar_registros(&self, filtro: &FiltroRegistros) -> Result<PaginaRegistros, ErrorRepositorio>;
    /// Registro de alta de un documento.
    fn registro_alta(&self, documento_id: i64) -> Result<Option<RegistroFacturacion>, ErrorRepositorio>;
    /// Datos para enviar el registro a la AEAT (`None` en los anteriores a su guardado).
    fn datos_envio(&self, registro_id: i64) -> Result<Option<DatosEnvio>, ErrorRepositorio>;
    /// Añade al final de la cadena el registro que genera `generador` a partir del último (leído
    /// en la misma transacción, con el bloqueo de escritura tomado: no bifurca la cadena).
    fn anadir_registro_encadenado(
        &self,
        generador: &dyn Fn(Option<&RegistroFacturacion>) -> (RegistroFacturacion, DatosEnvio),
    ) -> Result<RegistroFacturacion, ErrorRepositorio>;
}

/// Genera el registro de facturación de un documento ya guardado, a partir del registro anterior de
/// la cadena. Se ejecuta **dentro de la transacción** que guarda el documento (ver
/// [`crate::RepositorioDocumentos::guardar_documentos_con_registros`]): la factura y su registro se
/// guardan juntos o no se guarda ninguno, y el encadenamiento se calcula con el último registro
/// firme (art. 9 del Reglamento: el registro se genera de forma simultánea a la expedición).
pub type GeneradorRegistro = Box<dyn Fn(&Documento, Option<&RegistroFacturacion>) -> (RegistroFacturacion, DatosEnvio) + Send>;

/// Puerto por el que [`crate::ServicioDocumentos`] pide el registro de las emisiones y anulaciones
/// fiscales.
pub trait RegistroFiscal: Send + Sync {
    /// Prepara (lee lo que haga falta fuera de la transacción) el generador del registro del
    /// documento; `None` si no genera registro (no es fiscal o sigue en borrador).
    fn preparar(&self, doc: &Documento) -> Result<Option<GeneradorRegistro>, ErrorApp>;
}

#[derive(Clone)]
pub struct ServicioVerifactu {
    repositorio: Arc<dyn RepositorioVerifactu>,
    documentos: Arc<dyn RepositorioDocumentos>,
    empresa: Arc<dyn RepositorioEmpresa>,
    reloj: Arc<dyn Reloj>,
}

impl ServicioVerifactu {
    pub fn new(
        repositorio: Arc<dyn RepositorioVerifactu>,
        documentos: Arc<dyn RepositorioDocumentos>,
        empresa: Arc<dyn RepositorioEmpresa>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { repositorio, documentos, empresa, reloj }
    }

    pub fn registros(&self, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Vec<RegistroFacturacion>, ErrorApp> {
        Ok(self.repositorio.registros(desde, hasta)?)
    }

    /// Registros que cumplen el filtro, página a página (los más recientes primero).
    pub fn buscar(&self, filtro: &FiltroRegistros) -> Result<PaginaRegistros, ErrorApp> {
        Ok(self.repositorio.buscar_registros(filtro)?)
    }

    /// Ids de los registros cuya huella o encadenamiento no cuadran (vacío = cadena íntegra).
    pub fn verificar(&self) -> Result<Vec<i64>, ErrorApp> {
        Ok(verifactu::verificar(&self.repositorio.registros(None, None)?))
    }

    /// URL del QR de un documento ya registrado.
    pub fn url_qr(&self, documento_id: i64) -> Result<Option<String>, ErrorApp> {
        Ok(self.repositorio.registro_alta(documento_id)?.map(|r| verifactu::url_qr(&r, true)))
    }
}

impl RegistroFiscal for ServicioVerifactu {
    fn preparar(&self, doc: &Documento) -> Result<Option<GeneradorRegistro>, ErrorApp> {
        if !doc.datos.tipo.es_fiscal() || doc.numero.is_none() {
            return Ok(None);
        }
        let empresa = self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })?;
        let rectificada = doc.rectifica.map(|id| self.documentos.obtener_documento(id)).transpose()?.flatten();
        let mut origenes = Vec::new();
        for &id in &doc.origenes {
            origenes.extend(self.documentos.obtener_documento(id)?);
        }
        let sustituidas: Vec<Documento> = origenes.into_iter().filter(|o| o.datos.tipo == TipoDocumento::Tique).collect();
        let reloj = self.reloj.clone();
        Ok(Some(Box::new(move |doc, anterior| {
            let contexto = Contexto { rectificada: rectificada.as_ref(), de_tiques: !sustituidas.is_empty() };
            let registro = verifactu::registro(doc, contexto, &empresa.nif, anterior, reloj.ahora());
            let relacionadas = Relacionadas { rectificada: rectificada.as_ref(), sustituidas: &sustituidas };
            let datos = DatosEnvio::de_documento(doc, &registro, anterior, &empresa.nombre, relacionadas);
            (registro, datos)
        })))
    }
}

/// Registro fiscal vacío (empresas sin Veri*factu o pruebas).
pub(crate) struct SinRegistro;

impl RegistroFiscal for SinRegistro {
    fn preparar(&self, _: &Documento) -> Result<Option<GeneradorRegistro>, ErrorApp> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_core::cliente::DatosCliente;
    use factora_core::documento::{DatosDocumento, Linea, Tercero};
    use factora_core::empresa::DatosEmpresa;
    use factora_core::verifactu::{TipoFactura, TipoRegistro};
    use rust_decimal_macros::dec;

    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, OpcionesConversion, RelojFijo};

    use super::*;

    fn app() -> Aplicacion {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos
            .guardar_empresa(&DatosEmpresa { codigo: "00001".into(), nombre: "ACME".into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() })
            .unwrap();
        let app = Aplicacion::con_reloj(repos, Arc::new(RelojFijo(NaiveDate::from_ymd_opt(2026, 10, 20).unwrap())));
        app.clientes.crear(DatosCliente { nombre: "Cliente 1".into(), nif: "75546719E".into(), ..Default::default() }).unwrap();
        app
    }

    fn datos(tipo: TipoDocumento) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        d.tercero = Tercero { id: Some(1), ..Default::default() };
        d.lineas = vec![Linea { descripcion: "x".into(), cantidad: dec!(1), precio: dec!(100), iva: dec!(21), ..Default::default() }];
        d
    }

    fn tipos(app: &Aplicacion) -> Vec<(TipoRegistro, Option<TipoFactura>, String)> {
        app.verifactu.registros(None, None).unwrap().into_iter().map(|r| (r.tipo, r.tipo_factura, r.num_serie)).collect()
    }

    #[test]
    fn solo_facturas_y_tiques_emitidos_generan_registro() {
        let app = app();
        app.documentos.crear(datos(TipoDocumento::Albaran), true).unwrap();
        let borrador = app.documentos.crear(datos(TipoDocumento::Factura), false).unwrap();
        assert!(tipos(&app).is_empty());
        app.documentos.emitir(borrador.id).unwrap();
        let mut tique = datos(TipoDocumento::Tique);
        tique.tercero = Tercero::default();
        app.documentos.crear(tique, true).unwrap();
        assert_eq!(
            tipos(&app),
            [(TipoRegistro::Alta, Some(TipoFactura::F1), "2600001".into()), (TipoRegistro::Alta, Some(TipoFactura::F2), "2600001".into())]
        );
        assert!(app.verifactu.verificar().unwrap().is_empty());
    }

    #[test]
    fn rectificativa_anulacion_y_factura_de_tiques() {
        let app = app();
        let f = app.documentos.crear(datos(TipoDocumento::Factura), true).unwrap();
        app.documentos.rectificar(f.id, "Devolución", None).unwrap();
        app.documentos.anular(f.id, "Error").unwrap();
        let mut tique = datos(TipoDocumento::Tique);
        tique.tercero = Tercero::default();
        let t = app.documentos.crear(tique, true).unwrap();
        let opciones = OpcionesConversion { tercero: Some(Tercero { id: Some(1), ..Default::default() }), ..Default::default() };
        app.documentos.convertir(&[t.id], TipoDocumento::Factura, opciones).unwrap();

        let registros = tipos(&app);
        assert_eq!(registros[1], (TipoRegistro::Alta, Some(TipoFactura::R1), "R/2600001".into()));
        assert_eq!(registros[2], (TipoRegistro::Anulacion, None, "2600001".into()));
        assert_eq!(registros[4].1, Some(TipoFactura::F3));
        assert!(app.verifactu.verificar().unwrap().is_empty());
        let qr = app.verifactu.url_qr(f.id).unwrap().unwrap();
        assert!(qr.contains("nif=12345671F&numserie=2600001&fecha=20-10-2026&importe=121.00"));
        assert_eq!(app.impresion.datos(f.id, 1).unwrap().qr, Some(qr));
    }

    #[test]
    fn la_busqueda_en_memoria_filtra_y_pagina_igual_que_el_almacen() {
        use factora_core::verifactu::{EstadoAeatFiltro, FiltroRegistros};
        let app = app();
        for _ in 0..3 {
            app.documentos.crear(datos(TipoDocumento::Factura), true).unwrap();
        }
        let buscar = |f: FiltroRegistros| app.verifactu.buscar(&f).unwrap();
        let pagina = buscar(FiltroRegistros { limite: Some(2), ..Default::default() });
        assert_eq!((pagina.total, pagina.registros.iter().map(|r| r.id).collect::<Vec<_>>()), (3, vec![3, 2]));
        assert_eq!(buscar(FiltroRegistros { texto: Some("2600002".into()), ..Default::default() }).total, 1);
        assert_eq!(buscar(FiltroRegistros { texto: Some("121,00".into()), ..Default::default() }).total, 3);
        assert_eq!(buscar(FiltroRegistros { estado: Some(EstadoAeatFiltro::Pendiente), ..Default::default() }).total, 3);
        assert_eq!(buscar(FiltroRegistros { estado: Some(EstadoAeatFiltro::Rechazado), ..Default::default() }).total, 0);
    }
}
