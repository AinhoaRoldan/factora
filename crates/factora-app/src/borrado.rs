//! Editar → Borrar un rango de documentos.
//!
//! Reutiliza [`ServicioDocumentos::borrar`], así que respeta sus reglas: las facturas y tiques
//! emitidos, los documentos ya convertidos y los de ejercicios archivados no se borran y se
//! informan como omitidos. Las existencias se recalculan solas porque salen de los documentos.

use chrono::NaiveDate;
use factora_core::documento::{Documento, FiltroDocumentos, ResumenDocumento, TipoDocumento};
use factora_core::validacion::Validador;
use serde::{Deserialize, Serialize};

use crate::ejercicios::ReglaEjercicioCerrado;
use crate::error::ErrorApp;
use crate::ServicioDocumentos;

/// Documentos a borrar: un tipo y una serie, limitados por ejercicio, números y/o fechas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RangoDocumentos {
    pub tipo: TipoDocumento,
    /// Serie ("" = general). Como en FactuCont, el borrado siempre es dentro de una serie.
    #[serde(default)]
    pub serie: String,
    /// Obligatorio si se limita por números (la numeración empieza cada año).
    #[serde(default)]
    pub ejercicio: Option<i32>,
    #[serde(default)]
    pub desde_numero: Option<u32>,
    #[serde(default)]
    pub hasta_numero: Option<u32>,
    #[serde(default)]
    pub desde: Option<NaiveDate>,
    #[serde(default)]
    pub hasta: Option<NaiveDate>,
    /// Solo informa de lo que se borraría.
    #[serde(default)]
    pub simular: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DocumentoOmitido {
    #[serde(flatten)]
    pub documento: ResumenDocumento,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeBorrado {
    pub simulado: bool,
    pub borrados: Vec<ResumenDocumento>,
    pub omitidos: Vec<DocumentoOmitido>,
}

#[derive(Clone)]
pub struct ServicioBorradoRango {
    documentos: ServicioDocumentos,
    ejercicio_cerrado: std::sync::Arc<ReglaEjercicioCerrado>,
}

impl ServicioBorradoRango {
    pub fn new(documentos: ServicioDocumentos, ejercicio_cerrado: std::sync::Arc<ReglaEjercicioCerrado>) -> Self {
        Self { documentos, ejercicio_cerrado }
    }

    pub fn borrar(&self, rango: &RangoDocumentos) -> Result<InformeBorrado, ErrorApp> {
        let mut v = Validador::default();
        let por_numero = rango.desde_numero.is_some() || rango.hasta_numero.is_some();
        v.exigir(
            por_numero || rango.ejercicio.is_some() || rango.desde.is_some() || rango.hasta.is_some(),
            "rango",
            "indica el ejercicio, los números o las fechas de los documentos a borrar",
        );
        v.exigir(!por_numero || rango.ejercicio.is_some(), "ejercicio", "es obligatorio al borrar por números");
        v.exigir(
            rango.desde_numero.zip(rango.hasta_numero).is_none_or(|(d, h)| d <= h),
            "hasta_numero",
            "debe ser mayor o igual que el número inicial",
        );
        v.exigir(rango.desde.zip(rango.hasta).is_none_or(|(d, h)| d <= h), "hasta", "debe ser posterior a la fecha inicial");
        v.resultado(())?;

        let filtro = FiltroDocumentos {
            tipo: Some(rango.tipo),
            serie: Some(rango.serie.trim().to_uppercase()),
            ejercicio: rango.ejercicio,
            desde: rango.desde,
            hasta: rango.hasta,
            ..Default::default()
        };
        let mut candidatos: Vec<Documento> = self
            .documentos
            .documentos(&filtro)?
            .into_iter()
            .filter(|d| !por_numero || d.numero.is_some_and(|n| rango.desde_numero.is_none_or(|x| n >= x) && rango.hasta_numero.is_none_or(|x| n <= x)))
            .collect();
        // Del último al primero, para que la numeración que quede no tenga huecos al final.
        candidatos.sort_by_key(|d| std::cmp::Reverse((d.numero, d.id)));

        let mut informe = InformeBorrado { simulado: rango.simular, borrados: Vec::new(), omitidos: Vec::new() };
        for doc in candidatos {
            let resultado = if rango.simular {
                doc.borrable().map_err(|mensaje| ErrorApp::NoPermitido { mensaje }).and_then(|()| self.ejercicio_cerrado.comprobar_documento(&doc))
            } else {
                self.documentos.borrar(doc.id)
            };
            match resultado {
                Ok(()) => informe.borrados.push(ResumenDocumento::from(&doc)),
                Err(ErrorApp::NoPermitido { mensaje }) => {
                    informe.omitidos.push(DocumentoOmitido { documento: ResumenDocumento::from(&doc), motivo: mensaje });
                }
                Err(e) => return Err(e),
            }
        }
        Ok(informe)
    }
}

#[cfg(test)]
mod tests {
    use factora_core::documento::{DatosDocumento, Linea};
    use rust_decimal_macros::dec;

    use super::*;
    use crate::OpcionesConversion;
    use crate::pruebas::{app_de_prueba, fecha};

    fn datos(tipo: TipoDocumento, dia: u32) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(tipo, fecha(dia, 10));
        d.tercero.nombre = "Cliente".into();
        d.tercero.nif = "75546719E".into();
        d.lineas = vec![Linea { descripcion: "Algo".into(), precio: dec!(10), iva: dec!(21), ..Default::default() }];
        d
    }

    fn rango(tipo: TipoDocumento) -> RangoDocumentos {
        RangoDocumentos {
            tipo,
            serie: String::new(),
            ejercicio: Some(2026),
            desde_numero: None,
            hasta_numero: None,
            desde: None,
            hasta: None,
            simular: false,
        }
    }

    #[test]
    fn borra_por_numeros_y_omite_los_convertidos() {
        let app = app_de_prueba();
        let ids: Vec<i64> = (1..=4).map(|d| app.documentos.crear(datos(TipoDocumento::Albaran, d), true).unwrap().id).collect();
        app.documentos.convertir(&[ids[1]], TipoDocumento::Factura, OpcionesConversion::default()).unwrap();
        let otra_serie = DatosDocumento { serie: "B".into(), ..datos(TipoDocumento::Albaran, 5) };
        app.documentos.crear(otra_serie, true).unwrap();

        let r = RangoDocumentos { desde_numero: Some(2), hasta_numero: Some(3), simular: true, ..rango(TipoDocumento::Albaran) };
        let simulado = app.borrado.borrar(&r).unwrap();
        assert_eq!(simulado.borrados.iter().map(|d| d.numero).collect::<Vec<_>>(), [Some(3)]);
        assert_eq!(simulado.omitidos[0].documento.numero, Some(2));
        assert!(simulado.omitidos[0].motivo.contains("convertido"));
        assert_eq!(app.documentos.listar(&FiltroDocumentos::de(TipoDocumento::Albaran)).unwrap().len(), 5, "simular no borra");

        let hecho = app.borrado.borrar(&RangoDocumentos { simular: false, ..r }).unwrap();
        assert_eq!((hecho.borrados.len(), hecho.omitidos.len()), (1, 1));
        let numeros: Vec<_> = app.documentos.listar(&FiltroDocumentos::de(TipoDocumento::Albaran)).unwrap().iter().map(|d| (d.serie.clone(), d.numero)).collect();
        assert_eq!(numeros.len(), 4);
        assert!(!numeros.contains(&(String::new(), Some(3))));
    }

    #[test]
    fn no_borra_facturas_emitidas_y_si_borradores_por_fechas() {
        let app = app_de_prueba();
        app.documentos.crear(datos(TipoDocumento::Factura, 1), true).unwrap();
        app.documentos.crear(datos(TipoDocumento::Factura, 2), false).unwrap();
        app.documentos.crear(datos(TipoDocumento::Factura, 20), false).unwrap();
        let r = RangoDocumentos { ejercicio: None, desde: Some(fecha(1, 10)), hasta: Some(fecha(10, 10)), ..rango(TipoDocumento::Factura) };
        let informe = app.borrado.borrar(&r).unwrap();
        assert_eq!(informe.borrados.len(), 1, "el borrador del día 2");
        assert_eq!(informe.omitidos.len(), 1, "la factura emitida");
        assert!(informe.omitidos[0].motivo.contains("anúlala o rectifícala"));
        assert_eq!(app.documentos.listar(&FiltroDocumentos::de(TipoDocumento::Factura)).unwrap().len(), 2);
    }

    #[test]
    fn exige_limitar_el_rango() {
        let app = app_de_prueba();
        let todo = RangoDocumentos { ejercicio: None, ..rango(TipoDocumento::Albaran) };
        assert!(matches!(app.borrado.borrar(&todo), Err(ErrorApp::Validacion { .. })));
        let sin_ano = RangoDocumentos { desde_numero: Some(1), ..todo.clone() };
        assert!(matches!(app.borrado.borrar(&sin_ano), Err(ErrorApp::Validacion { .. })));
        let al_reves = RangoDocumentos { desde_numero: Some(5), hasta_numero: Some(1), ..rango(TipoDocumento::Albaran) };
        assert!(matches!(app.borrado.borrar(&al_reves), Err(ErrorApp::Validacion { .. })));
    }
}
