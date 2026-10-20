//! Listados y estadísticas (menús Listados y Estadística de FactuCont) como tablas genéricas.

use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::documento::{FiltroDocumentos, Lado, TipoDocumento};
use factora_core::informes::{self, CosteMedioCompras, Informe};
use serde::{Deserialize, Serialize};

use crate::{FiltroExistenciasVariantes, RepositorioDocumentos, ServicioTrazabilidad, ServicioVariantes};
use crate::error::ErrorApp;

/// Informe pedido y sus parámetros. Las fechas acotan la fecha del documento (o el vencimiento
/// en cobros y pagos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "informe", rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum SolicitudInforme {
    /// Listado de documentos de un tipo.
    Documentos {
        tipo: TipoDocumento,
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
        #[serde(default)]
        serie: Option<String>,
        #[serde(default)]
        tercero_id: Option<i64>,
    },
    VentasFormaPago {
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
    },
    /// Plazos de cobro de ventas. `pagados`: solo pagados (`true`) o pendientes (`false`).
    Cobros {
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
        #[serde(default)]
        pagados: Option<bool>,
    },
    /// Plazos de pago de gastos.
    Pagos {
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
        #[serde(default)]
        pagados: Option<bool>,
    },
    ConsumoArticulos {
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
    },
    ConsumoClientes {
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
    },
    ConsumidoresArticulo {
        codigo: String,
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
    },
    Beneficio {
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
    },
    LiquidacionAgentes {
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
    },
    /// Existencias con desglose por talla y color.
    ExistenciasVariantes {
        #[serde(default)]
        familia: Option<String>,
        #[serde(default)]
        bajo_minimos: Option<bool>,
    },
    /// Consumo de artículos con desglose por talla y color.
    ConsumoVariantes {
        #[serde(default)]
        desde: Option<NaiveDate>,
        #[serde(default)]
        hasta: Option<NaiveDate>,
    },
    /// Existencias por lote (de un artículo o de todos).
    ExistenciasLotes {
        #[serde(default)]
        codigo: Option<String>,
    },
    /// Lotes con existencias que caducan hasta una fecha (por omisión, en 30 días).
    CaducidadLotes {
        #[serde(default)]
        hasta: Option<NaiveDate>,
        #[serde(default)]
        familia: Option<String>,
    },
    /// Entradas y salidas de un lote de un artículo.
    TrazarLote { codigo: String, lote: String },
}

/// Menú de FactuCont en el que aparece un informe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum MenuInforme {
    Listados,
    Estadistica,
}

/// Tipo de un parámetro de informe, para que la interfaz construya el formulario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum TipoParametro {
    Fecha,
    Texto,
    TipoDocumento,
    /// Sí / no / indiferente.
    Booleano,
    /// Id de un cliente.
    Cliente,
    /// Código de un artículo.
    Articulo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ParametroInforme {
    /// Nombre del campo en `SolicitudInforme` (p. ej. "desde").
    pub nombre: String,
    pub etiqueta: String,
    pub tipo: TipoParametro,
    pub obligatorio: bool,
}

/// Descripción de un informe disponible: el valor de `informe` en `SolicitudInforme`, su nombre
/// visible, su menú y sus parámetros. Al añadir una variante a `SolicitudInforme` se describe aquí.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DescripcionInforme {
    pub informe: String,
    pub nombre: String,
    pub menu: MenuInforme,
    pub parametros: Vec<ParametroInforme>,
}

fn parametro(nombre: &str, etiqueta: &str, tipo: TipoParametro, obligatorio: bool) -> ParametroInforme {
    ParametroInforme { nombre: nombre.into(), etiqueta: etiqueta.into(), tipo, obligatorio }
}

fn periodo() -> Vec<ParametroInforme> {
    vec![parametro("desde", "Desde", TipoParametro::Fecha, false), parametro("hasta", "Hasta", TipoParametro::Fecha, false)]
}

/// Catálogo de informes disponibles.
pub fn catalogo() -> Vec<DescripcionInforme> {
    use MenuInforme::{Estadistica, Listados};
    let informe = |id: &str, nombre: &str, menu, mut extra: Vec<ParametroInforme>, con_periodo: bool| {
        let mut parametros = Vec::new();
        parametros.append(&mut extra);
        if con_periodo {
            parametros.extend(periodo());
        }
        DescripcionInforme { informe: id.into(), nombre: nombre.into(), menu, parametros }
    };
    vec![
        informe(
            "documentos",
            "Listado de documentos",
            Listados,
            vec![
                parametro("tipo", "Tipo de documento", TipoParametro::TipoDocumento, true),
                parametro("serie", "Serie", TipoParametro::Texto, false),
                parametro("tercero_id", "Cliente", TipoParametro::Cliente, false),
            ],
            true,
        ),
        informe("ventas_forma_pago", "Ventas por forma de pago", Listados, vec![], true),
        informe("cobros", "Cobros (plazos de ventas)", Listados, vec![parametro("pagados", "Pagados", TipoParametro::Booleano, false)], true),
        informe("pagos", "Pagos (plazos de gastos)", Listados, vec![parametro("pagados", "Pagados", TipoParametro::Booleano, false)], true),
        informe("liquidacion_agentes", "Liquidación de agentes", Listados, vec![], true),
        informe("consumo_articulos", "Consumo de artículos", Estadistica, vec![], true),
        informe("consumo_clientes", "Consumo de clientes", Estadistica, vec![], true),
        informe(
            "consumidores_articulo",
            "Consumidores de un artículo",
            Estadistica,
            vec![parametro("codigo", "Artículo", TipoParametro::Articulo, true)],
            true,
        ),
        informe("beneficio", "Cálculo del beneficio", Estadistica, vec![], true),
        informe(
            "existencias_variantes",
            "Existencias por talla y color",
            Listados,
            vec![
                parametro("familia", "Familia", TipoParametro::Texto, false),
                parametro("bajo_minimos", "Bajo mínimos", TipoParametro::Booleano, false),
            ],
            false,
        ),
        informe("consumo_variantes", "Consumo por talla y color", Estadistica, vec![], true),
        informe("existencias_lotes", "Existencias por lote", Listados, vec![parametro("codigo", "Artículo", TipoParametro::Articulo, false)], false),
        informe(
            "caducidad_lotes",
            "Caducidad de lotes",
            Listados,
            vec![parametro("hasta", "Caducan hasta", TipoParametro::Fecha, false), parametro("familia", "Familia", TipoParametro::Texto, false)],
            false,
        ),
        informe(
            "trazar_lote",
            "Trazar un lote",
            Estadistica,
            vec![parametro("codigo", "Artículo", TipoParametro::Articulo, true), parametro("lote", "Lote", TipoParametro::Texto, true)],
            false,
        ),
    ]
}

#[derive(Clone)]
pub struct ServicioInformes {
    documentos: Arc<dyn RepositorioDocumentos>,
    variantes: Option<(ServicioVariantes, ServicioTrazabilidad)>,
}

impl ServicioInformes {
    pub fn new(documentos: Arc<dyn RepositorioDocumentos>) -> Self {
        Self { documentos, variantes: None }
    }

    /// Añade los informes de tallas y colores y de trazabilidad.
    pub fn con_variantes(mut self, variantes: ServicioVariantes, trazabilidad: ServicioTrazabilidad) -> Self {
        self.variantes = Some((variantes, trazabilidad));
        self
    }

    fn variantes(&self) -> Result<&(ServicioVariantes, ServicioTrazabilidad), ErrorApp> {
        self.variantes.as_ref().ok_or_else(|| ErrorApp::NoPermitido { mensaje: "informes de variantes no disponibles".into() })
    }

    pub fn catalogo(&self) -> Vec<DescripcionInforme> {
        catalogo()
    }

    pub fn generar(&self, solicitud: &SolicitudInforme) -> Result<Informe, ErrorApp> {
        use SolicitudInforme as S;
        let periodo = |desde: &Option<NaiveDate>, hasta: &Option<NaiveDate>| FiltroDocumentos { desde: *desde, hasta: *hasta, ..Default::default() };
        Ok(match solicitud {
            S::Documentos { tipo, desde, hasta, serie, tercero_id } => {
                let filtro = FiltroDocumentos { tipo: Some(*tipo), serie: serie.clone(), tercero_id: *tercero_id, ..periodo(desde, hasta) };
                let mut docs = self.documentos.documentos(&filtro)?;
                docs.sort_by_key(|d| (d.datos.fecha, d.datos.serie.clone(), d.numero));
                informes::listado_documentos(&titulo_documentos(*tipo), &docs, *desde, *hasta)
            }
            S::VentasFormaPago { desde, hasta } => {
                let docs = self.documentos.documentos(&periodo(desde, hasta))?;
                informes::informe_ventas_forma_pago(&informes::ventas_por_forma_pago(&docs), *desde, *hasta)
            }
            S::Cobros { desde, hasta, pagados } | S::Pagos { desde, hasta, pagados } => {
                let (lado, titulo) = if matches!(solicitud, S::Cobros { .. }) { (Lado::Venta, "Cobros") } else { (Lado::Compra, "Pagos") };
                let titulo = match pagados {
                    Some(true) => format!("{titulo} realizados"),
                    Some(false) => format!("{titulo} pendientes"),
                    None => format!("{titulo} (todos los plazos)"),
                };
                let docs = self.documentos.documentos(&FiltroDocumentos::default())?;
                informes::informe_plazos(&informes::plazos(&docs, lado, *desde, *hasta, *pagados), &titulo, *desde, *hasta)
            }
            S::ConsumoArticulos { desde, hasta } => {
                let docs = self.documentos.documentos(&periodo(desde, hasta))?;
                informes::informe_consumo("Consumo de artículos", ("Código", "Descripción"), &informes::consumo_articulos(&docs), *desde, *hasta)
            }
            S::ConsumoClientes { desde, hasta } => {
                let docs = self.documentos.documentos(&periodo(desde, hasta))?;
                let mut informe = informes::informe_consumo("Consumo de clientes", ("NIF", "Cliente"), &informes::consumo_clientes(&docs), *desde, *hasta);
                informe.columnas[2].titulo = "Documentos".into();
                informe
            }
            S::ConsumidoresArticulo { codigo, desde, hasta } => {
                let docs = self.documentos.documentos(&periodo(desde, hasta))?;
                let titulo = format!("Consumidores del artículo {codigo}");
                informes::informe_consumo(&titulo, ("NIF", "Cliente"), &informes::consumidores_articulo(&docs, codigo), *desde, *hasta)
            }
            S::Beneficio { desde, hasta } => {
                let docs = self.documentos.documentos(&periodo(desde, hasta))?;
                let compras = self.documentos.documentos(&FiltroDocumentos::de(TipoDocumento::Gasto))?;
                informes::informe_beneficio(&informes::beneficio(&docs, &CosteMedioCompras::de(&compras)), *desde, *hasta)
            }
            S::LiquidacionAgentes { desde, hasta } => {
                let docs = self.documentos.documentos(&periodo(desde, hasta))?;
                informe_agentes(&informes::liquidacion_agentes(&docs), *desde, *hasta)
            }
            S::ExistenciasVariantes { familia, bajo_minimos } => {
                let filtro = FiltroExistenciasVariantes { articulo_id: None, familia: familia.clone(), bajo_minimos: bajo_minimos.unwrap_or(false) };
                self.variantes()?.0.informe_existencias(&filtro)?
            }
            S::ConsumoVariantes { desde, hasta } => self.variantes()?.0.informe_consumo(*desde, *hasta)?,
            S::ExistenciasLotes { codigo } => self.variantes()?.1.informe_existencias(codigo.as_deref())?,
            S::CaducidadLotes { hasta, familia } => self.variantes()?.1.informe_caducidades(*hasta, familia.as_deref())?,
            S::TrazarLote { codigo, lote } => self.variantes()?.1.informe_traza(codigo, lote)?,
        })
    }
}

fn titulo_documentos(tipo: TipoDocumento) -> String {
    match tipo {
        TipoDocumento::Presupuesto => "Listado de presupuestos",
        TipoDocumento::Albaran => "Listado de albaranes",
        TipoDocumento::Factura => "Listado de facturas",
        TipoDocumento::Tique => "Listado de ventas en mostrador",
        TipoDocumento::Gasto => "Listado de gastos",
        TipoDocumento::PedidoProveedor => "Listado de pedidos a proveedores",
    }
    .into()
}

fn informe_agentes(filas: &[informes::LiquidacionAgente], desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Informe {
    use factora_core::dinero::euros;
    let mut informe = informes::informe_consumo(
        "Liquidación de agentes",
        ("Agente", ""),
        &filas
            .iter()
            .map(|f| informes::Consumo {
                clave: format!("Agente {}", f.agente_id),
                descripcion: String::new(),
                unidades: f.documentos.into(),
                importe: f.comision,
            })
            .collect::<Vec<_>>(),
        desde,
        hasta,
    );
    informe.columnas[1].titulo = "Base".into();
    informe.columnas[2].titulo = "Documentos".into();
    informe.columnas[3].titulo = "Comisión".into();
    for (fila, f) in informe.filas.iter_mut().zip(filas) {
        fila[1] = euros(f.base);
    }
    informe
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_core::cliente::DatosCliente;
    use factora_core::documento::{DatosDocumento, Linea, Tercero};
    use factora_core::empresa::DatosEmpresa;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, RelojFijo, RepositorioEmpresa};

    fn app() -> Aplicacion {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos.guardar_empresa(&DatosEmpresa { codigo: "00001".into(), nombre: "ACME".into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() }).unwrap();
        let app = Aplicacion::con_reloj(repos, Arc::new(RelojFijo(NaiveDate::from_ymd_opt(2026, 10, 20).unwrap())));
        app.clientes.crear(DatosCliente { nombre: "Ana".into(), nif: "75546719E".into(), ..Default::default() }).unwrap();
        for (tipo, cantidad, precio) in [(TipoDocumento::Factura, dec!(2), dec!(10)), (TipoDocumento::Factura, dec!(1), dec!(10)), (TipoDocumento::Albaran, dec!(5), dec!(10))] {
            let mut d = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 3, 1).unwrap());
            d.tercero = Tercero { id: Some(1), ..Default::default() };
            d.lineas = vec![Linea { codigo: "A".into(), descripcion: "Tornillo".into(), cantidad, precio, iva: dec!(21), ..Default::default() }];
            app.documentos.crear(d, true).unwrap();
        }
        app
    }

    #[test]
    fn el_catalogo_describe_cada_variante() {
        // Cada informe del catálogo se puede pedir con sus parámetros obligatorios.
        for d in catalogo() {
            let mut solicitud = serde_json::json!({"informe": d.informe});
            for p in d.parametros.iter().filter(|p| p.obligatorio) {
                solicitud[&p.nombre] = match p.tipo {
                    TipoParametro::TipoDocumento => "factura".into(),
                    _ => "A".into(),
                };
            }
            let solicitud: SolicitudInforme = serde_json::from_value(solicitud).unwrap_or_else(|e| panic!("{}: {e}", d.informe));
            assert!(app().informes.generar(&solicitud).is_ok(), "{}", d.informe);
        }
    }

    #[test]
    fn genera_cada_informe() {
        let app = app();
        let marzo = (NaiveDate::from_ymd_opt(2026, 3, 1), NaiveDate::from_ymd_opt(2026, 3, 31));
        let facturas = app
            .informes
            .generar(&SolicitudInforme::Documentos { tipo: TipoDocumento::Factura, desde: marzo.0, hasta: marzo.1, serie: None, tercero_id: None })
            .unwrap();
        assert_eq!(facturas.filas.len(), 2);
        assert_eq!(facturas.totales.as_ref().unwrap()[4], "30,00 €");

        let consumo = app.informes.generar(&SolicitudInforme::ConsumoArticulos { desde: None, hasta: None }).unwrap();
        assert_eq!(consumo.filas, [vec!["A".to_string(), "Tornillo".into(), "3".into(), "30,00 €".into()]], "el albarán no es venta");

        let cobros = app.informes.generar(&SolicitudInforme::Cobros { desde: None, hasta: None, pagados: Some(false) }).unwrap();
        assert_eq!(cobros.filas.len(), 3, "dos facturas y un albarán sin facturar");
        assert_eq!(cobros.titulo, "Cobros pendientes");

        for solicitud in [
            SolicitudInforme::VentasFormaPago { desde: None, hasta: None },
            SolicitudInforme::ConsumoClientes { desde: None, hasta: None },
            SolicitudInforme::ConsumidoresArticulo { codigo: "A".into(), desde: None, hasta: None },
            SolicitudInforme::Beneficio { desde: None, hasta: None },
            SolicitudInforme::LiquidacionAgentes { desde: None, hasta: None },
            SolicitudInforme::Pagos { desde: None, hasta: None, pagados: None },
        ] {
            let informe = app.informes.generar(&solicitud).unwrap();
            assert!(informe.totales.as_ref().is_none_or(|t| t.len() == informe.columnas.len()), "{}", informe.titulo);
        }
    }
}
