//! Alta de empresas desde un CSV (la lista de clientes de una gestoría): columnas reconocidas por
//! su nombre y traducción de cada fila a los datos de una empresa, ya validados.
//!
//! Funciones puras: comprobar si la empresa ya existe y darla de alta lo hace el caso de uso.
//! Reutiliza la lectura de texto de [`crate::importacion_csv`] (UTF-8 o Windows-1252; `;`, `,` o
//! tabulador).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::empresa::DatosEmpresa;
use crate::importacion_csv::{
    CampoCsv, Codificacion, decodificar, detectar_separador, leer, logico, normalizar, partir_cp_poblacion, registro,
};

/// (campo, nombre visible, obligatorio, sinónimos ya normalizados).
type Definicion = (&'static str, &'static str, bool, &'static [&'static str]);

const CAMPOS: &[Definicion] = &[
    ("nombre", "Nombre", true, &["nombre", "nombrecomercial", "name", "empresa", "cliente", "razonsocial", "denominacion"]),
    ("nif", "NIF", true, &["nif", "cif", "dni", "nie", "nifcif", "cifnif", "identificacionfiscal", "vat"]),
    ("codigo", "Código de la empresa (5 dígitos)", false, &["codigo", "cod", "code", "numero", "num", "id"]),
    ("nombre_fiscal", "Nombre fiscal", false, &["nombrefiscal", "razonsocial", "denominacionsocial"]),
    ("direccion", "Dirección", false, &["direccion", "domicilio", "calle", "address"]),
    ("codigo_postal", "Código postal", false, &["codigopostal", "cp", "codpostal", "postal", "zip"]),
    ("poblacion", "Población", false, &["poblacion", "localidad", "municipio", "city"]),
    ("cp_poblacion", "CP y población (21240, Aroche (Huelva))", false, &["cpypoblacion", "cppoblacion", "ciudad"]),
    ("provincia", "Provincia", false, &["provincia", "state", "region"]),
    ("telefono", "Teléfono", false, &["telefono", "tel", "telf", "tfno", "phone", "movil"]),
    ("email", "Correo electrónico", false, &["email", "correo", "correoe", "mail", "correoelectronico"]),
    ("web", "Web", false, &["web", "url", "paginaweb"]),
    ("iban", "IBAN", false, &["iban", "cuenta", "ccc", "cuentabancaria"]),
    ("bic", "BIC", false, &["bic", "swift"]),
    ("ejercicio", "Ejercicio en curso", false, &["ejercicio", "anio", "ano", "year"]),
    ("recargo_equivalencia", "Recargo de equivalencia", false, &["recargo", "recargoequivalencia", "re"]),
];

/// Campos de Factora a los que puede ir una columna, en el orden en que se muestran.
pub fn campos() -> Vec<CampoCsv> {
    CAMPOS
        .iter()
        .map(|(campo, nombre, obligatorio, _)| CampoCsv { campo: (*campo).into(), nombre: (*nombre).into(), obligatorio: *obligatorio })
        .collect()
}

/// Campo de Factora de cada columna según su nombre (vacío = no se importa). Cada campo va a una
/// sola columna: el nombre exacto gana a un sinónimo y, entre iguales, la primera columna.
pub fn mapeo_automatico(cabeceras: &[String]) -> Vec<String> {
    let normalizadas: Vec<String> = cabeceras.iter().map(|c| normalizar(c)).collect();
    let mut mapeo = vec![String::new(); cabeceras.len()];
    let mut usados: Vec<&str> = Vec::new();
    for pasada in 0..2 {
        for (i, columna) in normalizadas.iter().enumerate() {
            if !mapeo[i].is_empty() || columna.is_empty() {
                continue;
            }
            let encontrado = CAMPOS.iter().find(|(campo, nombre, _, sinonimos)| {
                !usados.contains(campo)
                    && if pasada == 0 {
                        normalizar(campo) == *columna || normalizar(nombre) == *columna
                    } else {
                        sinonimos.contains(&columna.as_str())
                    }
            });
            if let Some((campo, ..)) = encontrado {
                mapeo[i] = (*campo).to_string();
                usados.push(campo);
            }
        }
    }
    mapeo
}

/// Comprueba un mapeo indicado a mano: campos existentes, sin repetir y con nombre y NIF.
pub fn comprobar_mapeo(mapeo: &[String]) -> Result<(), String> {
    let mut vistos: Vec<&str> = Vec::new();
    for campo in mapeo.iter().map(|c| c.trim()).filter(|c| !c.is_empty()) {
        if !CAMPOS.iter().any(|(c, ..)| *c == campo) {
            return Err(format!("«{campo}» no es un campo de empresa"));
        }
        if vistos.contains(&campo) {
            return Err(format!("el campo «{campo}» está asignado a dos columnas"));
        }
        vistos.push(campo);
    }
    for (campo, nombre, obligatorio, _) in CAMPOS {
        if *obligatorio && !vistos.contains(campo) {
            return Err(format!("falta la columna «{nombre}»"));
        }
    }
    Ok(())
}

/// Una fila del fichero ya traducida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FilaEmpresa {
    /// Línea del fichero (la cabecera es la 1).
    pub linea: usize,
    pub valores: Vec<String>,
    /// Datos validados; `None` si la fila no es válida (ver `motivo`).
    pub datos: Option<DatosEmpresa>,
    /// Por qué no vale.
    pub motivo: String,
}

/// Fichero leído: columnas y filas, sin comparar todavía con las empresas existentes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct LecturaEmpresas {
    pub codificacion: Codificacion,
    pub separador: char,
    pub cabeceras: Vec<String>,
    /// Campo asignado a cada columna (vacío = no se importa).
    pub columnas: Vec<String>,
    pub filas: Vec<FilaEmpresa>,
}

/// Lee el fichero. `ejercicio` es el que se pone a las empresas sin columna de ejercicio.
pub fn leer_empresas(
    bytes: &[u8],
    separador: Option<char>,
    codificacion: Option<Codificacion>,
    columnas: Option<&[String]>,
    ejercicio: i32,
) -> Result<LecturaEmpresas, String> {
    let (texto, codificacion) = decodificar(bytes, codificacion);
    let separador = separador.unwrap_or_else(|| detectar_separador(&texto));
    let mut filas = leer(&texto, separador).into_iter();
    let cabeceras = filas.next().ok_or("el fichero está vacío")?;
    let columnas = match columnas {
        Some(c) => {
            let mut c = c.to_vec();
            c.resize(cabeceras.len(), String::new());
            c
        }
        None => mapeo_automatico(&cabeceras),
    };
    comprobar_mapeo(&columnas)?;
    let filas = filas
        .enumerate()
        .map(|(i, valores)| {
            let (datos, motivo) = match fila_a_empresa(&registro(&valores, &columnas), ejercicio) {
                Ok(d) => (Some(d), String::new()),
                Err(motivo) => (None, motivo),
            };
            FilaEmpresa { linea: i + 2, valores, datos, motivo }
        })
        .collect();
    Ok(LecturaEmpresas { codificacion, separador, cabeceras, columnas, filas })
}

fn fila_a_empresa(registro: &HashMap<String, String>, ejercicio: i32) -> Result<DatosEmpresa, String> {
    let valor = |campo: &str| registro.get(campo).map(String::as_str).unwrap_or_default();
    let mut errores = Vec::new();
    let mut datos = DatosEmpresa {
        codigo: valor("codigo").to_string(),
        nombre: valor("nombre").to_string(),
        nombre_fiscal: valor("nombre_fiscal").to_string(),
        nif: valor("nif").to_string(),
        direccion: valor("direccion").to_string(),
        codigo_postal: valor("codigo_postal").to_string(),
        poblacion: valor("poblacion").to_string(),
        provincia: valor("provincia").to_string(),
        telefono: valor("telefono").to_string(),
        email: valor("email").to_string(),
        web: valor("web").to_string(),
        iban: valor("iban").to_string(),
        bic: valor("bic").to_string(),
        ejercicio,
        ..Default::default()
    };
    // Un CP y población juntos solo completan lo que no venga en su propia columna.
    if !valor("cp_poblacion").is_empty() {
        let (cp, poblacion, provincia) = partir_cp_poblacion(valor("cp_poblacion"));
        for (destino, nuevo) in [
            (&mut datos.codigo_postal, cp),
            (&mut datos.poblacion, poblacion),
            (&mut datos.provincia, provincia),
        ] {
            if destino.trim().is_empty() {
                *destino = nuevo;
            }
        }
    }
    if !valor("ejercicio").trim().is_empty() {
        match valor("ejercicio").trim().parse::<i32>() {
            Ok(e) => datos.ejercicio = e,
            Err(_) => errores.push(format!("Ejercicio: «{}» no es un año", valor("ejercicio"))),
        }
    }
    match logico(valor("recargo_equivalencia")) {
        Ok(r) => datos.recargo_equivalencia = r,
        Err(e) => errores.push(format!("Recargo de equivalencia: {e}")),
    }
    if !errores.is_empty() {
        return Err(errores.join("; "));
    }
    // El código vacío se asigna al dar de alta; la validación exige 5 dígitos, así que se prueba con uno.
    let sin_codigo = datos.codigo.trim().is_empty();
    if sin_codigo {
        datos.codigo = "00000".into();
    }
    let mut validos = datos.validar().map_err(|e| e.0.iter().map(|c| format!("{}: {}", c.campo, c.mensaje)).collect::<Vec<_>>().join("; "))?;
    if sin_codigo {
        validos.codigo.clear();
    }
    Ok(validos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_las_columnas_por_nombre_y_sinonimo() {
        let cabeceras: Vec<String> = ["Razón social", "CIF", "Código postal", "Localidad", "Otra"].map(String::from).to_vec();
        // «Razón social» es sinónimo de nombre y de nombre fiscal: gana la primera (nombre).
        assert_eq!(mapeo_automatico(&cabeceras), ["nombre", "nif", "codigo_postal", "poblacion", ""]);
    }

    #[test]
    fn exige_nombre_y_nif_y_rechaza_campos_repetidos() {
        assert!(comprobar_mapeo(&["nombre".into(), "nif".into()]).is_ok());
        assert!(comprobar_mapeo(&["nombre".into()]).unwrap_err().contains("NIF"));
        assert!(comprobar_mapeo(&["nombre".into(), "nif".into(), "nif".into()]).unwrap_err().contains("dos columnas"));
        assert!(comprobar_mapeo(&["nombre".into(), "nif".into(), "inventado".into()]).is_err());
    }

    #[test]
    fn lee_filas_validas_y_explica_las_que_no() {
        let csv = "Nombre;NIF;CP y población;Ejercicio;Recargo\n\
                   Ferretería Sol;12345671f;21240, Aroche (Huelva);2025;sí\n\
                   Sin NIF;;;;\n\
                   NIF malo;12345678A;;;\n\
                   Año raro;12345671F;;dos mil;\n";
        let lectura = leer_empresas(csv.as_bytes(), None, None, None, 2026).unwrap();
        assert_eq!((lectura.separador, lectura.filas.len()), (';', 4));
        let buena = lectura.filas[0].datos.as_ref().unwrap();
        assert_eq!((buena.nif.as_str(), buena.ejercicio, buena.recargo_equivalencia), ("12345671F", 2025, true));
        assert_eq!((buena.codigo_postal.as_str(), buena.poblacion.as_str(), buena.provincia.as_str()), ("21240", "Aroche", "Huelva"));
        assert_eq!(buena.codigo, "", "sin código: se asigna al dar de alta");
        assert_eq!(lectura.filas[0].linea, 2);
        assert!(lectura.filas[1].motivo.contains("nif"), "{}", lectura.filas[1].motivo);
        assert!(lectura.filas[2].datos.is_none());
        assert!(lectura.filas[3].motivo.contains("no es un año"), "{}", lectura.filas[3].motivo);
    }

    #[test]
    fn usa_el_ejercicio_por_omision_y_acepta_windows_1252() {
        let mut bytes = b"nombre,nif\nPe".to_vec();
        bytes.extend([0xF1, b'a', b' ', b'S', b'L']); // «Peña SL» en Windows-1252
        bytes.extend(b",B12345674\n");
        let lectura = leer_empresas(&bytes, None, None, None, 2026).unwrap();
        assert_eq!(lectura.codificacion, Codificacion::Windows1252);
        let datos = lectura.filas[0].datos.as_ref().unwrap();
        assert_eq!((datos.nombre.as_str(), datos.ejercicio), ("Peña SL", 2026));
    }

    #[test]
    fn un_fichero_vacio_o_sin_columnas_obligatorias_es_un_error() {
        assert!(leer_empresas(b"", None, None, None, 2026).is_err());
        assert!(leer_empresas(b"telefono\n600", None, None, None, 2026).unwrap_err().contains("falta"));
    }
}
