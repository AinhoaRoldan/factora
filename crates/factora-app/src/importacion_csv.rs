//! Caso de uso: importar clientes, proveedores, artículos o formas de pago de un fichero CSV en la
//! empresa abierta. Primero se analiza (vista previa: columnas reconocidas, qué pasará con cada
//! fila y por qué se rechaza) y luego se importa con las mismas opciones. Los registros que ya
//! existen (mismo código; mismo nombre en las formas de pago) se actualizan o se saltan, según se
//! pida. Cada alta o cambio pasa por el caso de uso del maestro, con sus validaciones.

use std::collections::HashMap;

use factora_core::articulo::DatosArticulo;
use factora_core::cliente::DatosCliente;
use factora_core::importacion_csv::{self as csv, CampoCsv, Codificacion, DestinoCsv};
use factora_core::listas::validar_forma_pago;
use factora_core::plazos::FormaPago;
use factora_core::proveedor::{DatosProveedor, Proveedor};
use factora_core::validacion::ErrorCampo;
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::{ServicioArticulos, ServicioClientes, ServicioEmpresa, ServicioFormasPago, ServicioProveedores};

/// Filas de la vista previa (el resumen y las rechazadas cuentan todas).
pub const FILAS_VISTA_PREVIA: usize = 200;

/// Qué hacer con los registros que ya existen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Existentes {
    /// Se dejan como están.
    #[default]
    Saltar,
    /// Se cambian los campos que trae el fichero (los demás se conservan).
    Actualizar,
}

/// Cómo leer el fichero. Lo que no se indica se deduce.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct OpcionesCsv {
    pub destino: DestinoCsv,
    /// `;`, `,` o tabulador; sin indicar, el que más aparece en la cabecera.
    #[serde(default)]
    pub separador: Option<char>,
    /// Sin indicar: UTF-8 si el fichero lo es, si no Windows-1252.
    #[serde(default)]
    pub codificacion: Option<Codificacion>,
    /// Campo de Factora de cada columna, en orden (vacío = no se importa). Sin indicar, se
    /// reconocen por el nombre de la cabecera.
    #[serde(default)]
    pub columnas: Option<Vec<String>>,
    #[serde(default)]
    pub existentes: Existentes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum AccionFila {
    Nueva,
    Actualiza,
    /// Ya existe y se ha pedido saltar los existentes.
    Salta,
    /// No pasa la validación (ver el motivo).
    Rechazada,
}

/// Una fila del fichero y lo que se hace (o se haría) con ella.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FilaCsv {
    /// Línea del fichero (la cabecera es la 1).
    pub linea: usize,
    pub valores: Vec<String>,
    pub accion: AccionFila,
    /// Código (o nombre) del registro; vacío si se asignará solo.
    pub clave: String,
    /// Por qué se rechaza, o un aviso.
    pub motivo: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenCsv {
    pub filas: usize,
    pub nuevas: usize,
    pub actualizadas: usize,
    pub saltadas: usize,
    pub rechazadas: usize,
}

/// Análisis del fichero antes de importar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct VistaPreviaCsv {
    pub destino: DestinoCsv,
    pub codificacion: Codificacion,
    pub separador: char,
    pub cabeceras: Vec<String>,
    /// Campo asignado a cada columna (vacío = no se importa).
    pub columnas: Vec<String>,
    /// Campos a los que puede ir una columna.
    pub campos: Vec<CampoCsv>,
    /// Las primeras filas, con lo que se hará con cada una.
    pub filas: Vec<FilaCsv>,
    /// Todas las filas rechazadas.
    pub rechazadas: Vec<FilaCsv>,
    pub resumen: ResumenCsv,
    pub avisos: Vec<String>,
}

/// Resultado de una importación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeCsv {
    pub destino: DestinoCsv,
    pub resumen: ResumenCsv,
    pub rechazadas: Vec<FilaCsv>,
    /// Filas que entraron con algún aviso (p. ej. un proveedor que no existe).
    pub avisos: Vec<FilaCsv>,
}

fn validacion(campo: &'static str, mensaje: impl Into<String>) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![ErrorCampo { campo, mensaje: mensaje.into() }] }
}

/// Clave de búsqueda de un código o nombre: sin espacios de los lados y en mayúsculas.
fn clave(texto: &str) -> String {
    texto.trim().to_uppercase()
}

/// Lo que cada maestro aporta a la importación (estrategia por destino).
trait Maestro {
    type Datos: Clone;
    /// Registros existentes por clave: (id, datos).
    fn existentes(&self) -> Result<HashMap<String, (i64, Self::Datos)>, ErrorApp>;
    fn nuevo(&self) -> Self::Datos;
    /// Aplica los valores de la fila; puede devolver un aviso que no impide importarla.
    fn aplicar(&self, base: Self::Datos, registro: &HashMap<String, String>) -> Result<(Self::Datos, String), String>;
    fn clave(&self, datos: &Self::Datos) -> String;
    /// Validación sin guardar (vista previa).
    fn validar(&self, datos: &Self::Datos) -> Result<(), ErrorApp>;
    fn guardar(&self, id: Option<i64>, datos: Self::Datos) -> Result<(), ErrorApp>;
}

struct Clientes<'a>(&'a ServicioClientes);
struct Proveedores<'a>(&'a ServicioProveedores);
struct FormasPago<'a>(&'a ServicioFormasPago);
struct Articulos<'a> {
    articulos: &'a ServicioArticulos,
    empresa: &'a ServicioEmpresa,
    proveedores: Vec<Proveedor>,
}

/// En la vista previa los registros nuevos sin código se validan con uno provisional.
fn con_codigo<T: Clone>(datos: &T, codigo: &str, poner: impl Fn(&mut T)) -> T {
    let mut d = datos.clone();
    if codigo.trim().is_empty() {
        poner(&mut d);
    }
    d
}

impl Maestro for Clientes<'_> {
    type Datos = DatosCliente;
    fn existentes(&self) -> Result<HashMap<String, (i64, DatosCliente)>, ErrorApp> {
        Ok(self.0.listar("")?.into_iter().map(|c| (clave(&c.datos.codigo), (c.id, c.datos))).collect())
    }
    fn nuevo(&self) -> DatosCliente {
        DatosCliente::default()
    }
    fn aplicar(&self, base: DatosCliente, registro: &HashMap<String, String>) -> Result<(DatosCliente, String), String> {
        csv::cliente(base, registro).map(|d| (d, String::new()))
    }
    fn clave(&self, datos: &DatosCliente) -> String {
        datos.codigo.clone()
    }
    fn validar(&self, datos: &DatosCliente) -> Result<(), ErrorApp> {
        con_codigo(datos, &datos.codigo, |d| d.codigo = "000000".into()).validar()?;
        Ok(())
    }
    fn guardar(&self, id: Option<i64>, datos: DatosCliente) -> Result<(), ErrorApp> {
        match id {
            Some(id) => self.0.actualizar(id, datos).map(drop),
            None => self.0.crear(datos).map(drop),
        }
    }
}

impl Maestro for Proveedores<'_> {
    type Datos = DatosProveedor;
    fn existentes(&self) -> Result<HashMap<String, (i64, DatosProveedor)>, ErrorApp> {
        Ok(self.0.listar("")?.into_iter().map(|p| (clave(&p.datos.codigo), (p.id, p.datos))).collect())
    }
    fn nuevo(&self) -> DatosProveedor {
        DatosProveedor::default()
    }
    fn aplicar(&self, base: DatosProveedor, registro: &HashMap<String, String>) -> Result<(DatosProveedor, String), String> {
        csv::proveedor(base, registro).map(|d| (d, String::new()))
    }
    fn clave(&self, datos: &DatosProveedor) -> String {
        datos.codigo.clone()
    }
    fn validar(&self, datos: &DatosProveedor) -> Result<(), ErrorApp> {
        con_codigo(datos, &datos.codigo, |d| d.codigo = "000000".into()).validar()?;
        Ok(())
    }
    fn guardar(&self, id: Option<i64>, datos: DatosProveedor) -> Result<(), ErrorApp> {
        match id {
            Some(id) => self.0.actualizar(id, datos).map(drop),
            None => self.0.crear(datos).map(drop),
        }
    }
}

impl Maestro for Articulos<'_> {
    type Datos = DatosArticulo;
    fn existentes(&self) -> Result<HashMap<String, (i64, DatosArticulo)>, ErrorApp> {
        Ok(self.articulos.listar(&Default::default())?.into_iter().map(|a| (clave(&a.datos.codigo), (a.id, a.datos))).collect())
    }
    fn nuevo(&self) -> DatosArticulo {
        DatosArticulo::default()
    }
    /// El proveedor se busca por código y, si no, por nombre comercial o fiscal.
    fn aplicar(&self, base: DatosArticulo, registro: &HashMap<String, String>) -> Result<(DatosArticulo, String), String> {
        let (mut datos, proveedor) = csv::articulo(base, registro)?;
        let mut aviso = String::new();
        if let Some(nombre) = proveedor {
            let buscado = csv::normalizar(&nombre);
            let encontrado = self.proveedores.iter().find(|p| clave(&p.datos.codigo) == clave(&nombre)).or_else(|| {
                self.proveedores.iter().find(|p| csv::normalizar(&p.datos.nombre) == buscado || csv::normalizar(&p.datos.nombre_fiscal) == buscado)
            });
            match encontrado {
                Some(p) => datos.proveedor_id = Some(p.id),
                None => {
                    let nota = format!("Proveedor: {nombre}");
                    if !datos.notas.contains(&nota) {
                        datos.notas = if datos.notas.is_empty() { nota } else { format!("{}\n{nota}", datos.notas) };
                    }
                    aviso = format!("el proveedor «{nombre}» no existe: se anota en las notas");
                }
            }
        }
        Ok((datos, aviso))
    }
    fn clave(&self, datos: &DatosArticulo) -> String {
        datos.codigo.clone()
    }
    fn validar(&self, datos: &DatosArticulo) -> Result<(), ErrorApp> {
        let tipos = self.empresa.obtener()?.tipos_iva;
        datos.clone().validar(&tipos)?;
        Ok(())
    }
    fn guardar(&self, id: Option<i64>, datos: DatosArticulo) -> Result<(), ErrorApp> {
        match id {
            Some(id) => self.articulos.actualizar(id, datos).map(drop),
            None => self.articulos.crear(datos).map(drop),
        }
    }
}

impl Maestro for FormasPago<'_> {
    type Datos = FormaPago;
    fn existentes(&self) -> Result<HashMap<String, (i64, FormaPago)>, ErrorApp> {
        Ok(self.0.listar()?.into_iter().map(|f| (clave(&f.forma.nombre), (f.id, f.forma))).collect())
    }
    fn nuevo(&self) -> FormaPago {
        FormaPago { nombre: String::new(), vencimientos: Vec::new() }
    }
    fn aplicar(&self, base: FormaPago, registro: &HashMap<String, String>) -> Result<(FormaPago, String), String> {
        csv::forma_pago(base, registro).map(|d| (d, String::new()))
    }
    fn clave(&self, datos: &FormaPago) -> String {
        datos.nombre.clone()
    }
    fn validar(&self, datos: &FormaPago) -> Result<(), ErrorApp> {
        validar_forma_pago(datos.clone())?;
        Ok(())
    }
    fn guardar(&self, id: Option<i64>, datos: FormaPago) -> Result<(), ErrorApp> {
        match id {
            Some(id) => self.0.actualizar(id, datos).map(drop),
            None => self.0.crear(datos).map(drop),
        }
    }
}

/// Texto de un error para el informe, con los nombres visibles de los campos.
fn motivo(error: &ErrorApp, campos: &[CampoCsv]) -> String {
    match error {
        ErrorApp::Validacion { errores } => errores
            .iter()
            .map(|e| {
                let nombre = campos.iter().find(|c| c.campo == e.campo).map_or(e.campo, |c| c.nombre.as_str());
                format!("{nombre}: {}", e.mensaje)
            })
            .collect::<Vec<_>>()
            .join("; "),
        otro => otro.to_string(),
    }
}

/// Fichero ya leído y las columnas que se usan.
struct Lectura {
    codificacion: Codificacion,
    separador: char,
    cabeceras: Vec<String>,
    columnas: Vec<String>,
    filas: Vec<Vec<String>>,
}

#[derive(Clone)]
pub struct ServicioImportacionCsv {
    clientes: ServicioClientes,
    proveedores: ServicioProveedores,
    articulos: ServicioArticulos,
    formas_pago: ServicioFormasPago,
    empresa: ServicioEmpresa,
}

impl ServicioImportacionCsv {
    pub fn new(
        clientes: ServicioClientes,
        proveedores: ServicioProveedores,
        articulos: ServicioArticulos,
        formas_pago: ServicioFormasPago,
        empresa: ServicioEmpresa,
    ) -> Self {
        Self { clientes, proveedores, articulos, formas_pago, empresa }
    }

    /// Campos a los que puede ir una columna en cada destino.
    pub fn campos(&self, destino: DestinoCsv) -> Vec<CampoCsv> {
        csv::campos(destino)
    }

    /// Lee el fichero y dice qué se haría con cada fila, sin guardar nada.
    pub fn analizar(&self, contenido: &[u8], opciones: &OpcionesCsv) -> Result<VistaPreviaCsv, ErrorApp> {
        let lectura = leer(contenido, opciones)?;
        let filas = self.procesar(&lectura, opciones, false)?;
        let campos = csv::campos(opciones.destino);
        let mut avisos: Vec<String> = campos
            .iter()
            .filter(|c| c.obligatorio && !lectura.columnas.contains(&c.campo))
            .map(|c| format!("Ninguna columna va a «{}»: las filas nuevas se rechazarán", c.nombre))
            .collect();
        if lectura.columnas.iter().all(String::is_empty) {
            avisos.insert(0, "No se ha reconocido ninguna columna: asígnalas a mano".into());
        }
        Ok(VistaPreviaCsv {
            destino: opciones.destino,
            codificacion: lectura.codificacion,
            separador: lectura.separador,
            resumen: resumen(&filas),
            rechazadas: filas.iter().filter(|f| f.accion == AccionFila::Rechazada).cloned().collect(),
            filas: filas.into_iter().take(FILAS_VISTA_PREVIA).collect(),
            cabeceras: lectura.cabeceras,
            columnas: lectura.columnas,
            campos,
            avisos,
        })
    }

    /// Importa el fichero con las mismas opciones del análisis.
    pub fn importar(&self, contenido: &[u8], opciones: &OpcionesCsv) -> Result<InformeCsv, ErrorApp> {
        let lectura = leer(contenido, opciones)?;
        let filas = self.procesar(&lectura, opciones, true)?;
        Ok(InformeCsv {
            destino: opciones.destino,
            resumen: resumen(&filas),
            avisos: filas.iter().filter(|f| f.accion != AccionFila::Rechazada && !f.motivo.is_empty()).cloned().collect(),
            rechazadas: filas.into_iter().filter(|f| f.accion == AccionFila::Rechazada).collect(),
        })
    }

    fn procesar(&self, lectura: &Lectura, opciones: &OpcionesCsv, guardar: bool) -> Result<Vec<FilaCsv>, ErrorApp> {
        match opciones.destino {
            DestinoCsv::Clientes => procesar(&Clientes(&self.clientes), lectura, opciones, guardar),
            DestinoCsv::Proveedores => procesar(&Proveedores(&self.proveedores), lectura, opciones, guardar),
            DestinoCsv::FormasPago => procesar(&FormasPago(&self.formas_pago), lectura, opciones, guardar),
            DestinoCsv::Articulos => {
                let maestro =
                    Articulos { articulos: &self.articulos, empresa: &self.empresa, proveedores: self.proveedores.listar("")? };
                procesar(&maestro, lectura, opciones, guardar)
            }
        }
    }
}

fn leer(contenido: &[u8], opciones: &OpcionesCsv) -> Result<Lectura, ErrorApp> {
    let (texto, codificacion) = csv::decodificar(contenido, opciones.codificacion);
    let separador = opciones.separador.unwrap_or_else(|| csv::detectar_separador(&texto));
    if !matches!(separador, ';' | ',' | '\t' | '|') {
        return Err(validacion("separador", "el separador debe ser ;, coma, tabulador o |"));
    }
    let mut filas = csv::leer(&texto, separador);
    if filas.is_empty() {
        return Err(validacion("fichero", "el fichero está vacío"));
    }
    let cabeceras: Vec<String> = filas.remove(0).into_iter().map(|c| c.trim().to_string()).collect();
    let columnas = match &opciones.columnas {
        Some(columnas) => {
            csv::comprobar_mapeo(opciones.destino, columnas).map_err(|e| validacion("columnas", e))?;
            let mut columnas: Vec<String> = columnas.iter().map(|c| c.trim().to_string()).collect();
            columnas.resize(cabeceras.len(), String::new());
            columnas
        }
        None => csv::mapeo_automatico(opciones.destino, &cabeceras),
    };
    Ok(Lectura { codificacion, separador, cabeceras, columnas, filas })
}

fn resumen(filas: &[FilaCsv]) -> ResumenCsv {
    let cuenta = |a: AccionFila| filas.iter().filter(|f| f.accion == a).count();
    ResumenCsv {
        filas: filas.len(),
        nuevas: cuenta(AccionFila::Nueva),
        actualizadas: cuenta(AccionFila::Actualiza),
        saltadas: cuenta(AccionFila::Salta),
        rechazadas: cuenta(AccionFila::Rechazada),
    }
}

/// Qué pasa con cada fila (y, si `guardar`, lo hace). Una clave repetida en el fichero se
/// rechaza a partir de su segunda aparición.
fn procesar<M: Maestro>(maestro: &M, lectura: &Lectura, opciones: &OpcionesCsv, guardar: bool) -> Result<Vec<FilaCsv>, ErrorApp> {
    let campos = csv::campos(opciones.destino);
    let campo_clave = opciones.destino.campo_clave();
    let existentes = maestro.existentes()?;
    let mut vistas: HashMap<String, usize> = HashMap::new();
    let mut resultado = Vec::with_capacity(lectura.filas.len());
    for (i, valores) in lectura.filas.iter().enumerate() {
        let linea = i + 2;
        let registro = csv::registro(valores, &lectura.columnas);
        let clave_fila = registro.get(campo_clave).cloned().unwrap_or_default();
        let mut fila = FilaCsv { linea, valores: valores.clone(), accion: AccionFila::Rechazada, clave: clave_fila.clone(), motivo: String::new() };
        if !clave_fila.is_empty()
            && let Some(primera) = vistas.insert(clave(&clave_fila), linea)
        {
            vistas.insert(clave(&clave_fila), primera);
            fila.motivo = format!("{} repetido: ya está en la línea {primera}", if campo_clave == "nombre" { "nombre" } else { "código" });
            resultado.push(fila);
            continue;
        }
        let existente = (!clave_fila.is_empty()).then(|| existentes.get(&clave(&clave_fila))).flatten();
        if existente.is_some() && opciones.existentes == Existentes::Saltar {
            fila.accion = AccionFila::Salta;
            fila.motivo = "ya existe".into();
            resultado.push(fila);
            continue;
        }
        let base = existente.map_or_else(|| maestro.nuevo(), |(_, datos)| datos.clone());
        let (datos, aviso) = match maestro.aplicar(base, &registro) {
            Ok(r) => r,
            Err(e) => {
                fila.motivo = e;
                resultado.push(fila);
                continue;
            }
        };
        fila.clave = maestro.clave(&datos);
        let id = existente.map(|(id, _)| *id);
        let hecho = if guardar { maestro.guardar(id, datos) } else { maestro.validar(&datos) };
        match hecho {
            Ok(()) => {
                fila.accion = if id.is_some() { AccionFila::Actualiza } else { AccionFila::Nueva };
                fila.motivo = aviso;
            }
            Err(e) => fila.motivo = motivo(&e, &campos),
        }
        resultado.push(fila);
    }
    Ok(resultado)
}

#[cfg(test)]
mod tests {
    use factora_core::plazos::Vencimiento;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, RepositorioEmpresa};

    fn app() -> Aplicacion {
        let repos = std::sync::Arc::new(RepositoriosEnMemoria::default());
        let empresa = factora_core::empresa::DatosEmpresa { codigo: "00001".into(), nombre: "ACME".into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() };
        repos.guardar_empresa(&empresa).unwrap();
        Aplicacion::new(repos)
    }

    fn opciones(destino: DestinoCsv) -> OpcionesCsv {
        OpcionesCsv { destino, separador: None, codificacion: None, columnas: None, existentes: Existentes::Saltar }
    }

    const CLIENTES: &str = "Código;Nombre;CIF;Ciudad;Correo;Recargo\r\n\
        000001;Ana;75546719E;21240, Aroche (Huelva);ana@ejemplo.es;sí\r\n\
        ;Luis;;28001 Madrid;;no\r\n\
        000003;Malo;12345678A;;sin-arroba;quizá\r\n\
        000001;Repetida;;;;\r\n";

    #[test]
    fn vista_previa_sin_guardar_nada() {
        let app = app();
        let v = app.importacion_csv.analizar(CLIENTES.as_bytes(), &opciones(DestinoCsv::Clientes)).unwrap();
        assert_eq!((v.separador, v.codificacion), (';', Codificacion::Utf8));
        assert_eq!(v.columnas, ["codigo", "nombre", "nif", "cp_poblacion", "email", "recargo_equivalencia"]);
        assert_eq!(v.resumen, ResumenCsv { filas: 4, nuevas: 2, actualizadas: 0, saltadas: 0, rechazadas: 2 });
        assert_eq!(v.filas[1].clave, "", "el código se asignará al importar");
        let mala = &v.rechazadas[0];
        assert_eq!(mala.linea, 4);
        assert!(mala.motivo.contains("Recargo de equivalencia: «quizá»"), "{}", mala.motivo);
        assert!(v.rechazadas[1].motivo.contains("ya está en la línea 2"));
        assert!(app.clientes.listar("").unwrap().is_empty());
        assert!(v.avisos.is_empty(), "{:?}", v.avisos);
    }

    #[test]
    fn importa_y_luego_actualiza_o_salta_los_existentes() {
        let app = app();
        let informe = app.importacion_csv.importar(CLIENTES.as_bytes(), &opciones(DestinoCsv::Clientes)).unwrap();
        assert_eq!((informe.resumen.nuevas, informe.resumen.rechazadas), (2, 2));
        let clientes = app.clientes.listar("").unwrap();
        let ana = clientes.iter().find(|c| c.datos.nombre == "Ana").unwrap();
        assert_eq!((ana.datos.codigo_postal.as_str(), ana.datos.provincia.as_str(), ana.datos.recargo_equivalencia), ("21240", "Huelva", true));
        assert_eq!(clientes.iter().find(|c| c.datos.nombre == "Luis").unwrap().datos.codigo, "000002", "código automático");

        // Otra vez: por omisión se saltan; con «actualizar» cambian solo las columnas del fichero.
        let cambios = "Código;Teléfono\n000001;959000000\n000009;\n";
        let salta = app.importacion_csv.importar(cambios.as_bytes(), &opciones(DestinoCsv::Clientes)).unwrap();
        assert_eq!((salta.resumen.saltadas, salta.resumen.rechazadas), (1, 1), "el nuevo no tiene nombre");
        assert!(salta.rechazadas[0].motivo.contains("Nombre"), "{:?}", salta.rechazadas);
        let actualiza = OpcionesCsv { existentes: Existentes::Actualizar, ..opciones(DestinoCsv::Clientes) };
        let informe = app.importacion_csv.importar(cambios.as_bytes(), &actualiza).unwrap();
        assert_eq!(informe.resumen.actualizadas, 1);
        let ana = app.clientes.obtener(ana.id).unwrap();
        assert_eq!((ana.datos.telefono.as_str(), ana.datos.nombre.as_str(), ana.datos.email.as_str()), ("959000000", "Ana", "ana@ejemplo.es"));
    }

    #[test]
    fn articulos_con_proveedor_y_windows_1252() {
        let app = app();
        app.proveedores.crear(DatosProveedor { nombre: "Suministros Sur".into(), ..Default::default() }).unwrap();
        // Un CSV de FactuCont en Windows-1252 con coma decimal.
        let texto = "CODIGO,DESCRIPCIO,PROVEEDOR,COMPRA,MARGEN1,VENTA2,IVA,STOCK\r\n\
            T1,Tornillo,\"suministros sur\",\"5,00\",100,8,21,90\r\n\
            T2,Tuerca de cami\u{f3}n,Otro,1,,,10,\r\n\
            T3,Arandela,,1,,,7,\r\n";
        let bytes: Vec<u8> = texto.chars().map(|c| c as u8).collect();
        let o = opciones(DestinoCsv::Articulos);
        let v = app.importacion_csv.analizar(&bytes, &o).unwrap();
        assert_eq!((v.codificacion, v.separador), (Codificacion::Windows1252, ','));
        assert_eq!(v.resumen.rechazadas, 1, "{:?}", v.rechazadas);
        assert!(v.rechazadas[0].motivo.starts_with("IVA %"), "{}", v.rechazadas[0].motivo);
        let informe = app.importacion_csv.importar(&bytes, &o).unwrap();
        assert_eq!(informe.resumen.nuevas, 2);
        assert!(informe.avisos[0].motivo.contains("«Otro» no existe"));
        let t1 = app.articulos.obtener_por_codigo("T1").unwrap().unwrap();
        assert_eq!((t1.datos.tarifas[0].precio, t1.datos.tarifas[1].precio, t1.existencias), (dec!(10), dec!(8), dec!(90)));
        assert!(t1.datos.proveedor_id.is_some());
        let t2 = app.articulos.obtener_por_codigo("T2").unwrap().unwrap();
        assert_eq!((t2.datos.descripcion.as_str(), t2.datos.notas.as_str()), ("Tuerca de camión", "Proveedor: Otro"));
    }

    #[test]
    fn formas_de_pago_y_columnas_a_mano() {
        let app = app();
        app.formas_pago.crear(FormaPago::contado()).unwrap();
        let texto = "Descripción;Plazos;Otra\nGiro 15/45;15/45;x\ncontado;;x\n";
        let mut o = opciones(DestinoCsv::FormasPago);
        o.columnas = Some(vec!["nombre".into(), "vencimientos".into()]);
        o.existentes = Existentes::Actualizar;
        let informe = app.importacion_csv.importar(texto.as_bytes(), &o).unwrap();
        assert_eq!((informe.resumen.nuevas, informe.resumen.actualizadas), (1, 1), "«contado» ya existía");
        let giro = app.formas_pago.listar().unwrap().into_iter().find(|f| f.forma.nombre == "Giro 15/45").unwrap();
        assert_eq!(giro.forma.vencimientos, [Vencimiento::Dias(15), Vencimiento::Dias(45)]);
        o.columnas = Some(vec!["nombre".into(), "nombre".into()]);
        assert!(matches!(app.importacion_csv.analizar(texto.as_bytes(), &o), Err(ErrorApp::Validacion { .. })));
        assert!(matches!(app.importacion_csv.analizar(b"", &o), Err(ErrorApp::Validacion { .. })));
        let sin = app.importacion_csv.analizar("a;b\n1;2\n".as_bytes(), &opciones(DestinoCsv::Proveedores)).unwrap();
        assert!(sin.avisos[0].starts_with("No se ha reconocido ninguna columna"));
        assert!(sin.avisos.iter().any(|a| a.contains("«Nombre»")));
    }
}
