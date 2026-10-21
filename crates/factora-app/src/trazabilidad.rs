//! Casos de uso de trazabilidad: lotes de los artículos, existencias por lote, caducidades,
//! trazar un lote y la regla que comprueba el lote de las líneas de los documentos.

use std::sync::Arc;

use chrono::{Days, NaiveDate};
use factora_core::articulo::{Articulo, misma_familia};
use factora_core::documento::{Documento, FiltroDocumentos, Lado, TipoDocumento};
use factora_core::informes::Informe;
use factora_core::trazabilidad::{
    self, ExistenciaLote, LOTE_PENDIENTE, LoteDefinido, TrazaLote, caducan_antes, comprobar_lote, disponibles_fefo, existencias_lotes,
    siguiente_lote,
};
use factora_core::validacion::ErrorCampo;

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reglas::ReglaDocumentos;
use crate::{Reloj, RepositorioArticulos, RepositorioDocumentos, RepositorioVariantes};

/// Plazo por omisión del listado de caducidades.
pub const DIAS_AVISO_CADUCIDAD: u64 = 30;

/// Puerto: artículos con trazabilidad y lotes dados de alta a mano.
pub trait RepositorioLotes: Send + Sync {
    /// Ids de los artículos que llevan trazabilidad.
    fn articulos_con_trazabilidad(&self) -> Result<Vec<i64>, ErrorRepositorio>;
    fn fijar_trazabilidad_articulo(&self, articulo_id: i64, activa: bool) -> Result<(), ErrorRepositorio>;
    /// Lotes dados de alta (de un artículo o de todos).
    fn lotes_definidos(&self, articulo_id: Option<i64>) -> Result<Vec<LoteDefinido>, ErrorRepositorio>;
    /// Alta o modificación (la clave es artículo + lote).
    fn guardar_lote(&self, lote: &LoteDefinido) -> Result<(), ErrorRepositorio>;
    /// Devuelve `false` si no existía.
    fn borrar_lote(&self, articulo_id: i64, lote: &str) -> Result<bool, ErrorRepositorio>;
}

#[derive(Clone)]
pub struct ServicioTrazabilidad {
    lotes: Arc<dyn RepositorioLotes>,
    variantes: Arc<dyn RepositorioVariantes>,
    articulos: Arc<dyn RepositorioArticulos>,
    documentos: Arc<dyn RepositorioDocumentos>,
    reloj: Arc<dyn Reloj>,
}

const ENTIDAD: &str = "artículo";

fn validacion(campo: &'static str, mensaje: impl Into<String>) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![ErrorCampo { campo, mensaje: mensaje.into() }] }
}

impl ServicioTrazabilidad {
    pub fn new(
        lotes: Arc<dyn RepositorioLotes>,
        variantes: Arc<dyn RepositorioVariantes>,
        articulos: Arc<dyn RepositorioArticulos>,
        documentos: Arc<dyn RepositorioDocumentos>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { lotes, variantes, articulos, documentos, reloj }
    }

    fn articulo(&self, id: i64) -> Result<Articulo, ErrorApp> {
        self.articulos.obtener_articulo(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    fn activa(&self) -> Result<bool, ErrorApp> {
        Ok(self.variantes.obtener_configuracion_variantes()?.unwrap_or_default().usar_trazabilidad)
    }

    pub fn tiene_trazabilidad(&self, articulo_id: i64) -> Result<bool, ErrorApp> {
        self.articulo(articulo_id)?;
        Ok(self.lotes.articulos_con_trazabilidad()?.contains(&articulo_id))
    }

    /// Activa o desactiva la trazabilidad de un artículo (la empresa debe tenerla activa).
    pub fn fijar_trazabilidad(&self, articulo_id: i64, activa: bool) -> Result<bool, ErrorApp> {
        self.articulo(articulo_id)?;
        if activa && !self.activa()? {
            return Err(ErrorApp::NoPermitido { mensaje: "la empresa no usa trazabilidad: actívala en la configuración".into() });
        }
        self.lotes.fijar_trazabilidad_articulo(articulo_id, activa)?;
        Ok(activa)
    }

    fn todos_los_lotes(&self, articulo_id: Option<i64>) -> Result<Vec<ExistenciaLote>, ErrorApp> {
        self.lotes_sin(articulo_id, None)
    }

    /// Lotes y existencias sin contar los movimientos del documento `excluido`.
    fn lotes_sin(&self, articulo_id: Option<i64>, excluido: Option<i64>) -> Result<Vec<ExistenciaLote>, ErrorApp> {
        let articulos = match articulo_id {
            Some(id) => vec![self.articulo(id)?],
            None => self.articulos.listar_articulos("")?,
        };
        let definidos = self.lotes.lotes_definidos(articulo_id)?;
        let mut documentos = self.documentos.documentos(&FiltroDocumentos::default())?;
        documentos.retain(|d| Some(d.id) != excluido);
        Ok(existencias_lotes(&articulos, &definidos, &documentos, self.reloj.hoy()))
    }

    /// Lotes conocidos (dados de alta o con movimientos) y sus existencias; de un artículo o de todos.
    pub fn lotes(&self, articulo_id: Option<i64>) -> Result<Vec<ExistenciaLote>, ErrorApp> {
        self.todos_los_lotes(articulo_id)
    }

    /// Lotes con existencias de un artículo para elegir en una venta, por orden FEFO (los
    /// caducados, al final). Al editar un documento se pasa su id para no descontar sus propias
    /// líneas. Vacío si el artículo no lleva trazabilidad.
    pub fn disponibles(&self, articulo_id: i64, documento_id: Option<i64>) -> Result<Vec<ExistenciaLote>, ErrorApp> {
        if !self.tiene_trazabilidad(articulo_id)? {
            return Ok(Vec::new());
        }
        Ok(disponibles_fefo(self.lotes_sin(Some(articulo_id), documento_id)?))
    }

    /// Da de alta o modifica un lote a mano. Sus existencias iniciales se suman a las del artículo.
    pub fn guardar_lote(&self, lote: LoteDefinido) -> Result<LoteDefinido, ErrorApp> {
        let lote = lote.validar()?;
        let mut articulo = self.articulo(lote.articulo_id)?;
        if !self.lotes.articulos_con_trazabilidad()?.contains(&articulo.id) {
            return Err(ErrorApp::NoPermitido { mensaje: format!("el artículo {} no tiene trazabilidad", articulo.datos.codigo) });
        }
        let anterior = self.lote_definido(articulo.id, &lote.lote)?.map(|l| l.existencias_iniciales).unwrap_or_default();
        self.lotes.guardar_lote(&lote)?;
        if anterior != lote.existencias_iniciales {
            articulo.datos.existencias_iniciales += lote.existencias_iniciales - anterior;
            self.articulos.actualizar_articulos(std::slice::from_ref(&articulo))?;
        }
        Ok(lote)
    }

    fn lote_definido(&self, articulo_id: i64, lote: &str) -> Result<Option<LoteDefinido>, ErrorApp> {
        Ok(self.lotes.lotes_definidos(Some(articulo_id))?.into_iter().find(|l| l.lote.eq_ignore_ascii_case(lote.trim())))
    }

    /// Borra un lote dado de alta a mano (sus existencias iniciales se restan del artículo). Si
    /// tiene movimientos sigue apareciendo, porque procede de los documentos.
    pub fn borrar_lote(&self, articulo_id: i64, lote: &str) -> Result<(), ErrorApp> {
        let mut articulo = self.articulo(articulo_id)?;
        let Some(definido) = self.lote_definido(articulo_id, lote)? else {
            return Err(validacion("lote", format!("el lote «{lote}» no está dado de alta en el artículo")));
        };
        self.lotes.borrar_lote(articulo_id, &definido.lote)?;
        if !definido.existencias_iniciales.is_zero() {
            articulo.datos.existencias_iniciales -= definido.existencias_iniciales;
            self.articulos.actualizar_articulos(std::slice::from_ref(&articulo))?;
        }
        Ok(())
    }

    /// Lote propuesto para una entrada nueva: el siguiente al mayor del artículo.
    pub fn siguiente_lote(&self, articulo_id: i64) -> Result<String, ErrorApp> {
        let lotes = self.todos_los_lotes(Some(articulo_id))?;
        Ok(siguiente_lote(lotes.iter().map(|l| l.lote.as_str())))
    }

    fn hasta_por_omision(&self) -> NaiveDate {
        let hoy = self.reloj.hoy();
        hoy.checked_add_days(Days::new(DIAS_AVISO_CADUCIDAD)).unwrap_or(hoy)
    }

    /// Lotes con existencias que caducan en `hasta` o antes (por omisión, en los próximos 30
    /// días), incluidos los ya caducados, ordenados por caducidad.
    pub fn caducidades(&self, hasta: Option<NaiveDate>, familia: Option<&str>) -> Result<Vec<ExistenciaLote>, ErrorApp> {
        let hasta = hasta.unwrap_or_else(|| self.hasta_por_omision());
        let lotes = self.todos_los_lotes(None)?;
        let lotes = lotes.into_iter().filter(|l| familia.is_none_or(|f| f.trim().is_empty() || misma_familia(f, &l.familia))).collect();
        Ok(caducan_antes(lotes, hasta))
    }

    /// Todas las entradas (de qué proveedor) y salidas (a qué clientes) de un lote.
    pub fn trazar(&self, codigo: &str, lote: &str) -> Result<TrazaLote, ErrorApp> {
        if lote.trim().is_empty() {
            return Err(validacion("lote", "es obligatorio"));
        }
        let articulo = self.articulos.obtener_articulo_por_codigo(codigo.trim())?;
        let documentos = self.documentos.documentos(&FiltroDocumentos::default())?;
        let mut traza = trazabilidad::trazar(articulo.as_ref(), codigo, lote, &documentos);
        if let Some(a) = &articulo
            && let Some(definido) = self.lote_definido(a.id, lote)?
        {
            traza.caducidad = definido.caducidad.or(traza.caducidad);
            traza.entradas += definido.existencias_iniciales;
        }
        Ok(traza)
    }

    pub fn informe_existencias(&self, codigo: Option<&str>) -> Result<Informe, ErrorApp> {
        let articulo_id = match codigo.map(str::trim).filter(|c| !c.is_empty()) {
            Some(c) => Some(self.articulos.obtener_articulo_por_codigo(c)?.ok_or_else(|| validacion("codigo", format!("no existe el artículo {c}")))?.id),
            None => None,
        };
        Ok(trazabilidad::informe_existencias_lotes(&self.lotes(articulo_id)?))
    }

    pub fn informe_caducidades(&self, hasta: Option<NaiveDate>, familia: Option<&str>) -> Result<Informe, ErrorApp> {
        let hasta = hasta.unwrap_or_else(|| self.hasta_por_omision());
        Ok(trazabilidad::informe_caducidades(&self.caducidades(Some(hasta), familia)?, hasta))
    }

    pub fn informe_traza(&self, codigo: &str, lote: &str) -> Result<Informe, ErrorApp> {
        Ok(trazabilidad::informe_traza(&self.trazar(codigo, lote)?))
    }

    /// Lotes con existencias de un artículo, para elegir en una venta.
    fn lotes_con_entrada(&self, articulo_id: i64) -> Result<Vec<String>, ErrorApp> {
        Ok(self.todos_los_lotes(Some(articulo_id))?.into_iter().filter(|l| l.definido || !l.entradas.is_zero()).map(|l| l.lote).collect())
    }
}

/// Comprueba el lote de las líneas: la empresa y el artículo deben llevar trazabilidad, el lote
/// debe tener un formato válido y, en las ventas que mueven existencias, existir en el artículo
/// (las compras crean el lote). El lote provisional `***PDTE` solo vale en pedidos sin recibir.
pub struct ReglaTrazabilidad {
    servicio: ServicioTrazabilidad,
}

impl ReglaTrazabilidad {
    pub fn new(servicio: ServicioTrazabilidad) -> Self {
        Self { servicio }
    }
}

impl ReglaDocumentos for ReglaTrazabilidad {
    fn comprobar(&self, _anterior: Option<&Documento>, nuevo: Option<&Documento>) -> Result<(), ErrorApp> {
        let Some(doc) = nuevo else { return Ok(()) };
        let lineas: Vec<_> = doc.datos.lineas.iter().enumerate().filter(|(_, l)| !l.comentario && !l.lote.is_empty()).collect();
        if lineas.is_empty() {
            return Ok(());
        }
        if !self.servicio.activa()? {
            return Err(validacion("lineas", "la empresa no usa trazabilidad: las líneas no pueden llevar lote"));
        }
        let con_trazabilidad = self.servicio.lotes.articulos_con_trazabilidad()?;
        for (i, l) in lineas {
            let n = i + 1;
            comprobar_lote(&l.lote).map_err(|e| validacion("lineas", format!("línea {n}: {e}")))?;
            let Some(articulo_id) = l.articulo_id.filter(|id| con_trazabilidad.contains(id)) else {
                return Err(validacion("lineas", format!("línea {n}: el artículo {} no lleva trazabilidad", l.codigo)));
            };
            if l.lote == LOTE_PENDIENTE {
                if doc.datos.tipo != TipoDocumento::PedidoProveedor || doc.signo_stock() != 0 {
                    return Err(validacion("lineas", format!("línea {n}: ***PDTE solo vale en pedidos pendientes de recibir")));
                }
                continue;
            }
            if doc.datos.tipo.lado() == Lado::Venta
                && doc.signo_stock() != 0
                && l.mueve_stock
                && !self.servicio.lotes_con_entrada(articulo_id)?.iter().any(|x| x.eq_ignore_ascii_case(&l.lote))
            {
                return Err(validacion("lineas", format!("línea {n}: el artículo {} no tiene el lote {}", l.codigo, l.lote)));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use factora_core::articulo::DatosArticulo;
    use factora_core::documento::{DatosDocumento, Linea};
    use factora_core::trazabilidad::EstadoLote;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::Aplicacion;
    use crate::pruebas::{app_de_prueba, fecha};

    fn preparar() -> (Aplicacion, Articulo) {
        let app = app_de_prueba();
        let a = app
            .articulos
            .crear(DatosArticulo { codigo: "YOG".into(), descripcion: "Yogur".into(), familia: "Lácteos".into(), ..Default::default() })
            .unwrap();
        app.variantes.activar(false, false, true).unwrap();
        app.trazabilidad.fijar_trazabilidad(a.id, true).unwrap();
        (app, a)
    }

    fn linea(a: &Articulo, lote: &str, caducidad: Option<NaiveDate>, cantidad: Decimal) -> Linea {
        Linea {
            articulo_id: Some(a.id),
            codigo: a.datos.codigo.clone(),
            descripcion: "Yogur".into(),
            lote: lote.into(),
            caducidad,
            cantidad,
            precio: dec!(1),
            iva: dec!(10),
            ..Default::default()
        }
    }

    fn documento(tipo: TipoDocumento, f: NaiveDate, tercero: &str, lineas: Vec<Linea>) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(tipo, f);
        d.tercero.nombre = tercero.into();
        d.tercero.nif = "75546719E".into();
        d.referencia_externa = "F-1".into();
        d.lineas = lineas;
        d
    }

    #[test]
    fn compras_crean_lotes_y_ventas_los_consumen() {
        let (app, a) = preparar();
        assert_eq!(app.trazabilidad.siguiente_lote(a.id).unwrap(), "AA-0000");
        app.documentos.crear(documento(TipoDocumento::Gasto, fecha(1, 10), "Granja", vec![linea(&a, "AA-0000", Some(fecha(5, 11)), dec!(100))]), true).unwrap();
        app.documentos.crear(documento(TipoDocumento::Gasto, fecha(2, 10), "Granja", vec![linea(&a, "AA-0001", Some(fecha(1, 10)), dec!(10))]), true).unwrap();
        app.documentos.crear(documento(TipoDocumento::Albaran, fecha(3, 10), "Bar", vec![linea(&a, "aa-0000", None, dec!(40))]), true).unwrap();
        let error = app.documentos.crear(documento(TipoDocumento::Albaran, fecha(3, 10), "Bar", vec![linea(&a, "ZZ-1", None, dec!(1))]), true).unwrap_err();
        assert!(format!("{error:?}").contains("no tiene el lote ZZ-1"), "{error:?}");
        assert!(app.documentos.crear(documento(TipoDocumento::Presupuesto, fecha(3, 10), "Bar", vec![linea(&a, "ZZ-1", None, dec!(1))]), true).is_ok(), "no mueve existencias");

        let lotes = app.trazabilidad.lotes(Some(a.id)).unwrap();
        let resumen: Vec<_> = lotes.iter().map(|l| (l.lote.as_str(), l.existencias, l.estado)).collect();
        assert_eq!(resumen, [("AA-0000", dec!(60), EstadoLote::Vigente), ("AA-0001", dec!(10), EstadoLote::Caducado)]);
        assert_eq!(app.articulos.obtener(a.id).unwrap().existencias, dec!(70));
        assert_eq!(app.trazabilidad.siguiente_lote(a.id).unwrap(), "AA-0002");

        let caducan = app.trazabilidad.caducidades(None, None).unwrap();
        assert_eq!(caducan.iter().map(|l| l.lote.as_str()).collect::<Vec<_>>(), ["AA-0001", "AA-0000"], "hoy + 30 días");
        assert_eq!(app.trazabilidad.caducidades(Some(fecha(31, 10)), Some("lácteos")).unwrap().len(), 1);
        assert!(app.trazabilidad.caducidades(None, Some("Otra")).unwrap().is_empty());

        let traza = app.trazabilidad.trazar("YOG", "AA-0000").unwrap();
        assert_eq!(traza.movimientos.iter().map(|m| (m.tercero.as_str(), m.cantidad)).collect::<Vec<_>>(), [("Granja", dec!(100)), ("Bar", dec!(-40))]);
        let informe = app.trazabilidad.informe_traza("YOG", "AA-0000").unwrap();
        assert_eq!(informe.totales.unwrap()[5..], ["100", "40"]);
        assert!(app.trazabilidad.informe_caducidades(None, None).unwrap().subtitulo.contains("19/11/2026"));
        assert_eq!(app.trazabilidad.informe_existencias(Some("YOG")).unwrap().filas.len(), 2);
    }

    #[test]
    fn lotes_disponibles_para_vender() {
        let (app, a) = preparar();
        app.documentos.crear(documento(TipoDocumento::Gasto, fecha(1, 10), "Granja", vec![linea(&a, "AA-0000", Some(fecha(5, 12)), dec!(10))]), true).unwrap();
        app.documentos.crear(documento(TipoDocumento::Gasto, fecha(2, 10), "Granja", vec![linea(&a, "AA-0001", Some(fecha(5, 11)), dec!(10))]), true).unwrap();
        app.documentos.crear(documento(TipoDocumento::Gasto, fecha(2, 10), "Granja", vec![linea(&a, "AA-0002", Some(fecha(5, 11)), dec!(4))]), true).unwrap();
        let venta = app.documentos.crear(documento(TipoDocumento::Albaran, fecha(3, 10), "Bar", vec![linea(&a, "AA-0002", None, dec!(4))]), true).unwrap();
        let lotes = |doc| app.trazabilidad.disponibles(a.id, doc).unwrap().into_iter().map(|l| (l.lote, l.existencias)).collect::<Vec<_>>();
        assert_eq!(lotes(None), [("AA-0001".to_string(), dec!(10)), ("AA-0000".to_string(), dec!(10))], "FEFO y sin el agotado");
        assert_eq!(lotes(Some(venta.id))[..2], [("AA-0001".to_string(), dec!(10)), ("AA-0002".to_string(), dec!(4))], "sin contar el propio documento");
        app.trazabilidad.fijar_trazabilidad(a.id, false).unwrap();
        assert!(lotes(None).is_empty());
        assert!(app.trazabilidad.disponibles(999, None).is_err());
    }

    #[test]
    fn lotes_a_mano_y_reglas() {
        let (app, a) = preparar();
        let lote = LoteDefinido { articulo_id: a.id, lote: "f-26/1".into(), caducidad: Some(fecha(1, 12)), existencias_iniciales: dec!(12) };
        assert_eq!(app.trazabilidad.guardar_lote(lote.clone()).unwrap().lote, "F-26/1");
        assert_eq!(app.articulos.obtener(a.id).unwrap().existencias, dec!(12), "las iniciales del lote suman al artículo");
        app.trazabilidad.guardar_lote(LoteDefinido { existencias_iniciales: dec!(5), ..lote.clone() }).unwrap();
        assert_eq!(app.articulos.obtener(a.id).unwrap().existencias, dec!(5));
        assert!(app.documentos.crear(documento(TipoDocumento::Factura, fecha(3, 10), "Bar", vec![linea(&a, "F-26/1", None, dec!(2))]), true).is_ok());
        let error = app.documentos.crear(documento(TipoDocumento::Factura, fecha(3, 10), "Bar", vec![linea(&a, "MAL_1", None, dec!(2))]), true).unwrap_err();
        assert!(format!("{error:?}").contains("solo admite"), "{error:?}");
        app.trazabilidad.borrar_lote(a.id, "f-26/1").unwrap();
        assert_eq!(app.articulos.obtener(a.id).unwrap().existencias, dec!(-2));
        assert!(app.trazabilidad.borrar_lote(a.id, "F-26/1").is_err());

        // ***PDTE solo en pedidos pendientes.
        let pedido = documento(TipoDocumento::PedidoProveedor, fecha(3, 10), "Granja", vec![linea(&a, LOTE_PENDIENTE, None, dec!(5))]);
        assert!(app.documentos.crear(pedido, true).is_ok());
        let gasto = documento(TipoDocumento::Gasto, fecha(3, 10), "Granja", vec![linea(&a, LOTE_PENDIENTE, None, dec!(5))]);
        assert!(app.documentos.crear(gasto, true).is_err());

        // Artículo sin trazabilidad o empresa sin ella.
        app.trazabilidad.fijar_trazabilidad(a.id, false).unwrap();
        assert!(!app.trazabilidad.tiene_trazabilidad(a.id).unwrap());
        let error = app.documentos.crear(documento(TipoDocumento::Gasto, fecha(3, 10), "Granja", vec![linea(&a, "L1", None, dec!(5))]), true).unwrap_err();
        assert!(format!("{error:?}").contains("no lleva trazabilidad"), "{error:?}");
        assert!(app.trazabilidad.guardar_lote(lote).is_err());
        app.variantes.activar(false, false, false).unwrap();
        assert!(matches!(app.trazabilidad.fijar_trazabilidad(a.id, true), Err(ErrorApp::NoPermitido { .. })));
    }
}
