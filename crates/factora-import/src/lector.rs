//! Lectura de una instalación de FactuCont desde el disco.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use factora_app::{AnalisisFactuCont, DatosFactuCont, EmpresaFactuCont, ErrorApp, LectorFactuCont, Omision, TablaFactuCont};
use factora_core::documento::{Linea, TipoDocumento};
use factora_core::plazos::Plazo;
use factora_core::validacion::ErrorCampo;

use crate::dbf::Tabla;
use crate::ini::Ini;
use crate::traduccion::{self, TablaIva};
use crate::variantes::{self, Variantes};

/// Ficheros de cabecera de cada tipo de documento (sin el sufijo numérico).
const DOCUMENTOS: [(&str, TipoDocumento); 6] = [
    ("INGRESO", TipoDocumento::Factura),
    ("ALBARAN", TipoDocumento::Albaran),
    ("PRESUPU", TipoDocumento::Presupuesto),
    ("MOSTRAD", TipoDocumento::Tique),
    ("GASTOS", TipoDocumento::Gasto),
    ("PEDIDOS", TipoDocumento::PedidoProveedor),
];

/// Qué contiene cada fichero y si se importa.
const TABLAS: [(&str, &str, bool); 17] = [
    ("CLIENTE", "Clientes", true),
    ("PROVEEDO", "Proveedores", true),
    ("ARTICULO", "Artículos", true),
    ("AGENTE", "Agentes y vendedores", true),
    ("INGRESO", "Facturas", true),
    ("ALBARAN", "Albaranes", true),
    ("PRESUPU", "Presupuestos", true),
    ("MOSTRAD", "Ventas en mostrador", true),
    ("GASTOS", "Gastos", true),
    ("PEDIDOS", "Pedidos a proveedor", true),
    ("CONTENI", "Líneas de documentos", true),
    ("PLAZOS", "Plazos de cobro y pago", true),
    ("BIENES", "Bienes de inversión", false),
    ("BANCOS", "Movimientos bancarios", false),
    ("CORRESPO", "Correspondencia", false),
    ("TALLASYC", "Tallas y colores", true),
    ("TRAZABIL", "Lotes (trazabilidad)", true),
];

/// Adaptador del puerto [`LectorFactuCont`] sobre los ficheros de FactuCont.
#[derive(Debug, Clone, Copy, Default)]
pub struct LectorDbf;

impl LectorFactuCont for LectorDbf {
    fn analizar(&self, carpeta: &Path) -> Result<AnalisisFactuCont, ErrorApp> {
        let raiz = localizar(carpeta)?;
        let mut avisos = Vec::new();
        if buscar(&raiz, "FactuCont.ini").is_none() {
            avisos.push("No se encuentra FactuCont.ini: se usará la tabla de IVA por omisión (0, 4, 5, 10 y 21 %)".into());
        }
        let empresas = leer_empresas(&raiz)?
            .filas()
            .map(|fila| {
                let codigo = fila.texto("CODIGO");
                let mut empresa = EmpresaFactuCont {
                    nombre: fila.texto("NOMBRE"),
                    nif: fila.texto("CIF"),
                    con_clave: !fila.texto("CLAVE").is_empty(),
                    codigo: codigo.clone(),
                    ..Default::default()
                };
                match buscar_carpeta(&raiz, &codigo) {
                    Some(dir) => (empresa.tablas, empresa.avisos) = analizar_tablas(&dir),
                    None => empresa.avisos.push(format!("No existe la carpeta de datos {codigo}: la empresa no se ha usado")),
                }
                empresa
            })
            .collect();
        Ok(AnalisisFactuCont { carpeta: raiz.display().to_string(), empresas, avisos })
    }

    fn leer(&self, carpeta: &Path, codigo: &str) -> Result<DatosFactuCont, ErrorApp> {
        let raiz = localizar(carpeta)?;
        let empresas = leer_empresas(&raiz)?;
        let fila = empresas
            .filas()
            .find(|f| f.texto("CODIGO") == codigo.trim())
            .ok_or(ErrorApp::NoEncontrado { entidad: "empresa de FactuCont", id: codigo.trim().parse().unwrap_or_default() })?;
        let dir = buscar_carpeta(&raiz, codigo.trim())
            .ok_or_else(|| validacion(&format!("no existe la carpeta de datos {} de la empresa", codigo.trim())))?;

        let mut datos = DatosFactuCont::default();
        let tabla_iva = match buscar(&raiz, "FactuCont.ini").map(|r| std::fs::read(&r)) {
            Some(Ok(bytes)) => Some(TablaIva::desde_lista(&Ini::leer(&bytes).lista("General", "IVA y RE"))).filter(|t| !t.0.is_empty()),
            _ => None,
        };
        let tabla_iva = tabla_iva.unwrap_or_else(|| {
            datos.avisos.push("No se encuentra la tabla de impuestos en FactuCont.ini: se usa la de omisión".into());
            TablaIva::default()
        });
        datos.empresa = traduccion::empresa(&fila, &tabla_iva, &mut datos.avisos);

        let mut variantes = Variantes::default();
        let mut con_ini = false;
        match buscar(&dir, "Empresa.ini").map(|r| std::fs::read(&r)) {
            Some(Ok(bytes)) => {
                let ini = Ini::leer(&bytes);
                variantes = Variantes::desde_ini(&ini);
                con_ini = true;
                datos.configuracion = Some(traduccion::configuracion(&ini));
                datos.formas_pago = traduccion::formas_pago(&ini);
                datos.familias = ini.lista("Listas", "Familias");
                datos.rutas = ini.lista("Listas", "Rutas");
            }
            _ => datos.avisos.push("No se encuentra Empresa.ini: la configuración y las listas quedan por omisión".into()),
        }

        let ficheros = ficheros_dbf(&dir);
        let mut leer = |prefijo: &str| -> Vec<(String, Tabla)> {
            let mut tablas = Vec::new();
            for (nombre, ruta) in ficheros.iter().filter(|(n, _)| prefijo_de(n) == prefijo) {
                match leer_tabla(ruta) {
                    Ok(t) => tablas.push((nombre.clone(), t)),
                    Err(e) => datos.avisos.push(format!("No se puede leer {nombre}: {e}")),
                }
            }
            tablas
        };
        let agentes = leer("AGENTE");
        let clientes = leer("CLIENTE");
        let proveedores = leer("PROVEEDO");
        let articulos = leer("ARTICULO");
        let contenidos = leer("CONTENI");
        let plazos = leer("PLAZOS");
        let tallas = leer("TALLASYC");
        let lotes = leer("TRAZABIL");
        let cabeceras: Vec<_> = DOCUMENTOS.iter().map(|(prefijo, tipo)| (*tipo, leer(prefijo))).collect();

        datos.agentes = agentes.iter().flat_map(|(_, t)| t.filas().map(|f| traduccion::agente(&f))).collect();
        datos.clientes = clientes.iter().flat_map(|(_, t)| t.filas().map(|f| traduccion::cliente(&f))).collect();
        datos.proveedores = proveedores.iter().flat_map(|(_, t)| t.filas().map(|f| traduccion::proveedor(&f))).collect();
        for fila in articulos.iter().flat_map(|(_, t)| t.filas()) {
            match traduccion::articulo(&fila, &tabla_iva) {
                Ok(a) => datos.articulos.push(a),
                Err(motivo) => datos.omitidos.push(Omision { elemento: format!("artículo {}", fila.texto("CODIGO")), motivo }),
            }
        }
        leer_documentos(&mut datos, &cabeceras, &contenidos, &plazos, &mut variantes);
        datos.combinaciones = tallas.iter().flat_map(|(_, t)| t.filas()).filter_map(|f| variantes::combinacion(&f, &mut variantes)).collect();
        datos.lotes = lotes.iter().flat_map(|(_, t)| t.filas()).filter_map(|f| variantes::lote(&f)).collect();
        if !datos.lotes.is_empty() {
            variantes.usar_trazabilidad();
        }
        if con_ini || variantes.en_uso() {
            datos.variantes = Some(variantes.configuracion());
        }
        datos.avisos.append(&mut variantes.avisos);

        for (nombre, descripcion, importa) in TABLAS {
            let registros: usize = ficheros
                .iter()
                .filter(|(n, _)| prefijo_de(n) == nombre)
                .filter_map(|(_, r)| leer_tabla(r).ok())
                .map(|t| t.filas().count())
                .sum();
            if !importa && registros > 0 {
                datos.avisos.push(format!("{descripcion}: {registros} registros que no se importan"));
            }
        }
        Ok(datos)
    }
}

/// Documentos de todos los juegos de ficheros (sufijo `1`, `2`…): cada cabecera con sus líneas
/// y plazos del mismo sufijo.
fn leer_documentos(
    datos: &mut DatosFactuCont,
    cabeceras: &[(TipoDocumento, Vec<(String, Tabla)>)],
    contenidos: &[(String, Tabla)],
    plazos: &[(String, Tabla)],
    variantes: &mut Variantes,
) {
    let sufijo = |nombre: &str| nombre.trim_start_matches(|c: char| !c.is_ascii_digit()).to_string();
    let mut lineas: HashMap<(String, String), Vec<(u32, Linea)>> = HashMap::new();
    for (nombre, tabla) in contenidos {
        for (referencia, orden, linea) in tabla.filas().filter_map(|f| traduccion::linea(&f, variantes)) {
            lineas.entry((sufijo(nombre), referencia)).or_default().push((orden, linea));
        }
    }
    let mut vencimientos: HashMap<(String, String), Vec<Plazo>> = HashMap::new();
    for (nombre, tabla) in plazos {
        for (referencia, plazo) in tabla.filas().filter_map(|f| traduccion::plazo(&f, None)) {
            vencimientos.entry((sufijo(nombre), referencia)).or_default().push(plazo);
        }
    }
    for (tipo, tablas) in cabeceras {
        for (nombre, tabla) in tablas {
            for fila in tabla.filas() {
                let clave = (sufijo(nombre), traduccion::referencia(*tipo, fila.crudo("NUMERO")));
                let mut suyas = lineas.remove(&clave).unwrap_or_default();
                suyas.sort_by_key(|(orden, _)| *orden);
                let mut sus_plazos = vencimientos.remove(&clave).unwrap_or_default();
                if let Some(fecha) = fila.fecha("FECHA") {
                    sus_plazos.iter_mut().filter(|p| p.vencimiento == NaiveDate::default()).for_each(|p| p.vencimiento = fecha);
                }
                match traduccion::documento(*tipo, &fila, suyas.into_iter().map(|(_, l)| l).collect(), sus_plazos) {
                    Ok((documento, avisos)) => {
                        datos.documentos.push(documento);
                        datos.avisos.extend(avisos);
                    }
                    Err(motivo) => datos
                        .omitidos
                        .push(Omision { elemento: format!("{} {}", tipo.nombre(), fila.texto("NUMERO")), motivo }),
                }
            }
        }
    }
    let huerfanas: usize = lineas.values().map(Vec::len).sum();
    if huerfanas > 0 {
        datos.avisos.push(format!("{huerfanas} líneas de CONTENI no pertenecen a ningún documento vigente y no se importan"));
    }
}

fn validacion(mensaje: &str) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![ErrorCampo { campo: "carpeta", mensaje: mensaje.into() }] }
}

/// Carpeta de FactuCont con `EMPRESA.dbf`: la indicada, su subcarpeta `FC5` (si se eligió
/// `C:\Binarema`) o la superior (si se eligió la carpeta de una empresa).
fn localizar(carpeta: &Path) -> Result<PathBuf, ErrorApp> {
    if !carpeta.is_dir() {
        return Err(validacion(&format!("la carpeta {} no existe", carpeta.display())));
    }
    let candidatas = [Some(carpeta.to_path_buf()), buscar_carpeta(carpeta, "FC5"), carpeta.parent().map(Path::to_path_buf)];
    candidatas.into_iter().flatten().find(|c| buscar(c, "EMPRESA.dbf").is_some()).ok_or_else(|| {
        validacion(&format!("{} no es una carpeta de datos de FactuCont: falta EMPRESA.dbf", carpeta.display()))
    })
}

fn leer_empresas(raiz: &Path) -> Result<Tabla, ErrorApp> {
    let ruta = buscar(raiz, "EMPRESA.dbf").ok_or_else(|| validacion("falta EMPRESA.dbf"))?;
    leer_tabla(&ruta).map_err(|e| ErrorApp::Almacenamiento { mensaje: format!("EMPRESA.dbf: {e}") })
}

fn leer_tabla(ruta: &Path) -> Result<Tabla, String> {
    let bytes = std::fs::read(ruta).map_err(|e| e.to_string())?;
    Tabla::leer(&bytes).map_err(|e| e.to_string())
}

/// Fichero de `dir` con ese nombre, sin distinguir mayúsculas (FactuCont viene de Windows).
fn buscar(dir: &Path, nombre: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(nombre) && e.path().is_file())
        .map(|e| e.path())
}

fn buscar_carpeta(dir: &Path, nombre: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(nombre) && e.path().is_dir())
        .map(|e| e.path())
}

/// Ficheros `.dbf` de la carpeta: (nombre sin extensión en mayúsculas, ruta), ordenados.
fn ficheros_dbf(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut ficheros: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dbf")))
        .filter_map(|p| Some((p.file_stem()?.to_string_lossy().to_uppercase(), p)))
        .collect();
    ficheros.sort();
    ficheros
}

/// `INGRESO1` → `INGRESO`.
fn prefijo_de(nombre: &str) -> &str {
    nombre.trim_end_matches(|c: char| c.is_ascii_digit())
}

fn analizar_tablas(dir: &Path) -> (Vec<TablaFactuCont>, Vec<String>) {
    let mut tablas = Vec::new();
    let mut avisos = Vec::new();
    let conocidas: BTreeSet<&str> = TABLAS.iter().map(|(n, _, _)| *n).collect();
    for (nombre, ruta) in ficheros_dbf(dir) {
        let prefijo = prefijo_de(&nombre);
        if !conocidas.contains(prefijo) {
            continue;
        }
        let (_, descripcion, importa) = TABLAS.iter().find(|(n, _, _)| *n == prefijo).copied().unwrap_or_default();
        match leer_tabla(&ruta) {
            Ok(t) => {
                let registros = t.filas().count();
                if !importa && registros > 0 {
                    avisos.push(format!("{descripcion} ({nombre}): {registros} registros que no se importan"));
                }
                tablas.push(TablaFactuCont { tabla: nombre, descripcion: descripcion.into(), registros, borrados: t.borrados() });
            }
            Err(e) => avisos.push(format!("No se puede leer {nombre}: {e}")),
        }
    }
    tablas.sort_by_key(|t| TABLAS.iter().position(|(n, _, _)| *n == prefijo_de(&t.tabla)));
    (tablas, avisos)
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::muestra;

    #[test]
    fn analiza_la_carpeta_de_muestra() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = muestra::crear(dir.path()).unwrap();
        let a = LectorDbf.analizar(&raiz).unwrap();
        assert_eq!(a.empresas.len(), 2);
        let acme = &a.empresas[0];
        assert_eq!((acme.codigo.as_str(), acme.nombre.as_str(), acme.con_clave), ("00001", "ACME", true));
        let ingresos = acme.tablas.iter().find(|t| t.tabla == "INGRESO1").unwrap();
        assert_eq!((ingresos.registros, ingresos.borrados, ingresos.descripcion.as_str()), (3, 1, "Facturas"));
        assert!(acme.avisos.iter().any(|a| a.starts_with("Bienes de inversión")), "{:?}", acme.avisos);
        assert!(a.empresas[1].avisos[0].contains("No existe la carpeta"));
        // También desde la carpeta superior o desde la de la empresa.
        assert_eq!(LectorDbf.analizar(dir.path()).unwrap().empresas.len(), 2);
        assert_eq!(LectorDbf.analizar(&raiz.join("00001")).unwrap().carpeta, raiz.display().to_string());
    }

    #[test]
    fn carpetas_que_no_son_de_factucont() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(LectorDbf.analizar(dir.path()), Err(ErrorApp::Validacion { .. })));
        assert!(matches!(LectorDbf.analizar(&dir.path().join("no-existe")), Err(ErrorApp::Validacion { .. })));
        std::fs::write(dir.path().join("EMPRESA.DBF"), b"basura").unwrap();
        assert!(matches!(LectorDbf.analizar(dir.path()), Err(ErrorApp::Almacenamiento { .. })));
    }

    #[test]
    fn lee_una_empresa_completa() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = muestra::crear(dir.path()).unwrap();
        let d = LectorDbf.leer(&raiz, "00001").unwrap();
        assert_eq!((d.empresa.nombre.as_str(), d.empresa.codigo_postal.as_str()), ("ACME", "21240"));
        assert_eq!(d.empresa.tipos_iva, [dec!(21), dec!(10), dec!(5), dec!(4), dec!(0)]);
        assert!(d.configuracion.as_ref().unwrap().borrar_plazos_pagados);
        assert_eq!(d.formas_pago.len(), 3);
        assert_eq!((d.agentes.len(), d.clientes.len(), d.proveedores.len(), d.articulos.len()), (1, 2, 1, 1));
        assert_eq!(d.articulos[0].datos.iva, dec!(21));
        // 3 facturas vigentes (una borrada), 2 albaranes, 1 presupuesto, 2 tiques, 1 gasto, 1 pedido.
        let cuenta = |t: TipoDocumento| d.documentos.iter().filter(|x| x.clave.tipo == t).count();
        assert_eq!(
            TipoDocumento::TODOS.map(cuenta),
            [1, 2, 3, 2, 1, 1],
            "presupuesto, albarán, factura, tique, gasto, pedido"
        );
        let f7 = d.documentos.iter().find(|x| x.clave.tipo == TipoDocumento::Factura && x.clave.numero == 7).unwrap();
        assert_eq!(f7.datos.plazos.len(), 4, "el cargo no es un plazo");
        assert!(f7.datos.plazos[0].pagado && !f7.datos.plazos[1].pagado);
        let fb = d.documentos.iter().find(|x| x.clave.serie == "B").unwrap();
        assert_eq!(fb.datos.lineas.len(), 2);
        assert_eq!(fb.datos.lineas[0].descripcion, "Primera", "líneas en su orden");
        assert!(d.omitidos.iter().any(|o| o.elemento.starts_with("artículo ROTO")));
        assert!(d.avisos.iter().any(|a| a.contains("La clave de acceso")));
        assert!(d.avisos.iter().any(|a| a.contains("líneas de CONTENI no pertenecen")));
        assert!(matches!(LectorDbf.leer(&raiz, "00007"), Err(ErrorApp::NoEncontrado { .. })));
        assert!(matches!(LectorDbf.leer(&raiz, "00002"), Err(ErrorApp::Validacion { .. })));
        // Sin tallas, colores ni lotes: la configuración de Empresa.ini, sin nada en uso.
        let v = d.variantes.unwrap();
        assert!(!v.usar_tallas && !v.usar_colores && !v.usar_trazabilidad);
        assert!(d.combinaciones.is_empty() && d.lotes.is_empty());
        assert!(d.documentos.iter().flat_map(|x| &x.datos.lineas).all(|l| l.talla.is_empty() && l.lote.is_empty()));
    }

    #[test]
    fn lee_tallas_y_colores() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = muestra::crear_con_tallas(dir.path()).unwrap();
        let a = LectorDbf.analizar(&raiz).unwrap();
        let tallas = a.empresas[0].tablas.iter().find(|t| t.tabla == "TALLASYC").unwrap();
        assert_eq!((tallas.registros, tallas.descripcion.as_str()), (9, "Tallas y colores"));
        let d = LectorDbf.leer(&raiz, "00001").unwrap();
        let v = d.variantes.unwrap();
        assert!(v.usar_tallas && v.usar_colores && !v.usar_trazabilidad);
        assert_eq!(d.combinaciones.len(), 9, "también las genéricas");
        let negro = d.combinaciones.iter().find(|c| c.talla == "01" && c.color == "Negro").unwrap();
        assert_eq!((negro.articulo.as_str(), negro.existencias, negro.minimas), ("ART1", dec!(3), dec!(1)));
        assert_eq!(d.combinaciones.iter().find(|c| c.talla.is_empty() && c.color.is_empty()).unwrap().existencias, dec!(80));
        let albaran = d.documentos.iter().find(|x| x.clave.tipo == TipoDocumento::Albaran && x.clave.numero == 2).unwrap();
        assert_eq!((albaran.datos.lineas[0].talla.as_str(), albaran.datos.lineas[0].color.as_str()), ("01", "Negro"));
        assert!(!d.avisos.iter().any(|a| a.contains("no se importan") && a.starts_with("Tallas")), "{:?}", d.avisos);
    }

    #[test]
    fn lee_lotes_y_caducidades() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = muestra::crear_con_lotes(dir.path()).unwrap();
        let d = LectorDbf.leer(&raiz, "00001").unwrap();
        assert!(d.variantes.as_ref().unwrap().usar_trazabilidad);
        let lotes: Vec<_> = d.lotes.iter().map(|l| (l.articulo.as_str(), l.lote.as_str(), l.caducidad, l.existencias)).collect();
        assert_eq!(lotes, [("ART1", "AA-0000", None, dec!(80)), ("ART1", "L-77", NaiveDate::from_ymd_opt(2027, 12, 31), dec!(10))]);
        let gasto = d.documentos.iter().find(|x| x.clave.tipo == TipoDocumento::Gasto).unwrap();
        assert_eq!((gasto.datos.lineas[0].lote.as_str(), gasto.datos.lineas[0].caducidad), ("L-77", NaiveDate::from_ymd_opt(2027, 12, 31)));
        let albaran = d.documentos.iter().find(|x| x.clave.tipo == TipoDocumento::Albaran && x.clave.numero == 2).unwrap();
        assert_eq!((albaran.datos.lineas[0].lote.as_str(), albaran.datos.lineas[0].caducidad), ("AA-0000", None));
    }
}
