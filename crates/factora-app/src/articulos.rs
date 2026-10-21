use std::sync::Arc;

use factora_core::articulo::{Articulo, DatosArticulo, FiltroArticulos, TARIFAS, coste_de_linea};
use factora_core::documento::{Documento, Estado, TipoDocumento};
use factora_core::validacion::ErrorCampo;

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reglas::EfectoDocumentos;
use crate::{RepositorioConfiguracion, RepositorioEmpresa, RepositorioProveedores};

const ENTIDAD: &str = "artículo";

/// Puerto de persistencia de artículos. Las existencias que devuelve son las iniciales más los
/// movimientos de las líneas de documentos que mueven existencias (`Documento::signo_stock`).
pub trait RepositorioArticulos: Send + Sync {
    /// Artículos cuyo código, descripción, referencia del proveedor o código de barras contienen
    /// `texto` (sin distinguir mayúsculas), ordenados por código. Vacío = todos.
    fn listar_articulos(&self, texto: &str) -> Result<Vec<Articulo>, ErrorRepositorio>;
    fn obtener_articulo(&self, id: i64) -> Result<Option<Articulo>, ErrorRepositorio>;
    fn obtener_articulo_por_codigo(&self, codigo: &str) -> Result<Option<Articulo>, ErrorRepositorio>;
    fn insertar_articulo(&self, datos: &DatosArticulo) -> Result<Articulo, ErrorRepositorio>;
    /// Guarda los datos de varios artículos en una transacción (las existencias no se guardan).
    fn actualizar_articulos(&self, articulos: &[Articulo]) -> Result<(), ErrorRepositorio>;
    /// Devuelve `false` si no existía. Las líneas de documentos conservan código y descripción.
    fn borrar_articulo(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Casos de uso del fichero de artículos.
#[derive(Clone)]
pub struct ServicioArticulos {
    articulos: Arc<dyn RepositorioArticulos>,
    proveedores: Arc<dyn RepositorioProveedores>,
    empresa: Arc<dyn RepositorioEmpresa>,
}

impl ServicioArticulos {
    pub fn new(
        articulos: Arc<dyn RepositorioArticulos>,
        proveedores: Arc<dyn RepositorioProveedores>,
        empresa: Arc<dyn RepositorioEmpresa>,
    ) -> Self {
        Self { articulos, proveedores, empresa }
    }

    pub fn listar(&self, filtro: &FiltroArticulos) -> Result<Vec<Articulo>, ErrorApp> {
        let articulos = self.articulos.listar_articulos(filtro.texto.trim())?;
        Ok(articulos.into_iter().filter(|a| filtro.admite(a)).collect())
    }

    /// Artículos con existencias por debajo del mínimo.
    pub fn bajo_minimos(&self) -> Result<Vec<Articulo>, ErrorApp> {
        self.listar(&FiltroArticulos { bajo_minimos: true, ..Default::default() })
    }

    pub fn obtener(&self, id: i64) -> Result<Articulo, ErrorApp> {
        self.articulos.obtener_articulo(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    /// Busca por código exacto (p. ej. leído con un lector de códigos de barras).
    pub fn obtener_por_codigo(&self, codigo: &str) -> Result<Option<Articulo>, ErrorApp> {
        Ok(self.articulos.obtener_articulo_por_codigo(codigo.trim())?)
    }

    pub fn crear(&self, datos: DatosArticulo) -> Result<Articulo, ErrorApp> {
        let datos = self.validar(datos)?;
        self.comprobar_codigo_libre(&datos.codigo, None)?;
        Ok(self.articulos.insertar_articulo(&datos)?)
    }

    pub fn actualizar(&self, id: i64, datos: DatosArticulo) -> Result<Articulo, ErrorApp> {
        let actual = self.obtener(id)?;
        let datos = self.validar(datos)?;
        self.comprobar_codigo_libre(&datos.codigo, Some(id))?;
        let existencias = actual.existencias - actual.datos.existencias_iniciales + datos.existencias_iniciales;
        let articulo = Articulo { id, datos, existencias };
        self.articulos.actualizar_articulos(std::slice::from_ref(&articulo))?;
        Ok(articulo)
    }

    pub fn borrar(&self, id: i64) -> Result<(), ErrorApp> {
        if self.articulos.borrar_articulo(id)? { Ok(()) } else { Err(ErrorApp::NoEncontrado { entidad: ENTIDAD, id }) }
    }

    /// Recalcula los precios mientras se edita la ficha, sin guardar: las tarifas con margen siguen
    /// a la compra y, si se indica la tarifa cuyo precio se acaba de escribir (0, 1 o 2), su margen
    /// se ajusta a ese precio.
    pub fn recalcular(&self, mut datos: DatosArticulo, tarifa_editada: Option<usize>) -> Result<DatosArticulo, ErrorApp> {
        if let Some(i) = tarifa_editada {
            if i >= TARIFAS {
                return Err(validacion("tarifas", "la tarifa editada debe ser 0, 1 o 2"));
            }
            datos.fijar_precio(i, datos.tarifas[i].precio);
        }
        datos.aplicar_margenes();
        Ok(datos)
    }

    fn validar(&self, datos: DatosArticulo) -> Result<DatosArticulo, ErrorApp> {
        let tipos = self.empresa.obtener_empresa()?.map(|e| e.tipos_iva).unwrap_or_default();
        let datos = datos.validar(&tipos)?;
        if let Some(id) = datos.proveedor_id
            && self.proveedores.obtener_proveedor(id)?.is_none()
        {
            return Err(validacion("proveedor_id", "el proveedor no existe"));
        }
        Ok(datos)
    }

    fn comprobar_codigo_libre(&self, codigo: &str, propio: Option<i64>) -> Result<(), ErrorApp> {
        match self.articulos.obtener_articulo_por_codigo(codigo)? {
            Some(otro) if Some(otro.id) != propio => {
                Err(ErrorApp::Duplicado { entidad: ENTIDAD, campo: "codigo", valor: codigo.to_string() })
            }
            _ => Ok(()),
        }
    }
}

/// Opción `actualizar_precio_compra`: al guardar un gasto, o un pedido a proveedor recibido, las
/// líneas con artículo fijan su precio de compra (con el descuento de la línea y sin IVA, salvo
/// que el artículo guarde sus precios con IVA) y las tarifas con margen lo siguen, como en la
/// ficha. Si el artículo aparece en varias líneas, manda la última.
pub struct ActualizarPrecioCompra {
    configuracion: Arc<dyn RepositorioConfiguracion>,
    articulos: Arc<dyn RepositorioArticulos>,
}

impl ActualizarPrecioCompra {
    pub fn new(configuracion: Arc<dyn RepositorioConfiguracion>, articulos: Arc<dyn RepositorioArticulos>) -> Self {
        Self { configuracion, articulos }
    }
}

impl EfectoDocumentos for ActualizarPrecioCompra {
    fn aplicar(&self, doc: &Documento) -> Result<(), ErrorApp> {
        let compra = match doc.datos.tipo {
            TipoDocumento::Gasto => doc.estado != Estado::Anulado,
            TipoDocumento::PedidoProveedor => doc.datos.recibido,
            _ => false,
        };
        if !compra || !doc.datos.lineas.iter().any(|l| l.articulo_id.is_some()) {
            return Ok(());
        }
        if !self.configuracion.obtener_configuracion()?.unwrap_or_default().actualizar_precio_compra {
            return Ok(());
        }
        // (artículo tal como estaba, artículo con el precio nuevo)
        let mut articulos: Vec<(Articulo, Articulo)> = Vec::new();
        for linea in &doc.datos.lineas {
            let Some(id) = linea.articulo_id else { continue };
            let posicion = match articulos.iter().position(|(a, _)| a.id == id) {
                Some(i) => i,
                None => match self.articulos.obtener_articulo(id)? {
                    Some(a) => {
                        articulos.push((a.clone(), a));
                        articulos.len() - 1
                    }
                    None => continue, // artículo borrado: la línea conserva su texto
                },
            };
            let articulo = &mut articulos[posicion].1;
            if let Some(coste) = coste_de_linea(linea, doc.datos.condiciones.iva_incluido, articulo.datos.iva_incluido) {
                articulo.datos.fijar_compra(coste);
            }
        }
        let cambiados: Vec<Articulo> = articulos.into_iter().filter(|(antes, ahora)| antes != ahora).map(|(_, a)| a).collect();
        if !cambiados.is_empty() {
            self.articulos.actualizar_articulos(&cambiados)?;
        }
        Ok(())
    }
}

pub(crate) fn validacion(campo: &'static str, mensaje: &str) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![ErrorCampo { campo, mensaje: mensaje.into() }] }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_core::articulo::Tarifa;
    use factora_core::documento::{DatosDocumento, Linea, TipoDocumento};
    use factora_core::empresa::DatosEmpresa;
    use factora_core::proveedor::DatosProveedor;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::Aplicacion;
    use crate::pruebas::RepositoriosEnMemoria;

    fn app() -> Aplicacion {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos
            .guardar_empresa(&DatosEmpresa {
                codigo: "00001".into(),
                nombre: "ACME".into(),
                nif: "12345671F".into(),
                ejercicio: 2026,
                ..Default::default()
            })
            .unwrap();
        Aplicacion::new(repos)
    }

    fn tornillo() -> DatosArticulo {
        let mut d = DatosArticulo {
            codigo: "TOR6".into(),
            descripcion: "Tornillo 6 mm".into(),
            familia: "Tornillería".into(),
            precio_compra: dec!(10.00),
            existencias_iniciales: dec!(100),
            existencias_minimas: dec!(20),
            ..Default::default()
        };
        d.tarifas[0] = Tarifa { margen: Some(dec!(25)), precio: Decimal::ZERO };
        d
    }

    fn linea(articulo: i64, cantidad: Decimal) -> Linea {
        Linea { articulo_id: Some(articulo), descripcion: "x".into(), cantidad, precio: dec!(1), iva: dec!(21), ..Default::default() }
    }

    fn documento(app: &Aplicacion, tipo: TipoDocumento, lineas: Vec<Linea>) -> i64 {
        let mut d = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        d.tercero.nombre = "Tercero".into();
        d.tercero.nif = "75546719E".into();
        d.referencia_externa = "F-1".into();
        d.lineas = lineas;
        app.documentos.crear(d, true).unwrap().id
    }

    #[test]
    fn alta_con_margenes_y_codigo_unico() {
        let app = app();
        let a = app.articulos.crear(tornillo()).unwrap();
        assert_eq!(a.datos.tarifas[0].precio, dec!(12.50));
        assert_eq!(a.existencias, dec!(100));
        assert!(matches!(app.articulos.crear(tornillo()), Err(ErrorApp::Duplicado { campo: "codigo", .. })));
        assert_eq!(app.articulos.obtener_por_codigo(" TOR6 ").unwrap().map(|a| a.id), Some(a.id));
    }

    #[test]
    fn iva_y_proveedor_deben_existir() {
        let app = app();
        let mal = DatosArticulo { iva: dec!(7), proveedor_id: Some(9), ..tornillo() };
        let error = app.articulos.crear(mal).unwrap_err();
        assert!(matches!(&error, ErrorApp::Validacion { errores } if errores[0].campo == "iva"));
        let error = app.articulos.crear(DatosArticulo { proveedor_id: Some(9), ..tornillo() }).unwrap_err();
        assert!(matches!(&error, ErrorApp::Validacion { errores } if errores[0].campo == "proveedor_id"));
        let p = app.proveedores.crear(DatosProveedor { nombre: "Sur".into(), ..Default::default() }).unwrap();
        assert!(app.articulos.crear(DatosArticulo { proveedor_id: Some(p.id), ..tornillo() }).is_ok());
    }

    #[test]
    fn existencias_con_los_movimientos_de_los_documentos() {
        let app = app();
        let a = app.articulos.crear(tornillo()).unwrap();
        documento(&app, TipoDocumento::Albaran, vec![linea(a.id, dec!(30))]);
        documento(&app, TipoDocumento::Gasto, vec![linea(a.id, dec!(5.5))]);
        documento(&app, TipoDocumento::Presupuesto, vec![linea(a.id, dec!(1000))]);
        assert_eq!(app.articulos.obtener(a.id).unwrap().existencias, dec!(75.5));
        assert!(app.articulos.bajo_minimos().unwrap().is_empty());
        documento(&app, TipoDocumento::Factura, vec![linea(a.id, dec!(60))]);
        assert_eq!(app.articulos.bajo_minimos().unwrap()[0].existencias, dec!(15.5));

        let cambio = DatosArticulo { existencias_iniciales: dec!(50), ..a.datos.clone() };
        assert_eq!(app.articulos.actualizar(a.id, cambio).unwrap().existencias, dec!(-34.5));
    }

    #[test]
    fn filtros_del_fichero() {
        let app = app();
        app.articulos.crear(tornillo()).unwrap();
        app.articulos.crear(DatosArticulo { codigo: "PIN1".into(), descripcion: "Pintura".into(), familia: "Pinturas".into(), ..Default::default() }).unwrap();
        let codigos = |f: FiltroArticulos| app.articulos.listar(&f).unwrap().into_iter().map(|a| a.datos.codigo).collect::<Vec<_>>();
        assert_eq!(codigos(FiltroArticulos::default()), ["PIN1", "TOR6"]);
        assert_eq!(codigos(FiltroArticulos { familia: Some("pinturas".into()), ..Default::default() }), ["PIN1"]);
        assert_eq!(codigos(FiltroArticulos { texto: "tornillo".into(), ..Default::default() }), ["TOR6"]);
    }

    #[test]
    fn recalcular_mientras_se_edita() {
        let app = app();
        let mut d = tornillo();
        d.precio_compra = dec!(20.00);
        assert_eq!(app.articulos.recalcular(d.clone(), None).unwrap().tarifas[0].precio, dec!(25.00));
        d.tarifas[0].precio = dec!(30.00);
        let r = app.articulos.recalcular(d.clone(), Some(0)).unwrap();
        assert_eq!((r.tarifas[0].margen, r.tarifas[0].precio), (Some(dec!(50)), dec!(30.00)));
        assert!(app.articulos.recalcular(d, Some(3)).is_err());
    }

    #[test]
    fn borrar() {
        let app = app();
        let a = app.articulos.crear(tornillo()).unwrap();
        app.articulos.borrar(a.id).unwrap();
        assert_eq!(app.articulos.borrar(a.id), Err(ErrorApp::NoEncontrado { entidad: "artículo", id: a.id }));
    }
}
