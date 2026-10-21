//! Etiquetas de correspondencia (clientes y proveedores) y de artículos (precio y código de
//! barras), en PDF sobre hojas A4 de etiquetas (menú Otros de FactuCont).
//!
//! **Diferencia intencionada**: FactuCont acumula titulares con búsquedas sucesivas en una ventana;
//! Factora recibe la selección (ids con sus copias) o, si va vacía, todos los que cumplen los filtros.

use std::sync::Arc;

use factora_core::articulo::{Articulo, FiltroArticulos};
use factora_core::cliente::misma_ruta;
use factora_core::codigo_barras::{self, OpcionesSvg, Simbologia};
use factora_core::etiquetas::{self, EtiquetaArticulo, FormatoHoja};
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::impresion::Maquetador;
use crate::{RepositorioArticulos, RepositorioClientes, RepositorioProveedores, RepositorioVariantes};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum OrigenEtiquetas {
    #[default]
    Clientes,
    Proveedores,
}

/// Elemento elegido (cliente, proveedor o artículo) y cuántas etiquetas sacar de él.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Seleccion {
    pub id: i64,
    /// 0 = las copias generales de la solicitud.
    #[serde(default)]
    pub copias: u32,
    /// Etiquetas de artículos por talla y color: la combinación elegida. Sin talla ni color, todas
    /// las del artículo.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub talla: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
}

impl Seleccion {
    /// Elige la combinación (talla, color) del artículo `id`.
    fn admite(&self, id: i64, talla: &str, color: &str) -> bool {
        self.id == id
            && ((self.talla.is_empty() && self.color.is_empty())
                || (self.talla.eq_ignore_ascii_case(talla) && self.color.eq_ignore_ascii_case(color)))
    }
}

/// Etiquetas de correspondencia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SolicitudCorrespondencia {
    pub origen: OrigenEtiquetas,
    /// Titulares elegidos; vacío = todos los que cumplen los filtros.
    pub seleccion: Vec<Seleccion>,
    /// Texto en código, nombre o NIF.
    pub texto: String,
    /// Primeros dígitos del código postal (envíos por provincia o población).
    pub codigo_postal: String,
    /// Solo clientes: agente asignado.
    pub agente_id: Option<i64>,
    /// Solo clientes: ruta.
    pub ruta: Option<String>,
    /// Etiquetas por titular (por omisión 1).
    pub copias: u32,
    pub formato: FormatoHoja,
}

impl Default for SolicitudCorrespondencia {
    fn default() -> Self {
        Self {
            origen: OrigenEtiquetas::Clientes,
            seleccion: Vec::new(),
            texto: String::new(),
            codigo_postal: String::new(),
            agente_id: None,
            ruta: None,
            copias: 1,
            formato: FormatoHoja::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EtiquetaCorrespondencia {
    pub id: i64,
    pub codigo: String,
    pub lineas: Vec<String>,
    pub copias: u32,
}

fn ean13() -> Simbologia {
    Simbologia::Ean13
}

/// Etiquetas de artículos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SolicitudEtiquetasArticulos {
    /// Artículos elegidos; vacío = todos los que cumplen los filtros.
    pub seleccion: Vec<Seleccion>,
    pub texto: String,
    pub familia: Option<String>,
    pub proveedor_id: Option<i64>,
    /// Etiquetas por artículo (por omisión 1).
    pub copias: u32,
    /// Tarifa de venta de la que se toma el precio (1 a 3).
    pub tarifa: u8,
    /// Precio con IVA (por omisión sí: es el que ve el comprador).
    pub con_iva: bool,
    #[serde(default = "ean13")]
    pub simbologia: Simbologia,
    /// Empresas con tallas o colores: una etiqueta por cada combinación talla × color en uso de
    /// los artículos que las tienen, con su talla y color y el código de barras compuesto.
    pub por_variantes: bool,
    pub formato: FormatoHoja,
}

impl Default for SolicitudEtiquetasArticulos {
    fn default() -> Self {
        Self {
            seleccion: Vec::new(),
            texto: String::new(),
            familia: None,
            proveedor_id: None,
            copias: 1,
            tarifa: 1,
            con_iva: true,
            simbologia: Simbologia::Ean13,
            por_variantes: false,
            formato: FormatoHoja::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EtiquetaArticuloElegida {
    #[serde(flatten)]
    pub etiqueta: EtiquetaArticulo,
    pub copias: u32,
}

/// Rejilla de la hoja ya calculada (mm) para la plantilla.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct HojaImprimible {
    pub filas: u32,
    pub columnas: u32,
    pub margen_superior: f64,
    pub margen_izquierdo: f64,
    pub separacion_horizontal: f64,
    pub separacion_vertical: f64,
    pub ancho: f64,
    pub alto: f64,
}

/// Contenido de una etiqueta para la plantilla.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EtiquetaImprimible {
    /// Dirección (correspondencia) o descripción (artículos).
    pub lineas: Vec<String>,
    /// Talla y color de la combinación («Talla 40 · Granate»), en las etiquetas por talla y color.
    pub variante: Option<String>,
    pub codigo: Option<String>,
    pub precio: Option<String>,
    /// Código de barras en SVG y su ancho en mm.
    pub barras_svg: Option<String>,
    pub barras_ancho: f64,
}

/// Datos que recibe la plantilla de etiquetas: una lista de hojas con sus huecos.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EtiquetasImprimibles {
    /// "correspondencia" o "articulos".
    pub tipo: String,
    pub hoja: HojaImprimible,
    pub hojas: Vec<Vec<Option<EtiquetaImprimible>>>,
}

fn hoja(f: &FormatoHoja) -> HojaImprimible {
    HojaImprimible {
        filas: f.filas,
        columnas: f.columnas,
        margen_superior: f.margen_superior,
        margen_izquierdo: f.margen_izquierdo,
        separacion_horizontal: f.separacion_horizontal,
        separacion_vertical: f.separacion_vertical,
        ancho: f.ancho(),
        alto: f.alto(),
    }
}

/// Dibuja las barras para que quepan en el ancho de la etiqueta (módulo nominal de 0,33 mm o
/// menor) con una altura proporcional a la etiqueta.
fn barras(e: &EtiquetaArticulo, f: &FormatoHoja) -> (Option<String>, f64) {
    let Some(codigo) = &e.codigo_barras else { return (None, 0.0) };
    let Ok(b) = codigo_barras::barras(e.simbologia, codigo) else { return (None, 0.0) };
    let silencio = match b.simbologia {
        Simbologia::Ean13 => 18,
        Simbologia::Ean8 => 14,
        _ => 20,
    };
    let modulos = (b.modulos.len() + silencio) as f64;
    let modulo = ((f.ancho() - 4.0) / modulos).min(0.33);
    let opciones = OpcionesSvg { modulo_mm: modulo, alto_mm: (f.alto() * 0.3).clamp(3.0, 15.0), texto: false };
    match codigo_barras::svg(b.simbologia, &b.codigo, &opciones) {
        Ok(svg) => (Some(svg), modulos * modulo),
        Err(_) => (None, 0.0),
    }
}

/// Casos de uso de etiquetas.
#[derive(Clone)]
pub struct ServicioEtiquetas {
    clientes: Arc<dyn RepositorioClientes>,
    proveedores: Arc<dyn RepositorioProveedores>,
    articulos: Arc<dyn RepositorioArticulos>,
    variantes: Arc<dyn RepositorioVariantes>,
    maquetador: Option<Arc<dyn Maquetador>>,
}

impl ServicioEtiquetas {
    pub fn new(
        clientes: Arc<dyn RepositorioClientes>,
        proveedores: Arc<dyn RepositorioProveedores>,
        articulos: Arc<dyn RepositorioArticulos>,
        variantes: Arc<dyn RepositorioVariantes>,
    ) -> Self {
        Self { clientes, proveedores, articulos, variantes, maquetador: None }
    }

    pub fn con_maquetador(self, maquetador: Arc<dyn Maquetador>) -> Self {
        Self { maquetador: Some(maquetador), ..self }
    }

    /// Destinatarios con sus líneas de dirección y copias.
    pub fn correspondencia(&self, s: &SolicitudCorrespondencia) -> Result<Vec<EtiquetaCorrespondencia>, ErrorApp> {
        let copias = |id: i64| copias_de(&s.seleccion, id, s.copias);
        let cp = s.codigo_postal.trim();
        let ruta = s.ruta.as_deref().map(str::trim).filter(|r| !r.is_empty());
        let lista = match s.origen {
            OrigenEtiquetas::Clientes => self
                .clientes
                .listar(s.texto.trim())?
                .into_iter()
                .filter(|c| elegido(&s.seleccion, c.id))
                .filter(|c| c.datos.codigo_postal.starts_with(cp))
                .filter(|c| s.agente_id.is_none_or(|a| c.datos.agente_id == Some(a)))
                .filter(|c| ruta.is_none_or(|r| misma_ruta(r, &c.datos.ruta)))
                .map(|c| {
                    let d = &c.datos;
                    EtiquetaCorrespondencia {
                        id: c.id,
                        codigo: d.codigo.clone(),
                        lineas: etiquetas::direccion_postal(d.nombre_facturacion(), "", &d.direccion, &d.codigo_postal, &d.poblacion, &d.provincia, &d.pais),
                        copias: copias(c.id),
                    }
                })
                .collect::<Vec<_>>(),
            OrigenEtiquetas::Proveedores => self
                .proveedores
                .listar_proveedores(s.texto.trim())?
                .into_iter()
                .filter(|p| elegido(&s.seleccion, p.id))
                .filter(|p| p.datos.codigo_postal.starts_with(cp))
                .map(|p| {
                    let d = &p.datos;
                    let nombre = if d.nombre_fiscal.is_empty() { &d.nombre } else { &d.nombre_fiscal };
                    EtiquetaCorrespondencia {
                        id: p.id,
                        codigo: d.codigo.clone(),
                        lineas: etiquetas::direccion_postal(nombre, &d.contacto, &d.direccion, &d.codigo_postal, &d.poblacion, &d.provincia, &d.pais),
                        copias: copias(p.id),
                    }
                })
                .collect(),
        };
        Ok(ordenar(lista, &s.seleccion, |e| e.id))
    }

    /// Etiquetas de artículos con su precio y el código que se dibuja en barras.
    pub fn articulos(&self, s: &SolicitudEtiquetasArticulos) -> Result<Vec<EtiquetaArticuloElegida>, ErrorApp> {
        if !(1..=3).contains(&s.tarifa) {
            return Err(crate::articulos::validacion("tarifa", "debe ser 1, 2 o 3"));
        }
        let filtro = FiltroArticulos { familia: s.familia.clone().filter(|f| !f.trim().is_empty()), proveedor_id: s.proveedor_id, ..Default::default() };
        let lista: Vec<Articulo> = self
            .articulos
            .listar_articulos(s.texto.trim())?
            .into_iter()
            .filter(|a| filtro.admite(a) && elegido(&s.seleccion, a.id))
            .collect();
        let configuracion = self.variantes.obtener_configuracion_variantes()?.unwrap_or_default();
        let por_variantes = s.por_variantes && configuracion.usa_variantes();
        let mut elegidas = Vec::new();
        for a in &lista {
            let copias = copias_de(&s.seleccion, a.id, s.copias);
            let combinaciones = match por_variantes {
                true => self.variantes.variantes_articulo(a.id)?.filter(|v| v.activas()).map(|v| v.combinaciones).unwrap_or_default(),
                false => Vec::new(),
            };
            if combinaciones.is_empty() {
                elegidas.push(EtiquetaArticuloElegida { etiqueta: etiquetas::etiqueta_articulo(a, s.tarifa, s.con_iva, s.simbologia), copias });
            }
            for c in combinaciones {
                let elegidas_combinacion: Vec<_> = s.seleccion.iter().filter(|x| x.admite(a.id, &c.talla, &c.color)).collect();
                if !s.seleccion.is_empty() && elegidas_combinacion.is_empty() {
                    continue;
                }
                let propias = elegidas_combinacion.iter().map(|x| x.copias).sum::<u32>();
                let compuesto = configuracion.codigo_compuesto(&a.datos.codigo, &c.talla, &c.color);
                let etiqueta = etiquetas::etiqueta_variante(a, s.tarifa, s.con_iva, s.simbologia, &c.talla, &c.color, &compuesto);
                elegidas.push(EtiquetaArticuloElegida { etiqueta, copias: if propias > 0 { propias } else { s.copias.max(1) } });
            }
        }
        if !s.seleccion.is_empty() {
            let posicion = |e: &EtiquetaArticuloElegida| {
                let x = &e.etiqueta;
                s.seleccion.iter().position(|sel| sel.admite(x.articulo_id, &x.talla, &x.color)).unwrap_or(usize::MAX)
            };
            elegidas.sort_by_key(posicion);
        }
        Ok(elegidas)
    }

    /// Datos para la plantilla de las etiquetas de correspondencia.
    pub fn correspondencia_imprimible(&self, s: &SolicitudCorrespondencia) -> Result<EtiquetasImprimibles, ErrorApp> {
        let formato = s.formato.clone().validar()?;
        let lista: Vec<(EtiquetaImprimible, u32)> = self
            .correspondencia(s)?
            .into_iter()
            .map(|e| (EtiquetaImprimible { lineas: e.lineas, variante: None, codigo: None, precio: None, barras_svg: None, barras_ancho: 0.0 }, e.copias))
            .collect();
        imprimible("correspondencia", lista, &formato)
    }

    /// Datos para la plantilla de las etiquetas de artículos.
    pub fn articulos_imprimible(&self, s: &SolicitudEtiquetasArticulos) -> Result<EtiquetasImprimibles, ErrorApp> {
        let formato = s.formato.clone().validar()?;
        let lista: Vec<(EtiquetaImprimible, u32)> = self
            .articulos(s)?
            .into_iter()
            .map(|e| {
                let (svg, ancho) = barras(&e.etiqueta, &formato);
                let codigo = e.etiqueta.codigo_barras.clone().unwrap_or_else(|| e.etiqueta.codigo.clone());
                let variante = Some(e.etiqueta.variante()).filter(|v| !v.is_empty());
                let etiqueta = EtiquetaImprimible {
                    lineas: vec![e.etiqueta.descripcion],
                    variante,
                    codigo: Some(codigo),
                    precio: Some(e.etiqueta.precio),
                    barras_svg: svg,
                    barras_ancho: ancho,
                };
                (etiqueta, e.copias)
            })
            .collect();
        imprimible("articulos", lista, &formato)
    }

    pub fn correspondencia_pdf(&self, s: &SolicitudCorrespondencia) -> Result<Vec<u8>, ErrorApp> {
        self.pdf(&self.correspondencia_imprimible(s)?)
    }

    pub fn articulos_pdf(&self, s: &SolicitudEtiquetasArticulos) -> Result<Vec<u8>, ErrorApp> {
        self.pdf(&self.articulos_imprimible(s)?)
    }

    fn pdf(&self, datos: &EtiquetasImprimibles) -> Result<Vec<u8>, ErrorApp> {
        let maquetador = self.maquetador.as_ref().ok_or_else(|| ErrorApp::NoPermitido { mensaje: "la impresión no está disponible en este programa".into() })?;
        maquetador.etiquetas(datos).map_err(|e| ErrorApp::NoPermitido { mensaje: format!("no se pudo generar el PDF: {e}") })
    }
}

fn elegido(seleccion: &[Seleccion], id: i64) -> bool {
    seleccion.is_empty() || seleccion.iter().any(|s| s.id == id)
}

fn copias_de(seleccion: &[Seleccion], id: i64, generales: u32) -> u32 {
    let propias = seleccion.iter().filter(|s| s.id == id).map(|s| s.copias).sum::<u32>();
    if propias > 0 { propias } else { generales.max(1) }
}

/// Con selección, en el orden en que se eligieron; sin ella, en el del fichero (por código).
fn ordenar<T>(mut lista: Vec<T>, seleccion: &[Seleccion], id: impl Fn(&T) -> i64) -> Vec<T> {
    if !seleccion.is_empty() {
        lista.sort_by_key(|e| seleccion.iter().position(|s| s.id == id(e)).unwrap_or(usize::MAX));
    }
    lista
}

fn imprimible(tipo: &str, lista: Vec<(EtiquetaImprimible, u32)>, formato: &FormatoHoja) -> Result<EtiquetasImprimibles, ErrorApp> {
    let hojas = etiquetas::repartir(&lista, formato);
    if hojas.is_empty() {
        return Err(ErrorApp::NoPermitido { mensaje: "no hay ninguna etiqueta que imprimir".into() });
    }
    Ok(EtiquetasImprimibles { tipo: tipo.into(), hoja: hoja(formato), hojas })
}

#[cfg(test)]
mod tests {
    use factora_core::articulo::DatosArticulo;
    use factora_core::cliente::DatosCliente;
    use factora_core::proveedor::DatosProveedor;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::impresion::tests::MaquetadorFalso;
    use crate::pruebas::app_de_prueba;

    #[test]
    fn correspondencia_de_clientes_y_proveedores() {
        let app = app_de_prueba().con_maquetador(Arc::new(MaquetadorFalso));
        let ana = app.clientes.crear(DatosCliente { nombre: "Ana".into(), direccion: "C/ Mayor, 1".into(), codigo_postal: "21240".into(), poblacion: "Aroche".into(), provincia: "Huelva".into(), ..Default::default() }).unwrap();
        let luis = app.clientes.crear(DatosCliente { nombre: "Luis".into(), codigo_postal: "28001".into(), poblacion: "Madrid".into(), ruta: "Norte".into(), ..Default::default() }).unwrap();
        app.proveedores.crear(DatosProveedor { nombre: "Suministros".into(), contacto: "Juan".into(), ..Default::default() }).unwrap();

        let todos = app.etiquetas.correspondencia(&SolicitudCorrespondencia::default()).unwrap();
        assert_eq!(todos.len(), 2);
        assert_eq!(todos[0].lineas, ["Ana", "C/ Mayor, 1", "21240 Aroche", "Huelva"]);
        let huelva = SolicitudCorrespondencia { codigo_postal: "21".into(), copias: 3, ..Default::default() };
        assert_eq!(app.etiquetas.correspondencia(&huelva).unwrap().iter().map(|e| (e.id, e.copias)).collect::<Vec<_>>(), [(ana.id, 3)]);
        let norte = SolicitudCorrespondencia { ruta: Some("norte".into()), ..Default::default() };
        assert_eq!(app.etiquetas.correspondencia(&norte).unwrap()[0].id, luis.id);
        let elegidos = SolicitudCorrespondencia {
            seleccion: vec![Seleccion { id: luis.id, copias: 2, ..Default::default() }, Seleccion { id: ana.id, ..Default::default() }],
            ..Default::default()
        };
        let e = app.etiquetas.correspondencia(&elegidos).unwrap();
        assert_eq!(e.iter().map(|e| (e.id, e.copias)).collect::<Vec<_>>(), [(luis.id, 2), (ana.id, 1)], "en el orden elegido");
        let proveedores = SolicitudCorrespondencia { origen: OrigenEtiquetas::Proveedores, ..Default::default() };
        assert_eq!(app.etiquetas.correspondencia(&proveedores).unwrap()[0].lineas, ["Suministros", "A/A Juan"]);

        let hoja = app.etiquetas.correspondencia_imprimible(&SolicitudCorrespondencia { copias: 13, formato: FormatoHoja { primera: 20, ..Default::default() }, ..Default::default() }).unwrap();
        assert_eq!(hoja.hojas.len(), 2, "19 huecos + 26 etiquetas en hojas de 24");
        assert!((hoja.hoja.ancho - 70.0).abs() < 1e-9);
        assert_eq!(app.etiquetas.correspondencia_pdf(&SolicitudCorrespondencia::default()).unwrap(), b"etiquetas:correspondencia:1");
        let vacia = SolicitudCorrespondencia { codigo_postal: "99".into(), ..Default::default() };
        assert!(matches!(app.etiquetas.correspondencia_pdf(&vacia), Err(ErrorApp::NoPermitido { .. })));
        let mala = SolicitudCorrespondencia { formato: FormatoHoja { filas: 0, ..Default::default() }, ..Default::default() };
        assert!(matches!(app.etiquetas.correspondencia_pdf(&mala), Err(ErrorApp::Validacion { .. })));
    }

    #[test]
    fn etiquetas_de_articulos_con_barras() {
        let app = app_de_prueba().con_maquetador(Arc::new(MaquetadorFalso));
        let mut d = DatosArticulo { codigo: "2937".into(), descripcion: "Tornillo".into(), familia: "Tornillería".into(), ..Default::default() };
        d.tarifas[0].precio = dec!(10);
        let tornillo = app.articulos.crear(d).unwrap();
        app.articulos.crear(DatosArticulo { codigo: "tor-x".into(), descripcion: "Otro".into(), ..Default::default() }).unwrap();

        let todas = app.etiquetas.articulos(&SolicitudEtiquetasArticulos::default()).unwrap();
        assert_eq!(todas[0].etiqueta.codigo_barras.as_deref(), Some("0000000029377"));
        assert_eq!(todas[0].etiqueta.precio, "12,10 €");
        assert!(todas[1].etiqueta.aviso.is_some(), "«tor-x» no cabe en EAN-13");
        let familia = SolicitudEtiquetasArticulos { familia: Some("tornillería".into()), copias: 4, ..Default::default() };
        let datos = app.etiquetas.articulos_imprimible(&familia).unwrap();
        let primera = datos.hojas[0][0].as_ref().unwrap();
        assert!(primera.barras_svg.as_ref().unwrap().starts_with("<svg"));
        assert!(primera.barras_ancho > 30.0 && primera.barras_ancho <= 66.0);
        assert_eq!((primera.precio.as_deref(), datos.hojas[0].iter().flatten().count()), (Some("12,10 €"), 4));
        assert_eq!(app.etiquetas.articulos_pdf(&familia).unwrap(), b"etiquetas:articulos:1");
        let elegido = SolicitudEtiquetasArticulos { seleccion: vec![Seleccion { id: tornillo.id, copias: 2, ..Default::default() }], tarifa: 4, ..Default::default() };
        assert!(app.etiquetas.articulos(&elegido).is_err());
    }

    #[test]
    fn etiquetas_por_talla_y_color_con_codigo_compuesto() {
        use factora_core::variantes::VariantesArticulo;
        let app = app_de_prueba().con_maquetador(Arc::new(MaquetadorFalso));
        let camisa = app.articulos.crear(DatosArticulo { codigo: "826710".into(), descripcion: "Camisa".into(), ..Default::default() }).unwrap();
        let gorra = app.articulos.crear(DatosArticulo { codigo: "9001".into(), descripcion: "Gorra".into(), ..Default::default() }).unwrap();
        let solicitud = SolicitudEtiquetasArticulos { por_variantes: true, copias: 2, ..Default::default() };
        assert_eq!(app.etiquetas.articulos(&solicitud).unwrap().len(), 2, "sin tallas ni colores, una por artículo");

        app.variantes.activar(true, true, false).unwrap();
        let variantes = VariantesArticulo { tallas: vec!["38".into(), "40".into()], colores: vec!["Granate".into()], ..Default::default() };
        app.variantes.guardar_variantes_articulo(camisa.id, variantes).unwrap();
        let lista = app.etiquetas.articulos(&solicitud).unwrap();
        let resumen: Vec<_> = lista.iter().map(|e| (e.etiqueta.articulo_id, e.etiqueta.variante(), e.copias)).collect();
        assert_eq!(resumen, [(camisa.id, "Talla 38 · Granate".into(), 2), (camisa.id, "Talla 40 · Granate".into(), 2), (gorra.id, String::new(), 2)]);
        let compuesto = app.variantes.componer_codigo(camisa.id, "40", "Granate").unwrap();
        assert_eq!(lista[1].etiqueta.codigo_barras.as_deref(), Some(compuesto.as_str()));
        assert_eq!(lista[1].etiqueta.simbologia, Simbologia::Ean13);

        let datos = app.etiquetas.articulos_imprimible(&solicitud).unwrap();
        let primera = datos.hojas[0][0].as_ref().unwrap();
        assert_eq!((primera.variante.as_deref(), primera.codigo.as_deref()), (Some("Talla 38 · Granate"), lista[0].etiqueta.codigo_barras.as_deref()));
        assert_eq!(datos.hojas[0].iter().flatten().count(), 6);
        let sin = SolicitudEtiquetasArticulos { por_variantes: false, ..Default::default() };
        assert_eq!(app.etiquetas.articulos(&sin).unwrap().len(), 2, "sin la opción, una por artículo");

        // Selección por combinación, en el orden elegido; sin talla ni color, todas las del artículo.
        let combinacion = |talla: &str, copias| Seleccion { id: camisa.id, copias, talla: talla.into(), color: "granate".into() };
        let elegidas = SolicitudEtiquetasArticulos { por_variantes: true, seleccion: vec![combinacion("40", 3), Seleccion { id: gorra.id, ..Default::default() }], ..Default::default() };
        let lista = app.etiquetas.articulos(&elegidas).unwrap();
        assert_eq!(lista.iter().map(|e| (e.etiqueta.variante(), e.copias)).collect::<Vec<_>>(), [("Talla 40 · Granate".into(), 3), (String::new(), 1)]);
        let todas = SolicitudEtiquetasArticulos { por_variantes: true, seleccion: vec![Seleccion { id: camisa.id, copias: 1, ..Default::default() }], ..Default::default() };
        assert_eq!(app.etiquetas.articulos(&todas).unwrap().len(), 2);
    }
}
