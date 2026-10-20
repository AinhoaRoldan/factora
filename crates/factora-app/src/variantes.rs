//! Casos de uso de tallas y colores: catálogo y activación, combinaciones de cada artículo,
//! existencias por combinación, códigos de barras compuestos y la regla que comprueba la talla y
//! el color de las líneas de los documentos.

use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::articulo::{Articulo, misma_familia};
use factora_core::documento::{Documento, FiltroDocumentos};
use factora_core::informes::Informe;
use factora_core::validacion::ErrorCampo;
use factora_core::variantes::{
    self, Color, ConfiguracionVariantes, ExistenciaVariante, Talla, VariantesArticulo, candidatos_articulo,
    existencias_variantes, misma_equivalencia,
};
use serde::{Deserialize, Serialize};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reglas::ReglaDocumentos;
use crate::{RepositorioArticulos, RepositorioDocumentos};

/// Puerto: configuración de tallas y colores y combinaciones de los artículos.
pub trait RepositorioVariantes: Send + Sync {
    /// `None` si nunca se ha guardado (se usan las listas de FactuCont).
    fn obtener_configuracion_variantes(&self) -> Result<Option<ConfiguracionVariantes>, ErrorRepositorio>;
    fn guardar_configuracion_variantes(&self, configuracion: &ConfiguracionVariantes) -> Result<(), ErrorRepositorio>;
    fn variantes_articulo(&self, articulo_id: i64) -> Result<Option<VariantesArticulo>, ErrorRepositorio>;
    /// Artículos con tallas o colores y sus combinaciones.
    fn todas_variantes_articulos(&self) -> Result<Vec<(i64, VariantesArticulo)>, ErrorRepositorio>;
    fn guardar_variantes_articulo(&self, articulo_id: i64, variantes: &VariantesArticulo) -> Result<(), ErrorRepositorio>;
    fn borrar_variantes_articulo(&self, articulo_id: i64) -> Result<(), ErrorRepositorio>;
}

/// Criterios del listado de existencias por talla y color; los vacíos no filtran.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FiltroExistenciasVariantes {
    pub articulo_id: Option<i64>,
    pub familia: Option<String>,
    /// Solo las combinaciones por debajo de su mínimo.
    pub bajo_minimos: bool,
}

/// Artículo, talla y color reconocidos en un código de barras.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LecturaCodigo {
    pub articulo_id: i64,
    pub codigo: String,
    pub descripcion: String,
    pub talla: String,
    pub color: String,
    /// Patrón que lo reconoció; vacío si se encontró como código de artículo sin tallas ni colores.
    pub patron: String,
}

#[derive(Clone)]
pub struct ServicioVariantes {
    repositorio: Arc<dyn RepositorioVariantes>,
    articulos: Arc<dyn RepositorioArticulos>,
    documentos: Arc<dyn RepositorioDocumentos>,
}

const ENTIDAD: &str = "artículo";

fn validacion(campo: &'static str, mensaje: impl Into<String>) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![ErrorCampo { campo, mensaje: mensaje.into() }] }
}

impl ServicioVariantes {
    pub fn new(
        repositorio: Arc<dyn RepositorioVariantes>,
        articulos: Arc<dyn RepositorioArticulos>,
        documentos: Arc<dyn RepositorioDocumentos>,
    ) -> Self {
        Self { repositorio, articulos, documentos }
    }

    pub fn configuracion(&self) -> Result<ConfiguracionVariantes, ErrorApp> {
        Ok(self.repositorio.obtener_configuracion_variantes()?.unwrap_or_default())
    }

    /// Guarda la configuración. No se puede quitar una talla o un color que use algún artículo.
    pub fn actualizar_configuracion(&self, configuracion: ConfiguracionVariantes) -> Result<ConfiguracionVariantes, ErrorApp> {
        let configuracion = configuracion.validar()?;
        let mut errores = Vec::new();
        for (articulo_id, v) in self.repositorio.todas_variantes_articulos()? {
            let codigo = || self.articulos.obtener_articulo(articulo_id).ok().flatten().map_or_else(|| articulo_id.to_string(), |a| a.datos.codigo);
            if let Some(t) = v.tallas.iter().find(|t| configuracion.talla(t).is_none()) {
                errores.push(ErrorCampo { campo: "tallas", mensaje: format!("la talla «{t}» la usa el artículo {}", codigo()) });
            }
            if let Some(c) = v.colores.iter().find(|c| configuracion.color(c).is_none()) {
                errores.push(ErrorCampo { campo: "colores", mensaje: format!("el color «{c}» lo usa el artículo {}", codigo()) });
            }
        }
        if !errores.is_empty() {
            return Err(ErrorApp::Validacion { errores });
        }
        self.repositorio.guardar_configuracion_variantes(&configuracion)?;
        Ok(configuracion)
    }

    /// Activa o desactiva tallas, colores y trazabilidad sin tocar las listas.
    pub fn activar(&self, usar_tallas: bool, usar_colores: bool, usar_trazabilidad: bool) -> Result<ConfiguracionVariantes, ErrorApp> {
        self.actualizar_configuracion(ConfiguracionVariantes { usar_tallas, usar_colores, usar_trazabilidad, ..self.configuracion()? })
    }

    pub fn guardar_tallas(&self, tallas: Vec<Talla>) -> Result<Vec<Talla>, ErrorApp> {
        Ok(self.actualizar_configuracion(ConfiguracionVariantes { tallas, ..self.configuracion()? })?.tallas)
    }

    pub fn guardar_colores(&self, colores: Vec<Color>) -> Result<Vec<Color>, ErrorApp> {
        Ok(self.actualizar_configuracion(ConfiguracionVariantes { colores, ..self.configuracion()? })?.colores)
    }

    fn articulo(&self, id: i64) -> Result<Articulo, ErrorApp> {
        self.articulos.obtener_articulo(id)?.ok_or(ErrorApp::NoEncontrado { entidad: ENTIDAD, id })
    }

    /// Tallas y colores en uso del artículo (vacío si no los usa).
    pub fn variantes_articulo(&self, articulo_id: i64) -> Result<VariantesArticulo, ErrorApp> {
        self.articulo(articulo_id)?;
        Ok(self.repositorio.variantes_articulo(articulo_id)?.unwrap_or_default())
    }

    /// Guarda las tallas y colores en uso y las existencias de cada combinación. Con tallas o
    /// colores, las existencias iniciales y mínimas del artículo pasan a ser la suma de las de
    /// sus combinaciones (en FactuCont el campo general queda deshabilitado).
    pub fn guardar_variantes_articulo(&self, articulo_id: i64, variantes: VariantesArticulo) -> Result<VariantesArticulo, ErrorApp> {
        let mut articulo = self.articulo(articulo_id)?;
        let configuracion = self.configuracion()?;
        let variantes = variantes.validar(&configuracion)?;
        if !variantes.activas() {
            self.repositorio.borrar_variantes_articulo(articulo_id)?;
            return Ok(variantes);
        }
        if !configuracion.usa_variantes() {
            return Err(ErrorApp::NoPermitido { mensaje: "la empresa no usa tallas ni colores: actívalos en la configuración".into() });
        }
        if !configuracion.usar_tallas && !variantes.tallas.is_empty() {
            return Err(validacion("tallas", "la empresa no usa tallas"));
        }
        if !configuracion.usar_colores && !variantes.colores.is_empty() {
            return Err(validacion("colores", "la empresa no usa colores"));
        }
        self.repositorio.guardar_variantes_articulo(articulo_id, &variantes)?;
        articulo.datos.existencias_iniciales = variantes.total_iniciales();
        articulo.datos.existencias_minimas = variantes.total_minimas();
        self.articulos.actualizar_articulos(std::slice::from_ref(&articulo))?;
        Ok(variantes)
    }

    fn articulos_con_variantes(&self) -> Result<Vec<(Articulo, VariantesArticulo)>, ErrorApp> {
        let mut lista = Vec::new();
        for (id, v) in self.repositorio.todas_variantes_articulos()? {
            if let Some(a) = self.articulos.obtener_articulo(id)? {
                lista.push((a, v));
            }
        }
        lista.sort_by(|a, b| a.0.datos.codigo.cmp(&b.0.datos.codigo));
        Ok(lista)
    }

    /// Existencias por combinación de los artículos con tallas o colores.
    pub fn existencias(&self, filtro: &FiltroExistenciasVariantes) -> Result<Vec<ExistenciaVariante>, ErrorApp> {
        let articulos: Vec<_> = self
            .articulos_con_variantes()?
            .into_iter()
            .filter(|(a, _)| filtro.articulo_id.is_none_or(|id| a.id == id))
            .filter(|(a, _)| filtro.familia.as_deref().is_none_or(|f| f.trim().is_empty() || misma_familia(f, &a.datos.familia)))
            .collect();
        let documentos = self.documentos.documentos(&FiltroDocumentos::default())?;
        let filas = existencias_variantes(&articulos, &documentos);
        Ok(filas.into_iter().filter(|f| !filtro.bajo_minimos || f.bajo_minimos()).collect())
    }

    pub fn informe_existencias(&self, filtro: &FiltroExistenciasVariantes) -> Result<Informe, ErrorApp> {
        let mut subtitulo = match filtro.familia.as_deref().filter(|f| !f.trim().is_empty()) {
            Some(f) => format!("Familia {f}"),
            None => "Todas las familias".into(),
        };
        if filtro.bajo_minimos {
            subtitulo.push_str(" · bajo mínimos");
        }
        Ok(variantes::informe_existencias_variantes(&self.existencias(filtro)?, &subtitulo))
    }

    /// Entradas, salidas y balance de cada combinación en el periodo.
    pub fn informe_consumo(&self, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Informe, ErrorApp> {
        let articulos = self.articulos_con_variantes()?;
        let documentos = self.documentos.documentos(&FiltroDocumentos { desde, hasta, ..Default::default() })?;
        Ok(variantes::informe_consumo_variantes(&existencias_variantes(&articulos, &documentos), desde, hasta))
    }

    /// Código de barras compuesto (patrón Estándar) de una combinación. Si el patrón no es
    /// aplicable al artículo, el código del artículo (como FactuCont al imprimir etiquetas).
    pub fn componer_codigo(&self, articulo_id: i64, talla: &str, color: &str) -> Result<String, ErrorApp> {
        let articulo = self.articulo(articulo_id)?;
        let configuracion = self.configuracion()?;
        let variantes = self.repositorio.variantes_articulo(articulo_id)?.unwrap_or_default();
        if !variantes.admite(talla.trim(), color.trim()) {
            return Err(validacion("talla", format!("el artículo {} no tiene la combinación {talla} / {color}", articulo.datos.codigo)));
        }
        let equivalencia_talla = configuracion.talla(talla.trim()).map(|t| t.codigo.clone()).unwrap_or_default();
        let equivalencia_color = configuracion.color(color.trim()).map(|c| c.codigo.clone()).unwrap_or_default();
        let estandar = configuracion.patrones.first().cloned().unwrap_or_default();
        Ok(estandar.componer(&articulo.datos.codigo, &equivalencia_talla, &equivalencia_color).unwrap_or(articulo.datos.codigo))
    }

    /// Reconoce un código leído con el lector: prueba los patrones en orden (la combinación debe
    /// existir en el artículo) y, si ninguno encaja, lo busca como código de artículo.
    pub fn leer_codigo(&self, leido: &str) -> Result<Option<LecturaCodigo>, ErrorApp> {
        let leido = leido.trim();
        let configuracion = self.configuracion()?;
        if configuracion.usa_variantes() {
            for patron in &configuracion.patrones {
                let Some(partes) = patron.leer(leido) else { continue };
                let tallas: Vec<&str> = if patron.plantilla.contains('T') {
                    configuracion.tallas.iter().filter(|t| misma_equivalencia(&partes.talla, &t.codigo)).map(|t| t.nombre.as_str()).collect()
                } else {
                    vec![]
                };
                let colores: Vec<&str> = if patron.plantilla.contains('C') {
                    configuracion.colores.iter().filter(|c| misma_equivalencia(&partes.color, &c.codigo)).map(|c| c.nombre.as_str()).collect()
                } else {
                    vec![]
                };
                let tallas = if tallas.is_empty() { vec![""] } else { tallas };
                let colores = if colores.is_empty() { vec![""] } else { colores };
                for codigo in candidatos_articulo(&partes.articulo) {
                    let Some(articulo) = self.articulos.obtener_articulo_por_codigo(&codigo)? else { continue };
                    let variantes = self.repositorio.variantes_articulo(articulo.id)?.unwrap_or_default();
                    for talla in &tallas {
                        for color in &colores {
                            if variantes.activas() && variantes.admite(talla, color) {
                                return Ok(Some(LecturaCodigo {
                                    articulo_id: articulo.id,
                                    codigo: articulo.datos.codigo.clone(),
                                    descripcion: articulo.datos.descripcion.clone(),
                                    talla: (*talla).into(),
                                    color: (*color).into(),
                                    patron: patron.nombre.clone(),
                                }));
                            }
                        }
                    }
                }
            }
        }
        let articulo = match self.articulos.obtener_articulo_por_codigo(leido)? {
            Some(a) => Some(a),
            None => self.articulos.listar_articulos(leido)?.into_iter().find(|a| a.datos.codigo_barras == leido),
        };
        Ok(articulo.map(|a| LecturaCodigo {
            articulo_id: a.id,
            codigo: a.datos.codigo,
            descripcion: a.datos.descripcion,
            talla: String::new(),
            color: String::new(),
            patron: String::new(),
        }))
    }
}

/// Comprueba la talla y el color de las líneas: la empresa debe usarlos y, en artículos del
/// fichero, la combinación debe estar en uso. Las líneas sin talla ni color se admiten siempre
/// (cuentan como la combinación genérica).
pub struct ReglaVariantes {
    repositorio: Arc<dyn RepositorioVariantes>,
}

impl ReglaVariantes {
    pub fn new(repositorio: Arc<dyn RepositorioVariantes>) -> Self {
        Self { repositorio }
    }
}

impl ReglaDocumentos for ReglaVariantes {
    fn comprobar(&self, _anterior: Option<&Documento>, nuevo: Option<&Documento>) -> Result<(), ErrorApp> {
        let Some(doc) = nuevo else { return Ok(()) };
        let lineas: Vec<_> =
            doc.datos.lineas.iter().enumerate().filter(|(_, l)| !l.comentario && (!l.talla.is_empty() || !l.color.is_empty())).collect();
        if lineas.is_empty() {
            return Ok(());
        }
        let config = self.repositorio.obtener_configuracion_variantes()?.unwrap_or_default();
        for (i, l) in lineas {
            let n = i + 1;
            if !l.talla.is_empty() && !config.usar_tallas {
                return Err(validacion("lineas", format!("línea {n}: la empresa no usa tallas")));
            }
            if !l.color.is_empty() && !config.usar_colores {
                return Err(validacion("lineas", format!("línea {n}: la empresa no usa colores")));
            }
            if !l.talla.is_empty() && config.talla(&l.talla).is_none() {
                return Err(validacion("lineas", format!("línea {n}: la talla «{}» no existe", l.talla)));
            }
            if !l.color.is_empty() && config.color(&l.color).is_none() {
                return Err(validacion("lineas", format!("línea {n}: el color «{}» no existe", l.color)));
            }
            if let Some(articulo_id) = l.articulo_id {
                let variantes = self.repositorio.variantes_articulo(articulo_id)?.unwrap_or_default();
                if !variantes.admite(&l.talla, &l.color) {
                    let combinacion = [l.talla.as_str(), l.color.as_str()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" / ");
                    return Err(validacion(
                        "lineas",
                        if variantes.activas() {
                            format!("línea {n}: el artículo {} no tiene la combinación {combinacion}", l.codigo)
                        } else {
                            format!("línea {n}: el artículo {} no usa tallas ni colores", l.codigo)
                        },
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use factora_core::articulo::DatosArticulo;
    use factora_core::documento::{DatosDocumento, Linea, TipoDocumento};
    use factora_core::variantes::Combinacion;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::Aplicacion;
    use crate::pruebas::{app_de_prueba, fecha};

    fn camisa(app: &Aplicacion) -> Articulo {
        app.articulos
            .crear(DatosArticulo { codigo: "826710".into(), descripcion: "Camisa".into(), familia: "Ropa".into(), existencias_iniciales: dec!(99), ..Default::default() })
            .unwrap()
    }

    fn con_tallas_y_colores(app: &Aplicacion) {
        app.variantes.activar(true, true, false).unwrap();
    }

    fn combinacion(talla: &str, color: &str, iniciales: Decimal, minimas: Decimal) -> Combinacion {
        Combinacion { talla: talla.into(), color: color.into(), existencias_iniciales: iniciales, existencias_minimas: minimas }
    }

    fn variantes() -> VariantesArticulo {
        VariantesArticulo {
            tallas: vec!["38".into(), "40".into()],
            colores: vec!["Granate".into()],
            combinaciones: vec![combinacion("38", "Granate", dec!(10), dec!(3)), combinacion("40", "granate", dec!(5), dec!(2))],
        }
    }

    fn linea(articulo: &Articulo, talla: &str, color: &str, cantidad: Decimal) -> Linea {
        Linea {
            articulo_id: Some(articulo.id),
            codigo: articulo.datos.codigo.clone(),
            descripcion: "Camisa".into(),
            talla: talla.into(),
            color: color.into(),
            cantidad,
            precio: dec!(10),
            iva: dec!(21),
            ..Default::default()
        }
    }

    fn venta(lineas: Vec<Linea>) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(TipoDocumento::Albaran, fecha(1, 10));
        d.tercero.nombre = "Cliente".into();
        d.lineas = lineas;
        d
    }

    #[test]
    fn configuracion_por_omision_y_activacion() {
        let app = app_de_prueba();
        let c = app.variantes.configuracion().unwrap();
        assert!(!c.usa_variantes());
        assert_eq!(c.tallas.len(), 61);
        let c = app.variantes.activar(true, false, true).unwrap();
        assert!(c.usar_tallas && !c.usar_colores && c.usar_trazabilidad, "compatibles: diferencia intencionada");
        let tallas = app.variantes.guardar_tallas(vec![Talla { nombre: " xs ".into(), codigo: "90".into() }]).unwrap();
        assert_eq!(tallas[0].nombre, "XS");
        assert!(app.variantes.guardar_tallas(vec![Talla { nombre: "XXXXL".into(), codigo: String::new() }]).is_err());
    }

    #[test]
    fn combinaciones_y_existencias_por_variante() {
        let app = app_de_prueba();
        let a = camisa(&app);
        assert!(matches!(app.variantes.guardar_variantes_articulo(a.id, variantes()), Err(ErrorApp::NoPermitido { .. })), "sin activar");
        con_tallas_y_colores(&app);
        let v = app.variantes.guardar_variantes_articulo(a.id, variantes()).unwrap();
        assert_eq!(v.combinaciones.len(), 2);
        let articulo = app.articulos.obtener(a.id).unwrap();
        assert_eq!((articulo.datos.existencias_iniciales, articulo.datos.existencias_minimas, articulo.existencias), (dec!(15), dec!(5), dec!(15)));

        app.documentos.crear(venta(vec![linea(&a, "38", "Granate", dec!(8))]), true).unwrap();
        let filas = app.variantes.existencias(&FiltroExistenciasVariantes::default()).unwrap();
        assert_eq!(filas.iter().map(|f| (f.talla.as_str(), f.existencias)).collect::<Vec<_>>(), [("38", dec!(2)), ("40", dec!(5))]);
        assert_eq!(app.articulos.obtener(a.id).unwrap().existencias, dec!(7), "el total sigue cuadrando");
        let bajo = app.variantes.existencias(&FiltroExistenciasVariantes { bajo_minimos: true, ..Default::default() }).unwrap();
        assert_eq!(bajo.len(), 1);
        let informe = app.variantes.informe_existencias(&FiltroExistenciasVariantes { familia: Some("ropa".into()), ..Default::default() }).unwrap();
        assert_eq!(informe.filas[0], ["826710", "Camisa", "38", "Granate", "2", "3"]);
        let consumo = app.variantes.informe_consumo(None, None).unwrap();
        assert_eq!(consumo.filas.len(), 1);
        assert_eq!(consumo.filas[0][5], "8");

        // No se puede quitar de la empresa una talla en uso.
        let mut c = app.variantes.configuracion().unwrap();
        c.tallas.retain(|t| t.nombre != "40");
        let e = app.variantes.actualizar_configuracion(c).unwrap_err();
        assert!(matches!(&e, ErrorApp::Validacion { errores } if errores[0].mensaje.contains("826710")), "{e:?}");

        // Sin tallas ni colores, el artículo vuelve a ser normal.
        app.variantes.guardar_variantes_articulo(a.id, VariantesArticulo::default()).unwrap();
        assert!(!app.variantes.variantes_articulo(a.id).unwrap().activas());
    }

    #[test]
    fn la_regla_comprueba_tallas_y_colores_de_las_lineas() {
        let app = app_de_prueba();
        let a = camisa(&app);
        let error = app.documentos.crear(venta(vec![linea(&a, "38", "", dec!(1))]), true).unwrap_err();
        assert!(format!("{error:?}").contains("no usa tallas"), "{error:?}");
        con_tallas_y_colores(&app);
        let error = app.documentos.crear(venta(vec![linea(&a, "38", "Granate", dec!(1))]), true).unwrap_err();
        assert!(format!("{error:?}").contains("no usa tallas ni colores"), "{error:?}");
        app.variantes.guardar_variantes_articulo(a.id, variantes()).unwrap();
        let error = app.documentos.crear(venta(vec![linea(&a, "42", "Granate", dec!(1))]), true).unwrap_err();
        assert!(format!("{error:?}").contains("no tiene la combinación 42 / Granate"), "{error:?}");
        assert!(app.documentos.crear(venta(vec![linea(&a, "38", "Granate", dec!(1))]), true).is_ok());
        assert!(app.documentos.crear(venta(vec![linea(&a, "", "", dec!(1))]), true).is_ok(), "sin talla ni color se admite");
        let mut libre = linea(&a, "S", "Azul", dec!(1));
        libre.articulo_id = None;
        assert!(app.documentos.crear(venta(vec![libre]), true).is_ok(), "fuera del fichero, cualquier talla de la empresa");
    }

    #[test]
    fn codigos_de_barras_compuestos() {
        let app = app_de_prueba();
        let a = camisa(&app);
        con_tallas_y_colores(&app);
        app.variantes.guardar_variantes_articulo(a.id, variantes()).unwrap();
        let codigo = app.variantes.componer_codigo(a.id, "38", "Granate").unwrap();
        assert_eq!(&codigo[..12], "008267103826");
        let leido = app.variantes.leer_codigo(&codigo).unwrap().unwrap();
        assert_eq!((leido.articulo_id, leido.talla.as_str(), leido.color.as_str(), leido.patron.as_str()), (a.id, "38", "Granate", "Estándar"));
        assert!(app.variantes.componer_codigo(a.id, "42", "Granate").is_err());
        assert_eq!(app.variantes.leer_codigo("826710").unwrap().unwrap().talla, "", "código de artículo sin variantes");
        assert!(app.variantes.leer_codigo("008267104226").unwrap().is_none(), "combinación que no existe");
    }
}
