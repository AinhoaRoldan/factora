//! Listados y estadísticas (menús Listados y Estadística de FactuCont) como tablas genéricas.

use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::articulo::{Articulo, FiltroArticulos};
use factora_core::cliente::misma_ruta;
use factora_core::documento::{FiltroDocumentos, Lado, TipoDocumento};
use factora_core::informes::{self, CosteMedioCompras, Informe};
use factora_core::listados_maestros;
use serde::{Deserialize, Serialize};

use crate::{FiltroExistenciasVariantes, ServicioTrazabilidad, ServicioVariantes};
use crate::error::ErrorApp;
use crate::{RepositorioAgentes, RepositorioArticulos, RepositorioClientes, RepositorioDocumentos, RepositorioProveedores};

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
    /// Tarifa de precios por familia y código. `tarifa`: 0 = precio de compra, 1 a 3 = venta
    /// (por omisión 1); `con_iva` por omisión sí.
    TarifaPrecios {
        #[serde(default)]
        familia: Option<String>,
        #[serde(default)]
        proveedor_id: Option<i64>,
        #[serde(default)]
        tarifa: Option<u8>,
        #[serde(default)]
        con_iva: Option<bool>,
    },
    /// Existencias con su mínimo; `bajo_minimos` lista solo los que están por debajo.
    Existencias {
        #[serde(default)]
        familia: Option<String>,
        #[serde(default)]
        proveedor_id: Option<i64>,
        #[serde(default)]
        bajo_minimos: Option<bool>,
        #[serde(default)]
        ignorar_sin_existencias: Option<bool>,
    },
    /// Inventario valorado a precio de compra; con `fecha`, las existencias a esa fecha.
    Inventario {
        #[serde(default)]
        familia: Option<String>,
        #[serde(default)]
        proveedor_id: Option<i64>,
        #[serde(default)]
        con_iva: Option<bool>,
        #[serde(default)]
        fecha: Option<NaiveDate>,
    },
    /// Fichas de clientes, opcionalmente de un agente, una ruta o un código postal (prefijo).
    ListadoClientes {
        #[serde(default)]
        agente_id: Option<i64>,
        #[serde(default)]
        ruta: Option<String>,
        #[serde(default)]
        codigo_postal: Option<String>,
    },
    ListadoProveedores {},
    /// Incentivos de los vendedores sobre las ventas en mostrador.
    LiquidacionVendedores {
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
    /// Id de un proveedor.
    Proveedor,
    /// Id de un agente o vendedor.
    Agente,
    /// Nombre de una familia de artículos.
    Familia,
    /// Nombre de una ruta comercial.
    Ruta,
    /// Tarifa de precios: 0 = compra, 1 a 3 = venta.
    Tarifa,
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
            "tarifa_precios",
            "Tarifa de precios",
            Listados,
            vec![
                parametro("familia", "Familia", TipoParametro::Familia, false),
                parametro("proveedor_id", "Proveedor", TipoParametro::Proveedor, false),
                parametro("tarifa", "Tarifa", TipoParametro::Tarifa, false),
                parametro("con_iva", "Con IVA", TipoParametro::Booleano, false),
            ],
            false,
        ),
        informe(
            "existencias",
            "Listado de existencias",
            Listados,
            vec![
                parametro("familia", "Familia", TipoParametro::Familia, false),
                parametro("proveedor_id", "Proveedor", TipoParametro::Proveedor, false),
                parametro("bajo_minimos", "Solo bajo mínimos", TipoParametro::Booleano, false),
                parametro("ignorar_sin_existencias", "Ignorar sin existencias", TipoParametro::Booleano, false),
            ],
            false,
        ),
        informe(
            "inventario",
            "Inventario valorado",
            Listados,
            vec![
                parametro("familia", "Familia", TipoParametro::Familia, false),
                parametro("proveedor_id", "Proveedor", TipoParametro::Proveedor, false),
                parametro("con_iva", "Con IVA", TipoParametro::Booleano, false),
                parametro("fecha", "A la fecha", TipoParametro::Fecha, false),
            ],
            false,
        ),
        informe(
            "listado_clientes",
            "Listado de clientes",
            Listados,
            vec![
                parametro("agente_id", "Agente", TipoParametro::Agente, false),
                parametro("ruta", "Ruta", TipoParametro::Ruta, false),
                parametro("codigo_postal", "Código postal (empieza por)", TipoParametro::Texto, false),
            ],
            false,
        ),
        informe("listado_proveedores", "Listado de proveedores", Listados, vec![], false),
        informe("liquidacion_vendedores", "Liquidación de vendedores", Listados, vec![], true),
        informe(
            "existencias_variantes",
            "Existencias por talla y color",
            Listados,
            vec![
                parametro("familia", "Familia", TipoParametro::Familia, false),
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
            vec![parametro("hasta", "Caducan hasta", TipoParametro::Fecha, false), parametro("familia", "Familia", TipoParametro::Familia, false)],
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

/// Maestros que necesitan los listados de artículos, clientes, proveedores y agentes.
#[derive(Clone)]
struct Maestros {
    articulos: Arc<dyn RepositorioArticulos>,
    clientes: Arc<dyn RepositorioClientes>,
    proveedores: Arc<dyn RepositorioProveedores>,
    agentes: Arc<dyn RepositorioAgentes>,
}

#[derive(Clone)]
pub struct ServicioInformes {
    documentos: Arc<dyn RepositorioDocumentos>,
    maestros: Option<Maestros>,
    variantes: Option<(ServicioVariantes, ServicioTrazabilidad)>,
}

impl ServicioInformes {
    pub fn new(documentos: Arc<dyn RepositorioDocumentos>) -> Self {
        Self { documentos, maestros: None, variantes: None }
    }

    /// Da acceso a los ficheros maestros (listados de artículos, clientes, proveedores y agentes).
    pub fn con_maestros(
        mut self,
        articulos: Arc<dyn RepositorioArticulos>,
        clientes: Arc<dyn RepositorioClientes>,
        proveedores: Arc<dyn RepositorioProveedores>,
        agentes: Arc<dyn RepositorioAgentes>,
    ) -> Self {
        self.maestros = Some(Maestros { articulos, clientes, proveedores, agentes });
        self
    }

    fn maestros(&self) -> Result<&Maestros, ErrorApp> {
        self.maestros.as_ref().ok_or_else(|| ErrorApp::NoPermitido { mensaje: "este listado no está disponible".into() })
    }

    /// Artículos filtrados por familia y proveedor, y el texto de esos filtros para el subtítulo.
    fn articulos(&self, familia: &Option<String>, proveedor_id: &Option<i64>) -> Result<(Vec<Articulo>, String), ErrorApp> {
        let m = self.maestros()?;
        let filtro = FiltroArticulos { familia: familia.clone().filter(|f| !f.trim().is_empty()), proveedor_id: *proveedor_id, ..Default::default() };
        let articulos = m.articulos.listar_articulos("")?.into_iter().filter(|a| filtro.admite(a)).collect();
        let proveedor = proveedor_id.map(|id| m.proveedores.obtener_proveedor(id)).transpose()?.flatten().map(|p| p.datos.nombre);
        let texto = listados_maestros::descripcion_filtros(filtro.familia.as_deref(), proveedor.as_deref());
        Ok((articulos, texto))
    }

    fn nombre_agente(&self) -> Result<impl Fn(i64) -> Option<(String, String)> + use<>, ErrorApp> {
        let agentes = self.maestros.as_ref().map(|m| m.agentes.listar_agentes("")).transpose()?.unwrap_or_default();
        Ok(move |id| agentes.iter().find(|a| a.id == id).map(|a| (a.datos.codigo.clone(), a.datos.nombre.clone())))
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
                informes::informe_liquidacion("Liquidación de agentes", &informes::liquidacion_agentes(&docs), self.nombre_agente()?, *desde, *hasta)
            }
            S::TarifaPrecios { familia, proveedor_id, tarifa, con_iva } => {
                let tarifa = tarifa.unwrap_or(1);
                if tarifa > 3 {
                    return Err(crate::articulos::validacion("tarifa", "usa 0 (compra) o una tarifa de venta del 1 al 3"));
                }
                let (articulos, filtros) = self.articulos(familia, proveedor_id)?;
                listados_maestros::tarifa_precios(&articulos, tarifa, con_iva.unwrap_or(true), &filtros)
            }
            S::Existencias { familia, proveedor_id, bajo_minimos, ignorar_sin_existencias } => {
                let (articulos, filtros) = self.articulos(familia, proveedor_id)?;
                listados_maestros::existencias(&articulos, bajo_minimos.unwrap_or(false), ignorar_sin_existencias.unwrap_or(false), &filtros)
            }
            S::Inventario { familia, proveedor_id, con_iva, fecha } => {
                let (mut articulos, filtros) = self.articulos(familia, proveedor_id)?;
                if let Some(fecha) = fecha {
                    let docs = self.documentos.documentos(&FiltroDocumentos { desde: fecha.succ_opt(), ..Default::default() })?;
                    articulos = listados_maestros::existencias_a_fecha(&articulos, &docs, *fecha);
                }
                listados_maestros::inventario(&articulos, con_iva.unwrap_or(false), *fecha, &filtros)
            }
            S::ListadoClientes { agente_id, ruta, codigo_postal } => {
                let m = self.maestros()?;
                let ruta = ruta.as_deref().map(str::trim).filter(|r| !r.is_empty());
                let cp = codigo_postal.as_deref().map(str::trim).filter(|c| !c.is_empty());
                let clientes: Vec<_> = m
                    .clientes
                    .listar("")?
                    .into_iter()
                    .filter(|c| agente_id.is_none_or(|a| c.datos.agente_id == Some(a)))
                    .filter(|c| ruta.is_none_or(|r| misma_ruta(r, &c.datos.ruta)))
                    .filter(|c| cp.is_none_or(|p| c.datos.codigo_postal.starts_with(p)))
                    .collect();
                let agente = agente_id.and_then(|id| self.nombre_agente().ok().and_then(|f| f(id))).map(|(_, nombre)| nombre);
                let filtros = [agente.map(|a| format!("Agente {a}")), ruta.map(|r| format!("Ruta {r}")), cp.map(|c| format!("C.P. {c}…"))]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>();
                let filtros = if filtros.is_empty() { "Todos los clientes".to_string() } else { filtros.join(" · ") };
                listados_maestros::listado_clientes(&clientes, &filtros)
            }
            S::ListadoProveedores {} => listados_maestros::listado_proveedores(&self.maestros()?.proveedores.listar_proveedores("")?),
            S::LiquidacionVendedores { desde, hasta } => {
                let docs = self.documentos.documentos(&FiltroDocumentos { tipo: Some(TipoDocumento::Tique), ..periodo(desde, hasta) })?;
                let agentes = self.maestros()?.agentes.listar_agentes("")?;
                let incentivo = |id: i64| agentes.iter().find(|a| a.id == id).map(|a| a.datos.comision).unwrap_or_default();
                let filas = informes::liquidacion_vendedores(&docs, incentivo);
                informes::informe_liquidacion("Liquidación de vendedores", &filas, self.nombre_agente()?, *desde, *hasta)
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

    #[test]
    fn listados_de_maestros() {
        use factora_core::articulo::{DatosArticulo, Tarifa};
        use factora_core::proveedor::DatosProveedor;
        let app = app();
        let proveedor = app.proveedores.crear(DatosProveedor { nombre: "Suministros".into(), ..Default::default() }).unwrap();
        let mut a = DatosArticulo {
            codigo: "A".into(),
            descripcion: "Tornillo".into(),
            familia: "Tornillería".into(),
            proveedor_id: Some(proveedor.id),
            precio_compra: dec!(5),
            existencias_iniciales: dec!(10),
            existencias_minimas: dec!(20),
            ..Default::default()
        };
        a.tarifas[1] = Tarifa { margen: None, precio: dec!(10) };
        let a = app.articulos.crear(a).unwrap();
        let mut venta = DatosDocumento::nuevo(TipoDocumento::Factura, NaiveDate::from_ymd_opt(2026, 3, 1).unwrap());
        venta.tercero = Tercero { id: Some(1), ..Default::default() };
        venta.lineas = vec![Linea { articulo_id: Some(a.id), codigo: "A".into(), descripcion: "Tornillo".into(), cantidad: dec!(3), precio: dec!(10), iva: dec!(21), ..Default::default() }];
        app.documentos.crear(venta, true).unwrap();
        app.articulos.crear(DatosArticulo { codigo: "B".into(), descripcion: "Martillo".into(), precio_compra: dec!(1), existencias_iniciales: dec!(1), ..Default::default() }).unwrap();

        let tarifa = app.informes.generar(&SolicitudInforme::TarifaPrecios { familia: Some("tornillería".into()), proveedor_id: None, tarifa: Some(2), con_iva: None }).unwrap();
        assert_eq!((tarifa.filas.len(), tarifa.filas[0][4].as_str()), (1, "12,10 €"));
        assert!(tarifa.subtitulo.ends_with("Familia tornillería"));
        assert!(app.informes.generar(&SolicitudInforme::TarifaPrecios { familia: None, proveedor_id: None, tarifa: Some(4), con_iva: None }).is_err());

        // La venta de 3 unidades de A deja 7, por debajo del mínimo de 20.
        let bajo = app
            .informes
            .generar(&SolicitudInforme::Existencias { familia: None, proveedor_id: Some(proveedor.id), bajo_minimos: Some(true), ignorar_sin_existencias: None })
            .unwrap();
        assert_eq!(bajo.filas, [vec!["A".to_string(), "Tornillo".into(), "Tornillería".into(), "7".into(), "20".into(), "13".into()]]);
        assert_eq!(bajo.subtitulo, "Proveedor Suministros");

        let actual = app.informes.generar(&SolicitudInforme::Inventario { familia: None, proveedor_id: None, con_iva: None, fecha: None }).unwrap();
        assert_eq!(actual.totales.unwrap()[4], "36,00 €", "7 × 5 + 1 × 1");
        let antes = app
            .informes
            .generar(&SolicitudInforme::Inventario { familia: None, proveedor_id: None, con_iva: None, fecha: NaiveDate::from_ymd_opt(2026, 2, 28) })
            .unwrap();
        assert_eq!(antes.totales.unwrap()[4], "51,00 €", "antes de las ventas de marzo había 10 de A");

        let clientes = app.informes.generar(&SolicitudInforme::ListadoClientes { agente_id: None, ruta: None, codigo_postal: Some("28".into()) }).unwrap();
        assert!(clientes.filas.is_empty());
        let proveedores = app.informes.generar(&SolicitudInforme::ListadoProveedores {}).unwrap();
        assert_eq!(proveedores.filas[0][1], "Suministros");
    }

    #[test]
    fn liquidaciones_de_agentes_y_vendedores_con_nombre() {
        use factora_core::agente::DatosAgente;
        let app = app();
        let agente = app.agentes.crear(DatosAgente { nombre: "Eva".into(), comision: dec!(10), ..Default::default() }).unwrap();
        for tipo in [TipoDocumento::Factura, TipoDocumento::Tique] {
            let mut d = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 4, 1).unwrap());
            if tipo == TipoDocumento::Factura {
                d.tercero = Tercero { id: Some(1), ..Default::default() };
                d.comision = dec!(5);
            }
            d.agente_id = Some(agente.id);
            d.lineas = vec![Linea { descripcion: "Servicio".into(), cantidad: dec!(1), precio: dec!(100), iva: dec!(21), ..Default::default() }];
            app.documentos.crear(d, true).unwrap();
        }
        let agentes = app.informes.generar(&SolicitudInforme::LiquidacionAgentes { desde: None, hasta: None }).unwrap();
        assert_eq!(agentes.filas, [vec!["001".to_string(), "Eva".into(), "1".into(), "100,00 €".into(), "5,00 €".into()]]);
        let vendedores = app.informes.generar(&SolicitudInforme::LiquidacionVendedores { desde: None, hasta: None }).unwrap();
        assert_eq!(vendedores.titulo, "Liquidación de vendedores");
        assert_eq!(vendedores.filas[0][4], "10,00 €", "tique de 100 € al 10 % de la ficha");
    }
}
