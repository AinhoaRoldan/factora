//! Importación desde FactuCont 5 a una empresa **nueva** de Factora.
//!
//! El puerto [`LectorFactuCont`] (implementado en `factora-import`) lee la carpeta de FactuCont y
//! traduce sus registros a datos de Factora; este caso de uso crea la empresa con
//! [`GestorEmpresas`], da de alta los maestros con sus casos de uso (con sus validaciones),
//! enlaza referencias (agente por código o nombre, proveedor por nombre, cliente o proveedor de
//! cada documento por NIF o nombre fiscal, artículo por código), guarda los documentos como
//! históricos ([`crate::ServicioDocumentos::importar`]: emitidos, sin Veri*factu) y compara las
//! bases que guardó FactuCont con las que calcula Factora. Lo que no cuadra se informa; no se
//! corrige en silencio.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{Datelike, NaiveDate};
use factora_core::agente::DatosAgente;
use factora_core::articulo::DatosArticulo;
use factora_core::calculo::Totales;
use factora_core::cliente::DatosCliente;
use factora_core::configuracion::Configuracion;
use factora_core::documento::{DatosDocumento, Lado, TipoDocumento, numero_visible};
use factora_core::empresa::{DatosEmpresa, ResumenEmpresa, es_codigo_empresa};
use factora_core::listas::Lista;
use factora_core::plazos::{FormaPago, Plazo};
use factora_core::proveedor::DatosProveedor;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::reloj::{Reloj, RelojSistema};
use crate::{Aplicacion, GestorEmpresas};

/// Puerto: lectura de una instalación de FactuCont (carpeta con `EMPRESA.dbf` y una subcarpeta
/// por empresa).
pub trait LectorFactuCont: Send + Sync {
    /// Empresas que contiene la carpeta, con el número de registros de cada tabla.
    fn analizar(&self, carpeta: &Path) -> Result<AnalisisFactuCont, ErrorApp>;
    /// Datos de una empresa ya traducidos a Factora (sin ids: los enlaces van por código o nombre).
    fn leer(&self, carpeta: &Path, empresa: &str) -> Result<DatosFactuCont, ErrorApp>;
}

/// Resultado de analizar una carpeta de FactuCont.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct AnalisisFactuCont {
    pub carpeta: String,
    pub empresas: Vec<EmpresaFactuCont>,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EmpresaFactuCont {
    pub codigo: String,
    pub nombre: String,
    pub nif: String,
    /// La empresa tenía clave de acceso en FactuCont (no se importa).
    pub con_clave: bool,
    pub tablas: Vec<TablaFactuCont>,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct TablaFactuCont {
    /// Nombre del fichero sin extensión (`CLIENTE`, `INGRESO1`…).
    pub tabla: String,
    /// Qué contiene ("Clientes", "Facturas"…).
    pub descripcion: String,
    /// Registros vigentes.
    pub registros: usize,
    /// Registros con borrado lógico (no se importan).
    pub borrados: usize,
}

/// Identifica un documento de FactuCont: tipo, serie, ejercicio y número.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ClaveDocumento {
    pub tipo: TipoDocumento,
    pub serie: String,
    pub ejercicio: i32,
    pub numero: u32,
}

impl ClaveDocumento {
    /// "factura B/2600001".
    pub fn texto(&self) -> String {
        format!("{} {}", self.tipo.nombre(), numero_visible(&self.serie, self.ejercicio, Some(self.numero)))
    }
}

/// Base de un tipo de IVA tal como la guardó FactuCont (`BASEn` / `IVAn`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseFactuCont {
    pub iva: Decimal,
    pub base: Decimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClienteFactuCont {
    pub datos: DatosCliente,
    /// Código del agente en FactuCont (vacío = sin agente).
    pub agente: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArticuloFactuCont {
    pub datos: DatosArticulo,
    /// Nombre del proveedor habitual (FactuCont lo guarda por nombre).
    pub proveedor: String,
    /// Existencias actuales en FactuCont (tras todos sus documentos).
    pub existencias: Decimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DocumentoFactuCont {
    pub clave: ClaveDocumento,
    /// Datos con el tercero copiado del documento (sin id) y los plazos de `PLAZOS` (o vacíos).
    pub datos: DatosDocumento,
    /// Nombre del agente (vacío = sin agente).
    pub agente: String,
    /// Bases guardadas por FactuCont, para comprobar el cálculo.
    pub bases: Vec<BaseFactuCont>,
    /// Importe retenido guardado por FactuCont.
    pub retenido: Decimal,
    /// Importe pendiente de cobro o pago según la cabecera.
    pub pendiente: Decimal,
    /// Marcado como facturado / convertido en FactuCont.
    pub convertido: bool,
    /// Documentos de los que procede (de las líneas «===== albarán nº … =====»).
    pub origenes: Vec<ClaveDocumento>,
}

/// Algo que no se ha podido importar y por qué.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Omision {
    pub elemento: String,
    pub motivo: String,
}

/// Datos de una empresa de FactuCont traducidos a Factora.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DatosFactuCont {
    pub empresa: DatosEmpresa,
    /// Configuración de funcionamiento (`Empresa.ini`), si se pudo leer.
    pub configuracion: Option<Configuracion>,
    pub formas_pago: Vec<FormaPago>,
    pub familias: Vec<String>,
    pub rutas: Vec<String>,
    pub agentes: Vec<DatosAgente>,
    pub clientes: Vec<ClienteFactuCont>,
    pub proveedores: Vec<DatosProveedor>,
    pub articulos: Vec<ArticuloFactuCont>,
    pub documentos: Vec<DocumentoFactuCont>,
    /// Registros que ya no se pudieron traducir al leer.
    pub omitidos: Vec<Omision>,
    pub avisos: Vec<String>,
}

/// Diferencia entre lo que guardó FactuCont y lo que calcula Factora.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Descuadre {
    pub documento: String,
    /// "base al 21 %", "retención"…
    pub concepto: String,
    pub factucont: Decimal,
    pub factora: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Recuento {
    pub elemento: String,
    pub importados: usize,
}

/// Informe de una importación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeImportacion {
    /// Empresa de Factora creada.
    pub empresa: ResumenEmpresa,
    pub importados: Vec<Recuento>,
    pub omitidos: Vec<Omision>,
    pub descuadres: Vec<Descuadre>,
    pub avisos: Vec<String>,
}

/// Empresa recién importada (abierta) y su informe.
pub struct Importacion {
    pub app: Aplicacion,
    pub informe: InformeImportacion,
}

/// Caso de uso: analizar una carpeta de FactuCont e importar una de sus empresas.
#[derive(Clone)]
pub struct ServicioImportacion {
    empresas: GestorEmpresas,
    lector: Arc<dyn LectorFactuCont>,
    reloj: Arc<dyn Reloj>,
}

impl ServicioImportacion {
    pub fn new(empresas: GestorEmpresas, lector: Arc<dyn LectorFactuCont>) -> Self {
        Self { empresas, lector, reloj: Arc::new(RelojSistema) }
    }

    pub fn con_reloj(self, reloj: Arc<dyn Reloj>) -> Self {
        Self { reloj, ..self }
    }

    pub fn analizar(&self, carpeta: &str) -> Result<AnalisisFactuCont, ErrorApp> {
        self.lector.analizar(&ruta(carpeta)?)
    }

    /// Importa la empresa `empresa` de la carpeta en una empresa nueva de Factora con el código
    /// `codigo_destino` (por omisión, el mismo de FactuCont si está libre, o el siguiente).
    pub fn importar(&self, carpeta: &str, empresa: &str, codigo_destino: Option<&str>) -> Result<Importacion, ErrorApp> {
        let datos = self.lector.leer(&ruta(carpeta)?, empresa)?;
        let (app, avisos_empresa) = self.crear_empresa(&datos, codigo_destino)?;
        let mut volcado = Volcado::new(&app);
        volcado.avisos.extend(datos.avisos.iter().cloned());
        volcado.avisos.extend(avisos_empresa);
        volcado.omitidos.extend(datos.omitidos.iter().cloned());
        volcado.catalogos(&datos)?;
        volcado.agentes(&datos.agentes);
        volcado.proveedores(&datos.proveedores);
        volcado.clientes(&datos.clientes);
        volcado.articulos(&datos.articulos);
        volcado.documentos(&datos.documentos);
        volcado.ajustar_existencias(&datos.articulos)?;
        let empresa = app.empresa.obtener()?.resumen();
        let informe = volcado.informe(empresa);
        Ok(Importacion { app, informe })
    }

    fn crear_empresa(&self, datos: &DatosFactuCont, codigo_destino: Option<&str>) -> Result<(Aplicacion, Vec<String>), ErrorApp> {
        let mut empresa = datos.empresa.clone();
        empresa.ejercicio = datos.documentos.iter().map(|d| d.clave.ejercicio).max().unwrap_or_else(|| self.reloj.hoy().year());
        let existentes: HashSet<String> = self.empresas.listar()?.into_iter().map(|e| e.codigo).collect();
        empresa.codigo = match codigo_destino.map(str::trim).filter(|c| !c.is_empty()) {
            Some(codigo) => codigo.to_string(),
            None if es_codigo_empresa(&empresa.codigo) && !existentes.contains(&empresa.codigo) => empresa.codigo,
            None => String::new(),
        };
        guardar_saneando(empresa, sanear_empresa, |d| self.empresas.crear(d))
            .map(|(app, quitados)| (app, quitados.into_iter().map(|q| format!("Empresa: {q}")).collect()))
    }
}

fn ruta(carpeta: &str) -> Result<PathBuf, ErrorApp> {
    let carpeta = carpeta.trim();
    if carpeta.is_empty() {
        return Err(validacion("carpeta", "indica la carpeta de FactuCont"));
    }
    Ok(PathBuf::from(carpeta))
}

fn validacion(campo: &'static str, mensaje: &str) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![factora_core::validacion::ErrorCampo { campo, mensaje: mensaje.into() }] }
}

/// Intenta guardar; si la validación falla solo en campos prescindibles, `sanear` los vacía (y
/// anota el valor original donde proceda) y se reintenta una vez. Devuelve los campos quitados.
fn guardar_saneando<T: Clone, R>(
    datos: T,
    sanear: impl Fn(&mut T, &str) -> bool,
    guardar: impl Fn(T) -> Result<R, ErrorApp>,
) -> Result<(R, Vec<String>), ErrorApp> {
    let errores = match guardar(datos.clone()) {
        Err(ErrorApp::Validacion { errores }) => errores,
        otro => return otro.map(|r| (r, Vec::new())),
    };
    let mut saneado = datos;
    let mut quitados = Vec::new();
    for e in &errores {
        if !sanear(&mut saneado, e.campo) {
            return Err(ErrorApp::Validacion { errores });
        }
        quitados.push(format!("se descarta {} ({})", e.campo, e.mensaje));
    }
    guardar(saneado).map(|r| (r, quitados))
}

fn anotar(notas: &mut String, texto: String) {
    if !notas.is_empty() {
        notas.push('\n');
    }
    notas.push_str(&texto);
}

fn sanear_empresa(d: &mut DatosEmpresa, campo: &str) -> bool {
    match campo {
        "iban" => d.iban.clear(),
        "bic" => d.bic.clear(),
        "codigo_postal" => d.codigo_postal.clear(),
        "email" => d.email.clear(),
        _ => return false,
    }
    true
}

fn sanear_cliente(d: &mut DatosCliente, campo: &str) -> bool {
    let original = match campo {
        "nif" => std::mem::take(&mut d.nif),
        "email" => std::mem::take(&mut d.email),
        "codigo_postal" => std::mem::take(&mut d.codigo_postal),
        "recargo_equivalencia" => {
            d.recargo_equivalencia = false;
            "recargo de equivalencia".into()
        }
        "comision" => std::mem::take(&mut d.comision).to_string(),
        _ => return false,
    };
    anotar(&mut d.notas, format!("Dato de FactuCont no válido ({campo}): {original}"));
    true
}

fn sanear_proveedor(d: &mut DatosProveedor, campo: &str) -> bool {
    let original = match campo {
        "nif" => std::mem::take(&mut d.nif),
        "email" => std::mem::take(&mut d.email),
        "codigo_postal" => std::mem::take(&mut d.codigo_postal),
        "iban" | "bic" => {
            let iban = format!("{} {}", std::mem::take(&mut d.iban), std::mem::take(&mut d.bic));
            iban.trim().to_string()
        }
        "retencion" => std::mem::take(&mut d.retencion).to_string(),
        "epigrafe" => d.epigrafe.take().map(|e| e.to_string()).unwrap_or_default(),
        _ => return false,
    };
    anotar(&mut d.notas, format!("Dato de FactuCont no válido ({campo}): {original}"));
    true
}

fn sanear_articulo(d: &mut DatosArticulo, campo: &str) -> bool {
    match campo {
        "codigo_barras" => anotar(&mut d.notas, format!("Código de barras no válido: {}", std::mem::take(&mut d.codigo_barras))),
        "descuento" => d.descuento = Decimal::ZERO,
        "comision" => d.comision = Decimal::ZERO,
        _ => return false,
    }
    true
}

/// Clave de búsqueda por NIF o por nombre: mayúsculas, sin espacios ni guiones.
fn clave(texto: &str) -> String {
    texto.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_uppercase).collect()
}

/// Terceros ya importados, por NIF y por nombre (comercial y fiscal).
#[derive(Default)]
struct Indice {
    por_nif: HashMap<String, i64>,
    por_nombre: HashMap<String, i64>,
}

impl Indice {
    fn anotar(&mut self, id: i64, nif: &str, nombres: &[&str]) {
        if !clave(nif).is_empty() {
            self.por_nif.entry(clave(nif)).or_insert(id);
        }
        for nombre in nombres.iter().map(|n| clave(n)).filter(|n| !n.is_empty()) {
            self.por_nombre.entry(nombre).or_insert(id);
        }
    }

    fn buscar(&self, nif: &str, nombre: &str) -> Option<i64> {
        self.por_nif.get(&clave(nif)).or_else(|| self.por_nombre.get(&clave(nombre))).copied()
    }
}

/// Estado de una importación en curso.
struct Volcado<'a> {
    app: &'a Aplicacion,
    recuentos: Vec<Recuento>,
    omitidos: Vec<Omision>,
    descuadres: Vec<Descuadre>,
    avisos: Vec<String>,
    agentes_por_codigo: HashMap<String, i64>,
    agentes_por_nombre: HashMap<String, i64>,
    clientes: Indice,
    proveedores: Indice,
    articulos: HashMap<String, i64>,
    documentos: HashMap<ClaveDocumento, i64>,
}

impl<'a> Volcado<'a> {
    fn new(app: &'a Aplicacion) -> Self {
        Self {
            app,
            recuentos: vec![Recuento { elemento: "empresa".into(), importados: 1 }],
            omitidos: Vec::new(),
            descuadres: Vec::new(),
            avisos: Vec::new(),
            agentes_por_codigo: HashMap::new(),
            agentes_por_nombre: HashMap::new(),
            clientes: Indice::default(),
            proveedores: Indice::default(),
            articulos: HashMap::new(),
            documentos: HashMap::new(),
        }
    }

    fn contar(&mut self, elemento: &str, importados: usize) {
        self.recuentos.push(Recuento { elemento: elemento.into(), importados });
    }

    fn omitir(&mut self, elemento: String, error: &ErrorApp) {
        let motivo = match error {
            ErrorApp::Validacion { errores } => {
                errores.iter().map(|e| format!("{}: {}", e.campo, e.mensaje)).collect::<Vec<_>>().join("; ")
            }
            otro => otro.to_string(),
        };
        self.omitidos.push(Omision { elemento, motivo });
    }

    fn catalogos(&mut self, datos: &DatosFactuCont) -> Result<(), ErrorApp> {
        if let Some(configuracion) = &datos.configuracion
            && let Err(e) = self.app.configuracion.actualizar(configuracion.clone())
        {
            self.omitir("configuración de funcionamiento".into(), &e);
        }
        let mut existentes: HashSet<String> =
            self.app.formas_pago.listar()?.into_iter().map(|f| f.forma.nombre.to_lowercase()).collect();
        let mut nuevas = 0;
        for forma in &datos.formas_pago {
            if !existentes.insert(forma.nombre.trim().to_lowercase()) {
                continue;
            }
            match self.app.formas_pago.crear(forma.clone()) {
                Ok(_) => nuevas += 1,
                Err(e) => self.omitir(format!("forma de pago «{}»", forma.nombre), &e),
            }
        }
        self.contar("formas de pago nuevas", nuevas);
        for (lista, valores, nombre) in [(Lista::Familias, &datos.familias, "familias"), (Lista::Rutas, &datos.rutas, "rutas")] {
            let mut todas = self.app.listas.obtener(lista)?;
            todas.extend(valores.iter().cloned());
            match self.app.listas.guardar(lista, todas) {
                Ok(_) => self.contar(nombre, valores.len()),
                Err(e) => self.omitir(format!("lista de {nombre}"), &e),
            }
        }
        Ok(())
    }

    fn agentes(&mut self, agentes: &[DatosAgente]) {
        let mut n = 0;
        for datos in agentes {
            match self.app.agentes.crear(datos.clone()) {
                Ok(a) => {
                    n += 1;
                    self.agentes_por_codigo.insert(clave(&datos.codigo), a.id);
                    self.agentes_por_nombre.insert(clave(&a.datos.nombre), a.id);
                }
                Err(e) => self.omitir(format!("agente {} {}", datos.codigo, datos.nombre), &e),
            }
        }
        self.contar("agentes", n);
    }

    fn proveedores(&mut self, proveedores: &[DatosProveedor]) {
        let mut n = 0;
        for datos in proveedores {
            match guardar_saneando(datos.clone(), sanear_proveedor, |d| self.app.proveedores.crear(d)) {
                Ok((p, quitados)) => {
                    n += 1;
                    let d = &p.datos;
                    self.proveedores.anotar(p.id, &datos.nif, &[&d.nombre, &d.nombre_fiscal]);
                    self.avisos.extend(quitados.into_iter().map(|q| format!("Proveedor {} {}: {q}", d.codigo, d.nombre)));
                }
                Err(e) => self.omitir(format!("proveedor {} {}", datos.codigo, datos.nombre), &e),
            }
        }
        self.contar("proveedores", n);
    }

    fn clientes(&mut self, clientes: &[ClienteFactuCont]) {
        let mut n = 0;
        for c in clientes {
            let mut datos = c.datos.clone();
            if !c.agente.trim().is_empty() {
                datos.agente_id = self.agentes_por_codigo.get(&clave(&c.agente)).copied();
                if datos.agente_id.is_none() {
                    self.avisos.push(format!("Cliente {} {}: el agente «{}» no existe", datos.codigo, datos.nombre, c.agente));
                }
            }
            match guardar_saneando(datos, sanear_cliente, |d| self.app.clientes.crear(d)) {
                Ok((cliente, quitados)) => {
                    n += 1;
                    let d = &cliente.datos;
                    self.clientes.anotar(cliente.id, &c.datos.nif, &[&d.nombre, &d.nombre_fiscal]);
                    self.avisos.extend(quitados.into_iter().map(|q| format!("Cliente {} {}: {q}", d.codigo, d.nombre)));
                }
                Err(e) => self.omitir(format!("cliente {} {}", c.datos.codigo, c.datos.nombre), &e),
            }
        }
        self.contar("clientes", n);
    }

    fn articulos(&mut self, articulos: &[ArticuloFactuCont]) {
        let mut n = 0;
        for a in articulos {
            let mut datos = a.datos.clone();
            if !a.proveedor.trim().is_empty() {
                datos.proveedor_id = self.proveedores.buscar("", &a.proveedor);
                if datos.proveedor_id.is_none() {
                    anotar(&mut datos.notas, format!("Proveedor en FactuCont: {}", a.proveedor));
                }
            }
            match guardar_saneando(datos, sanear_articulo, |d| self.app.articulos.crear(d)) {
                Ok((articulo, quitados)) => {
                    n += 1;
                    self.articulos.insert(articulo.datos.codigo.clone(), articulo.id);
                    self.avisos.extend(quitados.into_iter().map(|q| format!("Artículo {}: {q}", articulo.datos.codigo)));
                }
                Err(e) => self.omitir(format!("artículo {}", a.datos.codigo), &e),
            }
        }
        self.contar("artículos", n);
    }

    /// Los documentos de origen (presupuestos, albaranes, tiques, pedidos) van antes que las
    /// facturas y gastos en que se convirtieron.
    fn documentos(&mut self, documentos: &[DocumentoFactuCont]) {
        let mut ordenados: Vec<&DocumentoFactuCont> = documentos.iter().collect();
        ordenados.sort_by_key(|d| (orden_importacion(d.clave.tipo), d.datos.fecha, d.clave.serie.clone(), d.clave.ejercicio, d.clave.numero));
        let mut sin_tercero = 0;
        let mut convertidos: HashSet<i64> = HashSet::new();
        for tipo in ORDEN_IMPORTACION {
            let mut n = 0;
            for doc in ordenados.iter().filter(|d| d.clave.tipo == tipo) {
                let nombre = doc.clave.texto();
                if self.documentos.contains_key(&doc.clave) {
                    self.omitidos.push(Omision { elemento: nombre, motivo: "número repetido".into() });
                    continue;
                }
                let mut datos = doc.datos.clone();
                let indice = if tipo.lado() == Lado::Venta { &self.clientes } else { &self.proveedores };
                datos.tercero.id = indice.buscar(&datos.tercero.nif, &datos.tercero.nombre);
                if datos.tercero.id.is_none() && tipo.exige_tercero() {
                    sin_tercero += 1;
                }
                if !doc.agente.trim().is_empty() {
                    datos.agente_id = self.agentes_por_nombre.get(&clave(&doc.agente)).copied();
                }
                let origenes: Vec<i64> = doc
                    .origenes
                    .iter()
                    .filter_map(|o| self.documentos.get(o).copied())
                    .filter(|id| convertidos.insert(*id))
                    .collect();
                for linea in &mut datos.lineas {
                    linea.articulo_id = self.articulos.get(linea.codigo.trim()).copied();
                    // Las líneas que vienen de un albarán ya movieron existencias con él.
                    linea.mueve_stock &= origenes.is_empty();
                }
                if datos.plazos.is_empty() {
                    let total = self.app.calculo.totales(&datos.lineas_calculo(), &datos.condiciones).total;
                    datos.plazos = plazos_historicos(total, datos.fecha, doc.pendiente);
                }
                match self.app.documentos.importar(datos, doc.clave.ejercicio, doc.clave.numero, &origenes) {
                    Ok(guardado) => {
                        n += 1;
                        self.documentos.insert(doc.clave.clone(), guardado.id);
                        self.descuadres.extend(descuadres(&nombre, doc, &guardado.totales));
                    }
                    Err(e) => self.omitir(nombre, &e),
                }
            }
            self.contar(plural(tipo), n);
        }
        let pendientes_de_enlazar = documentos
            .iter()
            .filter(|d| d.convertido && self.documentos.get(&d.clave).is_some_and(|id| !convertidos.contains(id)))
            .count();
        if pendientes_de_enlazar > 0 {
            self.avisos.push(format!(
                "Documentos marcados como facturados en FactuCont sin el documento al que pasaron (quedan pendientes de \
                 facturar): {pendientes_de_enlazar}"
            ));
        }
        if sin_tercero > 0 {
            self.avisos.push(format!(
                "Documentos sin cliente o proveedor enlazado (no se encuentra ni por NIF ni por nombre; conservan los \
                 datos fiscales del documento): {sin_tercero}"
            ));
        }
    }

    /// En Factora las existencias son las iniciales más los movimientos de los documentos: las
    /// iniciales se ajustan para que las actuales coincidan con las de FactuCont.
    fn ajustar_existencias(&mut self, articulos: &[ArticuloFactuCont]) -> Result<(), ErrorApp> {
        for a in articulos {
            let Some(&id) = self.articulos.get(a.datos.codigo.trim()) else { continue };
            let articulo = self.app.articulos.obtener(id)?;
            let diferencia = a.existencias - articulo.existencias;
            if !diferencia.is_zero() {
                let mut datos = articulo.datos;
                datos.existencias_iniciales += diferencia;
                if let Err(e) = self.app.articulos.actualizar(id, datos) {
                    self.omitir(format!("existencias del artículo {}", a.datos.codigo), &e);
                }
            }
        }
        Ok(())
    }

    fn informe(self, empresa: ResumenEmpresa) -> InformeImportacion {
        InformeImportacion {
            empresa,
            importados: self.recuentos,
            omitidos: self.omitidos,
            descuadres: self.descuadres,
            avisos: self.avisos,
        }
    }
}

const ORDEN_IMPORTACION: [TipoDocumento; 6] = [
    TipoDocumento::Presupuesto,
    TipoDocumento::PedidoProveedor,
    TipoDocumento::Albaran,
    TipoDocumento::Tique,
    TipoDocumento::Factura,
    TipoDocumento::Gasto,
];

fn orden_importacion(tipo: TipoDocumento) -> usize {
    ORDEN_IMPORTACION.iter().position(|t| *t == tipo).unwrap_or(usize::MAX)
}

fn plural(tipo: TipoDocumento) -> &'static str {
    match tipo {
        TipoDocumento::Presupuesto => "presupuestos",
        TipoDocumento::Albaran => "albaranes",
        TipoDocumento::Factura => "facturas",
        TipoDocumento::Tique => "tiques",
        TipoDocumento::Gasto => "gastos",
        TipoDocumento::PedidoProveedor => "pedidos a proveedor",
    }
}

/// Plazos de un documento sin vencimientos en FactuCont: un plazo cobrado por lo ya cobrado y otro
/// pendiente por lo que indica la cabecera (`PENDIENTE`), ambos a la fecha del documento.
fn plazos_historicos(total: Decimal, fecha: NaiveDate, pendiente: Decimal) -> Vec<Plazo> {
    let plazo = |numero, importe, pagado| Plazo { numero, vencimiento: fecha, importe, pagado };
    if pendiente.is_zero() || total.is_zero() {
        vec![plazo(1, total, true)]
    } else if pendiente.abs() >= total.abs() {
        vec![plazo(1, total, false)]
    } else {
        vec![plazo(1, total - pendiente, true), plazo(2, pendiente, false)]
    }
}

/// Compara las bases y la retención de FactuCont con las calculadas por Factora.
fn descuadres(documento: &str, doc: &DocumentoFactuCont, totales: &Totales) -> Vec<Descuadre> {
    let mut tipos: Vec<Decimal> = doc.bases.iter().filter(|b| !b.base.is_zero()).map(|b| b.iva).collect();
    tipos.extend(totales.grupos.iter().filter(|g| !g.base.is_zero()).map(|g| g.iva));
    tipos.sort();
    tipos.dedup();
    let mut resultado = Vec::new();
    for iva in tipos {
        let factucont: Decimal = doc.bases.iter().filter(|b| b.iva == iva).map(|b| b.base).sum();
        let factora: Decimal = totales.grupos.iter().filter(|g| g.iva == iva).map(|g| g.base).sum();
        if factucont != factora {
            resultado.push(Descuadre { documento: documento.into(), concepto: format!("base al {} %", iva.normalize()), factucont, factora });
        }
    }
    if doc.retenido != totales.retencion {
        resultado.push(Descuadre { documento: documento.into(), concepto: "retención".into(), factucont: doc.retenido, factora: totales.retencion });
    }
    resultado
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use factora_core::calculo::Condiciones;
    use factora_core::documento::{Linea, Tercero};
    use rust_decimal_macros::dec;

    use super::*;
    use crate::error::ErrorRepositorio;
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{AlmacenEmpresas, RelojFijo, RepositorioEmpresa};

    #[derive(Default)]
    struct AlmacenEnMemoria(Mutex<BTreeMap<String, Arc<RepositoriosEnMemoria>>>);

    impl AlmacenEmpresas for AlmacenEnMemoria {
        fn listar(&self) -> Result<Vec<ResumenEmpresa>, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().values().filter_map(|r| r.obtener_empresa().unwrap()).map(|e| e.resumen()).collect())
        }
        fn existe(&self, codigo: &str) -> Result<bool, ErrorRepositorio> {
            Ok(self.0.lock().unwrap().contains_key(codigo))
        }
        fn crear(&self, datos: &DatosEmpresa) -> Result<Aplicacion, ErrorRepositorio> {
            let repos = Arc::new(RepositoriosEnMemoria::default());
            repos.guardar_empresa(datos)?;
            self.0.lock().unwrap().insert(datos.codigo.clone(), repos.clone());
            Ok(Aplicacion::new(repos))
        }
        fn abrir(&self, codigo: &str) -> Result<Aplicacion, ErrorRepositorio> {
            Ok(Aplicacion::new(self.0.lock().unwrap()[codigo].clone()))
        }
    }

    /// Lector falso que devuelve datos ya traducidos.
    struct LectorFijo(DatosFactuCont);

    impl LectorFactuCont for LectorFijo {
        fn analizar(&self, carpeta: &Path) -> Result<AnalisisFactuCont, ErrorApp> {
            Ok(AnalisisFactuCont {
                carpeta: carpeta.display().to_string(),
                empresas: vec![EmpresaFactuCont { codigo: "00001".into(), nombre: "ACME".into(), ..Default::default() }],
                avisos: vec![],
            })
        }
        fn leer(&self, _carpeta: &Path, empresa: &str) -> Result<DatosFactuCont, ErrorApp> {
            if empresa == "00001" { Ok(self.0.clone()) } else { Err(ErrorApp::NoEncontrado { entidad: "empresa", id: 2 }) }
        }
    }

    fn fecha(d: u32, m: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn linea(codigo: &str, cantidad: Decimal, precio: Decimal, iva: Decimal) -> Linea {
        Linea { codigo: codigo.into(), descripcion: format!("Artículo {codigo}"), cantidad, precio, iva, ..Default::default() }
    }

    fn documento(tipo: TipoDocumento, numero: u32, lineas: Vec<Linea>, bases: &[(Decimal, Decimal)]) -> DocumentoFactuCont {
        let mut datos = DatosDocumento::nuevo(tipo, fecha(20, 10));
        datos.tercero = Tercero { nombre: "CLIENTE 1".into(), nif: "75546719-e".into(), ..Default::default() };
        datos.lineas = lineas;
        DocumentoFactuCont {
            clave: ClaveDocumento { tipo, serie: String::new(), ejercicio: 2026, numero },
            datos,
            agente: String::new(),
            bases: bases.iter().map(|&(iva, base)| BaseFactuCont { iva, base }).collect(),
            retenido: Decimal::ZERO,
            pendiente: Decimal::ZERO,
            convertido: false,
            origenes: vec![],
        }
    }

    fn datos() -> DatosFactuCont {
        let albaran = DocumentoFactuCont {
            convertido: true,
            ..documento(TipoDocumento::Albaran, 1, vec![linea("ART1", dec!(10), dec!(10), dec!(21))], &[(dec!(21), dec!(100))])
        };
        let mut factura = documento(
            TipoDocumento::Factura,
            8,
            vec![Linea::comentario("===== albarán nº 2600001 de 20/10/2026 ====="), linea("ART1", dec!(10), dec!(10), dec!(21))],
            &[(dec!(21), dec!(100))],
        );
        factura.origenes = vec![albaran.clave.clone()];
        factura.pendiente = dec!(21);
        // Descuadre deliberado: FactuCont dice 28,68 donde Factora calcula 28,69.
        let descuadrada =
            documento(TipoDocumento::Factura, 2, vec![linea("X", dec!(3), dec!(10.333), dec!(21)), linea("Y", dec!(1), dec!(-2.31), dec!(21))], &[(dec!(21), dec!(28.68))]);
        let mut gasto = documento(TipoDocumento::Gasto, 1, vec![linea("ART1", dec!(5), dec!(2), dec!(21))], &[(dec!(21), dec!(10))]);
        gasto.datos.tercero = Tercero { nombre: "Suministros Sur SL".into(), ..Default::default() };
        gasto.datos.plazos = vec![Plazo { numero: 1, vencimiento: fecha(20, 11), importe: dec!(12.10), pagado: true }];
        let mut repetido = documento(TipoDocumento::Gasto, 1, vec![linea("Z", dec!(1), dec!(1), dec!(21))], &[]);
        repetido.datos.tercero.nombre = "Otro".into();
        let mut sin_nif = documento(TipoDocumento::Presupuesto, 1, vec![linea("Z", dec!(1), dec!(1), dec!(21))], &[(dec!(21), dec!(1))]);
        sin_nif.datos.tercero = Tercero { nombre: "Desconocido".into(), ..Default::default() };
        DatosFactuCont {
            empresa: DatosEmpresa {
                codigo: "00001".into(),
                nombre: "ACME".into(),
                nif: "12345671F".into(),
                iban: "ES00 0000".into(),
                ..Default::default()
            },
            configuracion: Some(Configuracion { resumir_articulos: true, ..Default::default() }),
            formas_pago: ["Contado", "contado ", "15 días"].map(|n| FormaPago { nombre: n.into(), vencimientos: vec![] }).to_vec(),
            familias: vec!["Tornillería".into()],
            rutas: vec!["Norte".into()],
            agentes: vec![DatosAgente { codigo: "001".into(), nombre: "Ana".into(), comision: dec!(5), ..Default::default() }],
            clientes: vec![
                ClienteFactuCont {
                    datos: DatosCliente { codigo: "000001".into(), nombre: "Cliente 1".into(), nif: "75546719E".into(), email: "sin-arroba".into(), ..Default::default() },
                    agente: "001".into(),
                },
                ClienteFactuCont { datos: DatosCliente { codigo: "000002".into(), ..Default::default() }, agente: String::new() },
            ],
            proveedores: vec![DatosProveedor { codigo: "000001".into(), nombre: "Suministros".into(), nombre_fiscal: "Suministros Sur SL".into(), ..Default::default() }],
            articulos: vec![ArticuloFactuCont {
                datos: DatosArticulo { codigo: "ART1".into(), descripcion: "Tornillo".into(), ..Default::default() },
                proveedor: "SUMINISTROS".into(),
                existencias: dec!(90),
            }],
            documentos: vec![factura, gasto, albaran, descuadrada, repetido, sin_nif],
            omitidos: vec![Omision { elemento: "factura ?".into(), motivo: "número ilegible".into() }],
            avisos: vec!["aviso del lector".into()],
        }
    }

    fn servicio() -> ServicioImportacion {
        let gestor = GestorEmpresas::new(Arc::new(AlmacenEnMemoria::default()));
        ServicioImportacion::new(gestor, Arc::new(LectorFijo(datos()))).con_reloj(Arc::new(RelojFijo(fecha(1, 1))))
    }

    fn recuento(informe: &InformeImportacion, elemento: &str) -> usize {
        informe.importados.iter().find(|r| r.elemento == elemento).map_or(usize::MAX, |r| r.importados)
    }

    #[test]
    fn importa_una_empresa_completa_en_una_empresa_nueva() {
        let s = servicio();
        assert_eq!(s.analizar(" /fc5 ").unwrap().empresas.len(), 1);
        assert!(matches!(s.analizar(" "), Err(ErrorApp::Validacion { .. })));

        let Importacion { app, informe } = s.importar("/fc5", "00001", None).unwrap();
        let empresa = app.empresa.obtener().unwrap();
        assert_eq!((empresa.codigo.as_str(), empresa.ejercicio, empresa.iban.as_str()), ("00001", 2026, ""));
        assert!(informe.avisos.iter().any(|a| a.starts_with("Empresa: se descarta iban")));
        assert!(informe.avisos.contains(&"aviso del lector".to_string()));
        assert!(app.configuracion.obtener().unwrap().resumir_articulos);
        assert_eq!(recuento(&informe, "formas de pago nuevas"), 2, "sin repetir «Contado»");
        assert_eq!(app.listas.obtener(Lista::Familias).unwrap(), ["Tornillería"]);

        // Maestros: el cliente con correo no válido entra sin él (anotado) y el que no tiene nombre se omite.
        assert_eq!((recuento(&informe, "agentes"), recuento(&informe, "clientes"), recuento(&informe, "proveedores")), (1, 1, 1));
        let cliente = &app.clientes.listar("").unwrap()[0];
        assert_eq!(cliente.datos.agente_id, Some(app.agentes.listar("").unwrap()[0].id));
        assert!(cliente.datos.notas.contains("sin-arroba"));
        assert!(informe.omitidos.iter().any(|o| o.elemento.starts_with("cliente 000002")));
        assert!(informe.omitidos.iter().any(|o| o.elemento == "factura ?"));
        let articulo = &app.articulos.listar(&Default::default()).unwrap()[0];
        assert_eq!(articulo.datos.proveedor_id, Some(app.proveedores.listar("").unwrap()[0].id), "proveedor por nombre");

        // Documentos: enlazados por NIF o nombre fiscal, la factura con su albarán de origen.
        assert_eq!(recuento(&informe, "facturas"), 2);
        assert_eq!(recuento(&informe, "albaranes"), 1);
        assert_eq!(recuento(&informe, "gastos"), 1);
        assert!(informe.omitidos.iter().any(|o| o.elemento == "gasto 2600001" && o.motivo == "número repetido"));
        let facturas = app.documentos.listar(&factora_core::documento::FiltroDocumentos::de(TipoDocumento::Factura)).unwrap();
        let f8 = facturas.iter().find(|f| f.numero == Some(8)).unwrap();
        assert_eq!((f8.tercero_id, f8.pendiente), (Some(cliente.id), dec!(21)));
        let f8 = app.documentos.obtener(f8.id).unwrap();
        assert_eq!(f8.datos.plazos.len(), 2, "cobrado en parte según PENDIENTE");
        let albaran = app.documentos.obtener(f8.origenes[0]).unwrap();
        assert_eq!(albaran.destino, Some(f8.id));
        let gasto = &app.documentos.listar(&factora_core::documento::FiltroDocumentos::de(TipoDocumento::Gasto)).unwrap()[0];
        assert!(gasto.tercero_id.is_some() && gasto.pendiente.is_zero());
        assert!(informe.avisos.iter().any(|a| a.starts_with("Documentos sin cliente o proveedor enlazado") && a.ends_with(": 1")), "{:?}", informe.avisos);
        assert!(app.verifactu.registros(None, None).unwrap().is_empty());

        // El descuadre se informa y no se corrige.
        assert_eq!(
            informe.descuadres,
            [Descuadre { documento: "factura 2600002".into(), concepto: "base al 21 %".into(), factucont: dec!(28.68), factora: dec!(28.69) }]
        );

        // Existencias: 90 en FactuCont tras el albarán (−10) y el gasto (+5): iniciales = 95.
        let articulo = app.articulos.obtener(articulo.id).unwrap();
        assert_eq!((articulo.existencias, articulo.datos.existencias_iniciales), (dec!(90), dec!(95)));
    }

    #[test]
    fn codigo_de_destino_y_errores() {
        let s = servicio();
        assert_eq!(s.importar("/fc5", "00001", None).unwrap().informe.empresa.codigo, "00001");
        assert_eq!(s.importar("/fc5", "00001", None).unwrap().informe.empresa.codigo, "00002", "el código estaba ocupado");
        assert_eq!(s.importar("/fc5", "00001", Some("00009")).unwrap().informe.empresa.codigo, "00009");
        assert!(matches!(s.importar("/fc5", "00001", Some("00009")), Err(ErrorApp::Duplicado { .. })));
        assert!(matches!(s.importar("/fc5", "00002", None), Err(ErrorApp::NoEncontrado { .. })));
    }

    #[test]
    fn descuadres_de_bases_y_retencion() {
        let doc = DocumentoFactuCont { retenido: dec!(11.71), ..documento(TipoDocumento::Factura, 1, vec![], &[(dec!(21), dec!(27.26)), (dec!(10), dec!(28.49))]) };
        let datos = DatosDocumento {
            lineas: vec![linea("A", dec!(1), dec!(27.26), dec!(21)), linea("B", dec!(1), dec!(28.50), dec!(10))],
            condiciones: Condiciones { retencion: dec!(21), ..Default::default() },
            ..doc.datos.clone()
        };
        let totales = factora_core::calculo::calcular(&datos.lineas_calculo(), &datos.condiciones, &factora_core::calculo::RecargoVigente);
        let d = descuadres("factura 1", &doc, &totales);
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!((d[0].concepto.as_str(), d[0].factucont, d[0].factora), ("base al 10 %", dec!(28.49), dec!(28.50)));
    }

    #[test]
    fn plazos_segun_el_pendiente() {
        let f = fecha(20, 10);
        let pagado = plazos_historicos(dec!(121), f, Decimal::ZERO);
        assert_eq!((pagado.len(), pagado[0].pagado), (1, true));
        assert!(!plazos_historicos(dec!(121), f, dec!(121))[0].pagado);
        let parte = plazos_historicos(dec!(121), f, dec!(21));
        assert_eq!(parte.iter().map(|p| (p.importe, p.pagado)).collect::<Vec<_>>(), [(dec!(100), true), (dec!(21), false)]);
    }

    #[test]
    fn claves_de_busqueda() {
        assert_eq!(clave(" 75.546.719-e "), "75546719E");
        let mut i = Indice::default();
        i.anotar(3, "B-12345674", &["Ferretería Núñez", ""]);
        assert_eq!(i.buscar("b12345674", ""), Some(3));
        assert_eq!(i.buscar("", "FERRETERÍA NÚÑEZ"), Some(3));
        assert_eq!(i.buscar("X", "Otra"), None);
        assert_eq!(ClaveDocumento { tipo: TipoDocumento::Factura, serie: "B".into(), ejercicio: 2026, numero: 1 }.texto(), "factura B/2600001");
    }
}
