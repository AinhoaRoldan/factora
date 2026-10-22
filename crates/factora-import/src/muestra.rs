//! Instalación de FactuCont sintética (datos inventados) para pruebas de extremo a extremo y
//! demostraciones: los ficheros reales de un cliente no pueden ir al repositorio.
//!
//! Reproduce los casos de la demo (`docs/hallazgos-demo.md`): serie B, factura con plazos
//! cobrados en parte, albarán facturado, presupuesto con plazo, tiques (uno solo con comentario),
//! gasto y pedido con recargo, una factura borrada, una línea huérfana, un artículo con una
//! posición de IVA inexistente, un cliente con NIF erróneo y una base que no cuadra (38,21
//! guardada frente a 38,20 calculada).
//!
//! [`crear_con_tallas`] y [`crear_con_lotes`] añaden lo que deja FactuCont al usar tallas y
//! colores o la trazabilidad (`docs/hallazgos-demo.md`).

use std::io;
use std::path::{Path, PathBuf};

use crate::dbf::{Campo, Tabla};

/// Crea `<dir>/FC5` con `EMPRESA.dbf`, `FactuCont.ini` y la carpeta `00001`; la empresa `00002`
/// figura en `EMPRESA.dbf` pero no tiene carpeta. Devuelve la ruta de `FC5`.
pub fn crear(dir: &Path) -> io::Result<PathBuf> {
    let raiz = dir.join("FC5");
    let empresa = raiz.join("00001");
    std::fs::create_dir_all(&empresa)?;
    let escribir = |ruta: PathBuf, tabla: Tabla| std::fs::write(ruta, tabla.escribir());

    escribir(
        raiz.join("EMPRESA.dbf"),
        tabla(
            campos_empresa(),
            &[
                &[
                    ("CODIGO", "00001"),
                    ("NOMBRE", "ACME"),
                    ("DIRECCION", "Calle sin número"),
                    ("CIUDAD", "21240, Aroche (Huelva)"),
                    ("CIF", "12345671F"),
                    ("RETENCION", "21.00"),
                    ("TIPORET", "F"),
                    ("RE", "T"),
                    ("CCC", "ES36 1563 8328 2478 8365 3330"),
                    ("BIC", "NTSBESM1XXX"),
                    ("CLAVE", "secreta"),
                ],
                &[("CODIGO", "00002"), ("NOMBRE", "Sin datos"), ("CIF", "B12345674"), ("RE", "F")],
            ],
        ),
    )?;
    std::fs::write(
        raiz.join("FactuCont.ini"),
        crate::dbf::codificar("[General]\r\nIVA y RE=(IVA,RE,\"0\",\"0\",\"4\",\"0,5\",\"5\",\"0,62\",\"10\",\"1,4\",\"21\",\"5,2\")\r\n"),
    )?;
    std::fs::write(
        empresa.join("Empresa.ini"),
        crate::dbf::codificar(
            "[Funcionamiento]\r\nResumir artículos=No\r\nDescuento en líneas=Sí\r\nBorrar plazos=Sí\r\nAjustar tiques=Sí\r\n\
             Impedir tiques 3000=Sí\r\nDías aviso alb=7\r\n[Listas]\r\nFamilias=(Tornillería,\"Material eléctrico\")\r\n\
             Formas de pago=(Contado,\"30 días\",\"30/60/90 días\")\r\nRutas=(Norte)\r\nConceptos=(Cheque,Recibo)\r\n",
        ),
    )?;

    escribir(
        empresa.join("AGENTE.dbf"),
        tabla(vec![Campo::c("CODIGO", 3), Campo::c("NOMBRE", 20), Campo::n("COMISION", 5, 2)], &[&[("CODIGO", "001"), ("NOMBRE", "Ana"), ("COMISION", "5.00")]]),
    )?;
    escribir(
        empresa.join("CLIENTE.dbf"),
        tabla(
            campos_cliente(),
            &[
                &[
                    ("CODIGO", "000001"),
                    ("NOMBRE", "Cliente 1"),
                    ("DIRECCION", "Direccion 1"),
                    ("CIUDAD", "21240, Aroche (Huelva)"),
                    ("NOMBREF", "Cliente 1"),
                    ("DIRECCIONF", "Direccion 1"),
                    ("CIUDADF", "21240, Aroche (Huelva)"),
                    ("CIF", "75546719E"),
                    ("TARIFA", "1"),
                    ("MOVIL", "64789098"),
                    ("CORREOE", "correo@ejemplo.es"),
                    ("AGENTE", "001"),
                    ("CCC", "2100 0418 45 0200051332"),
                ],
                &[("CODIGO", "000002"), ("NOMBRE", "Cliente con NIF erróneo"), ("CIF", "12345678A"), ("TARIFA", "2")],
            ],
        ),
    )?;
    escribir(
        empresa.join("PROVEEDO.dbf"),
        tabla(
            campos_proveedor(),
            &[&[
                ("CODIGO", "000001"),
                ("NOMBRE", "Proveedor de mentira"),
                ("DIRECCION", "Direccion ficticia"),
                ("CIUDAD", "21240"),
                ("NOMBREF", "Proveedor de mentira"),
                ("CIUDADF", "21240"),
                ("CIF", "B12345674"),
                ("TELEFONO", "902202122"),
            ]],
        ),
    )?;
    escribir(
        empresa.join("ARTICULO.dbf"),
        tabla(
            campos_articulo(),
            &[
                &[
                    ("CODIGO", "ART1"),
                    ("DESCRIPCIO", "Tornillo"),
                    ("FAMILIA", "Tornillería"),
                    ("PROVEEDOR", "Proveedor de mentira"),
                    ("COMPRA", "5.00000"),
                    ("VENTA1", "10.00000"),
                    ("IVA", "4"),
                    ("STOCK", "90.000"),
                ],
                &[("CODIGO", "ROTO"), ("DESCRIPCIO", "IVA inexistente"), ("IVA", "9")],
            ],
        ),
    )?;

    let ingreso = |numero, base: &str, pendiente: &str| -> Vec<(&'static str, String)> {
        cabecera_venta(numero, base, pendiente)
    };
    escribir(
        empresa.join("INGRESO1.dbf"),
        tabla_owned(
            campos_documento(&["DIRECCIONF", "CIUDADF", "AGENTE", "COMISION", "FORMAPAGO", "VF_ESTADO", "RECTIFICA"], true),
            vec![
                (false, ingreso("   2600001", "38.21", "0.00")),
                (false, ingreso("B  2600001", "100.00", "0.00")),
                (false, [ingreso("   2600007", "100.00", "80.67"), vec![("FORMAPAGO", "30/60/90 días".into()), ("FECHAOPERA", "20261001".into())]].concat()),
                (true, ingreso("   2600008", "134.20", "0.00")),
            ],
        ),
    )?;
    escribir(
        empresa.join("ALBARAN1.dbf"),
        tabla_owned(
            campos_documento(&["DIRECCIONF", "CIUDADF", "AGENTE", "COMISION", "FORMAPAGO", "FACTURADO"], true),
            vec![
                (false, [ingreso("   2600001", "34.20", "0.00"), vec![("FACTURADO", "T".into())]].concat()),
                (false, [ingreso("   2600002", "100.00", "0.00"), vec![("FACTURADO", "F".into())]].concat()),
            ],
        ),
    )?;
    escribir(
        empresa.join("PRESUPU1.dbf"),
        tabla_owned(
            campos_documento(&["DIRECCIONF", "CIUDADF", "AGENTE", "COMISION", "FORMAPAGO", "FACTURADO"], true),
            vec![(false, ingreso("   2600001", "2000.00", "2420.00"))],
        ),
    )?;
    escribir(
        empresa.join("MOSTRAD1.dbf"),
        tabla_owned(
            campos_documento(&["FORMAPAGO", "AGENTE", "VF_ESTADO", "RECTIFICA"], false),
            vec![
                (false, vec![("NUMERO", "   2600001".into()), ("FECHA", "20261020".into()), ("BASE1", "178.00".into()), ("IVA1", "21.00".into()), ("EURO", "T".into())]),
                (false, vec![("NUMERO", "   2600002".into()), ("FECHA", "20261020".into()), ("EURO", "T".into())]),
            ],
        ),
    )?;
    let compra = |base: &str| -> Vec<(&'static str, String)> {
        vec![
            ("NUMERO", "   2600001".into()),
            ("FECHA", "20261020".into()),
            ("NOMBREF", "Proveedor de mentira".into()),
            ("CIF", "B12345674".into()),
            ("BASE1", base.into()),
            ("IVA1", "21.00".into()),
            ("RE1", "5.20".into()),
            ("EPIGRAFE", "2".into()),
            ("DEDUCIBLE", "0".into()),
            ("EURO", "T".into()),
        ]
    };
    escribir(
        empresa.join("GASTOS1.dbf"),
        tabla_owned(
            campos_documento(&["SINCONT", "EPIGRAFE", "DEDUCIBLE", "NUMFACTURA", "FORMAPAGO"], true),
            vec![(false, [compra("9.70"), vec![("NUMFACTURA", "F-1".into())]].concat())],
        ),
    )?;
    escribir(
        empresa.join("PEDIDOS1.dbf"),
        tabla_owned(campos_documento(&["FACTURADO", "EPIGRAFE", "DEDUCIBLE", "RECIBIDO", "FORMAPAGO"], true), vec![(false, compra("84.55"))]),
    )?;

    escribir(empresa.join("CONTENI1.dbf"), tabla_owned(campos_contenido(), filas_contenido()))?;
    let p = |referencia: &'static str, tipo: &'static str, fecha: &'static str, importe: &'static str| {
        vec![("REFERENCIA", referencia.to_string()), ("TIPO", tipo.into()), ("FECHA", fecha.into()), ("IMPORTE", importe.into()), ("EURO", "T".into())]
    };
    escribir(
        empresa.join("PLAZOS1.dbf"),
        tabla_owned(
            vec![Campo::c("REFERENCIA", 11), Campo::c("TIPO", 1), Campo::d("FECHA"), Campo::c("CONCEPTO", 30), Campo::n("IMPORTE", 14, 2), Campo::l("EURO")],
            vec![
                (false, p("P   2600001", "1", "20261020", "-2420.00")),
                (false, p("P   2600001", "", "20261020", "2420.00")),
                (false, p("F   2600007", "1", "20261020", "-121.00")),
                (false, p("F   2600007", "X", "20261120", "40.33")),
                (false, p("F   2600007", "", "20261120", "26.89")),
                (false, p("F   2600007", "", "20261220", "26.89")),
                (false, p("F   2600007", "", "20270120", "26.89")),
            ],
        ),
    )?;
    escribir(
        empresa.join("BIENES1.dbf"),
        tabla(vec![Campo::c("FACTURA", 11), Campo::c("DESCRIPCIO", 30), Campo::n("BASE", 14, 2)], &[&[("DESCRIPCIO", "Furgoneta"), ("BASE", "12000.00")]]),
    )?;
    Ok(raiz)
}

/// Como [`crear`], con tallas y colores: `ART1` en las tallas 01 y 02 y los colores negro y rojo,
/// 80 unidades sin talla ni color, 3 en 01/negro (mínimo 1) y 7 en 02/rojo (90 en total); el
/// albarán 2600002 vendió 10 de 01/negro. Las demás líneas llevan la talla y el color genéricos.
pub fn crear_con_tallas(dir: &Path) -> io::Result<PathBuf> {
    let raiz = crear(dir)?;
    let empresa = raiz.join("00001");
    let mut filas = filas_contenido();
    for (_, fila) in &mut filas {
        let valor = |campo: &str| fila.iter().find(|(c, _)| *c == campo).map(|(_, v)| v.clone()).unwrap_or_default();
        let ctc = if valor("RFALIN") == "A   26000020001" { "ART1          01  0000000".to_string() } else { format!("{:<14}###########", valor("CODIGO")) };
        fila.push(("CTC", ctc));
    }
    let mut campos = campos_contenido();
    campos.push(Campo::c("CTC", 25));
    std::fs::write(empresa.join("CONTENI1.dbf"), tabla_owned(campos, filas).escribir())?;
    let mut combinaciones = Vec::new();
    for talla in ["####", "01  ", "02  "] {
        for color in ["#######", "0000000", "00000FF"] {
            let (stock, minimo) = match (talla, color) {
                ("####", "#######") => ("80.000", ""),
                ("01  ", "0000000") => ("3.000", "1.000"),
                ("02  ", "00000FF") => ("7.000", ""),
                _ => ("", ""),
            };
            let ctc = format!("ART1          {talla}{color}");
            combinaciones.push((false, vec![("CTC", ctc), ("STOCK", stock.to_string()), ("STOCKMIN", minimo.to_string())]));
        }
    }
    let campos = vec![Campo::c("CTC", 25), Campo::f("STOCK", 11, 3), Campo::f("STOCKMIN", 11, 3)];
    std::fs::write(empresa.join("TALLASYC.dbf"), tabla_owned(campos, combinaciones).escribir())?;
    anadir_ini(&empresa, "[Tallas y colores]\r\nUsar tallas=Sí\r\nUsar colores=Sí\r\n[Trazabilidad]\r\nHabilitar=No\r\n")?;
    Ok(raiz)
}

/// Como [`crear`], con trazabilidad: `ART1` con el lote inicial `AA-0000` (80, sin caducidad) y el
/// `L-77` (10, caduca el 31/12/2027), en el que entraron las 5 del gasto 2600001; el albarán
/// 2600002 vendió 10 del lote inicial, que FactuCont pone a todas las líneas anteriores.
pub fn crear_con_lotes(dir: &Path) -> io::Result<PathBuf> {
    let raiz = crear(dir)?;
    let empresa = raiz.join("00001");
    let mut filas = filas_contenido();
    for (_, fila) in &mut filas {
        let es_compra = fila.iter().any(|(c, v)| *c == "RFALIN" && v == "G   26000010001");
        let (lote, caducidad) = if es_compra { ("L-77", "20271231") } else { ("AA-0000", "10000101") };
        fila.extend([("LOTE", lote.to_string()), ("CADUCIDAD", caducidad.to_string())]);
    }
    let mut campos = campos_contenido();
    campos.extend([Campo::c("LOTE", 10), Campo::d("CADUCIDAD")]);
    std::fs::write(empresa.join("CONTENI1.dbf"), tabla_owned(campos, filas).escribir())?;
    let lote = |lote: &str, caducidad: &str, stock: &str| {
        (false, vec![("CODIGO", "ART1".to_string()), ("LOTE", lote.into()), ("CADUCIDAD", caducidad.into()), ("STOCK", stock.into())])
    };
    let campos = vec![Campo::c("CODIGO", 14), Campo::c("LOTE", 10), Campo::d("CADUCIDAD"), Campo::f("STOCK", 11, 3)];
    let lotes = vec![lote("AA-0000", "10000101", "80.000"), lote("L-77", "20271231", "10.000")];
    std::fs::write(empresa.join("TRAZABIL.dbf"), tabla_owned(campos, lotes).escribir())?;
    anadir_ini(&empresa, "[Trazabilidad]\r\nHabilitar=Sí\r\n")?;
    Ok(raiz)
}

fn anadir_ini(empresa: &Path, texto: &str) -> io::Result<()> {
    let ruta = empresa.join("Empresa.ini");
    let mut bytes = std::fs::read(&ruta)?;
    bytes.extend(crate::dbf::codificar(texto));
    std::fs::write(ruta, bytes)
}

/// Líneas de `CONTENI1` (sin las columnas de tallas, colores y lotes).
fn filas_contenido() -> Vec<(bool, Vec<(&'static str, String)>)> {
    let l = |rfalin: &'static str, codigo: &'static str, concepto: &'static str, cantidad: &'static str, precio: &'static str, dto: &'static str| {
        vec![
            ("RFALIN", rfalin.to_string()),
            ("FECHA", "20261020".into()),
            ("CODIGO", codigo.into()),
            ("CONCEPTO", concepto.into()),
            ("CANTIDAD", cantidad.into()),
            ("PRECIO", precio.into()),
            ("DESCUENTO", dto.into()),
            ("IVA", "21.00".into()),
            ("VALESTOCK", "T".into()),
            ("COMENTARIO", "F".into()),
            ("EURO", "T".into()),
        ]
    };
    let comentario = |rfalin: &'static str, texto: &'static str| {
        vec![("RFALIN", rfalin.to_string()), ("CONCEPTO", texto.into()), ("VALESTOCK", "F".into()), ("COMENTARIO", "T".into()), ("EURO", "T".into())]
    };
    vec![
        (false, l("A   26000010001", "001", "puntillas", "380.000", "0.09000", "0.00")),
        (false, comentario("F   26000010001", "===== albarán nº 2600001 de 20/10/2026 =====")),
        (false, l("F   26000010002", "001", "puntillas", "380.000", "0.09000", "0.00")),
        (false, l("F   26000010003", "PONER VIGAS", "poner vigas de hierro", "1.000", "4.00000", "0.00")),
        (false, l("P   26000010001", "003", "cosas", "1.000", "2000.00000", "0.00")),
        (false, l("M   26000010001", "0009", "cosas numero 2", "200.000", "0.89000", "0.00")),
        (false, comentario("M   26000020001", "")),
        (false, l("G   26000010001", "ART1", "gasto numero 2", "5.000", "2.00000", "3.00")),
        (false, l("D   26000010001", "567", "pedido de puertas", "100.000", "0.89000", "5.00")),
        (false, l("FB  26000010002", "SB2", "Segunda", "1.000", "50.00000", "0.00")),
        (false, l("FB  26000010001", "SB1", "Primera", "1.000", "50.00000", "0.00")),
        (false, l("F   26000070001", "P", "Plazos", "1.000", "100.00000", "0.00")),
        (false, l("A   26000020001", "ART1", "Tornillo", "10.000", "10.00000", "0.00")),
        (true, l("F   26000080001", "ART1", "Tornillo", "10.000", "10.00000", "0.00")),
        (false, l("F   26000990001", "X", "Huérfana", "1.000", "1.00000", "0.00")),
    ]
}

fn cabecera_venta(numero: &str, base: &str, pendiente: &str) -> Vec<(&'static str, String)> {
    vec![
        ("NUMERO", numero.into()),
        ("FECHA", "20261020".into()),
        ("NOMBREF", "Cliente 1".into()),
        ("DIRECCIONF", "Direccion 1".into()),
        ("CIUDADF", "21240, Aroche (Huelva)".into()),
        ("CIF", "75546719E".into()),
        ("BASE1", base.into()),
        ("IVA1", "21.00".into()),
        ("PENDIENTE", pendiente.into()),
        ("FECHAOPERA", "20261020".into()),
        ("EURO", "T".into()),
    ]
}

fn tabla(campos: Vec<Campo>, filas: &[&[(&str, &str)]]) -> Tabla {
    let filas = filas.iter().map(|f| (false, f.iter().map(|(c, v)| (*c, (*v).to_string())).collect())).collect();
    tabla_owned(campos, filas)
}

/// Tabla a partir de registros (borrado, pares campo → valor); los campos que faltan van vacíos.
fn tabla_owned<C: AsRef<str>>(campos: Vec<Campo>, filas: Vec<(bool, Vec<(C, String)>)>) -> Tabla {
    let registros = filas
        .into_iter()
        .map(|(borrado, valores)| {
            let fila = campos
                .iter()
                .map(|c| valores.iter().find(|(n, _)| n.as_ref() == c.nombre).map(|(_, v)| v.clone()).unwrap_or_default())
                .collect();
            (borrado, fila)
        })
        .collect();
    Tabla::nueva(campos, registros)
}

fn campos_empresa() -> Vec<Campo> {
    let mut c = vec![Campo::c("CODIGO", 5), Campo::c("NOMBRE", 40), Campo::c("DIRECCION", 40), Campo::c("CIUDAD", 40), Campo::c("CIF", 15)];
    c.extend([Campo::n("RETENCION", 5, 2), Campo::l("TIPORET")]);
    c.extend((1..=10).map(|i| Campo::c(&format!("EPIGRAFE{i}"), 25)));
    c.extend([Campo::l("RE"), Campo::c("CCC", 29), Campo::c("BIC", 11), Campo::c("CLAVE", 10)]);
    c
}

fn campos_cliente() -> Vec<Campo> {
    vec![
        Campo::c("CODIGO", 6),
        Campo::c("NOMBRE", 40),
        Campo::c("DIRECCION", 40),
        Campo::c("CIUDAD", 40),
        Campo::c("NOMBREF", 40),
        Campo::c("DIRECCIONF", 40),
        Campo::c("CIUDADF", 40),
        Campo::c("CIF", 20),
        Campo::n("TARIFA", 1, 0),
        Campo::n("DESCUENTO", 5, 2),
        Campo::l("RECARGO"),
        Campo::l("RETIENE"),
        Campo::l("EXENTO"),
        Campo::c("TELEFONO", 14),
        Campo::c("MOVIL", 14),
        Campo::c("CORREOE", 40),
        Campo::c("AGENTE", 3),
        Campo::n("COMISION", 5, 2),
        Campo::c("RUTA", 20),
        Campo::c("FORMAPAGO", 20),
        Campo::c("CCC", 29),
        Campo::c("BIC", 11),
    ]
}

fn campos_proveedor() -> Vec<Campo> {
    vec![
        Campo::c("CODIGO", 6),
        Campo::c("NOMBRE", 40),
        Campo::c("DIRECCION", 40),
        Campo::c("CIUDAD", 40),
        Campo::c("NOMBREF", 40),
        Campo::c("DIRECCIONF", 40),
        Campo::c("CIUDADF", 40),
        Campo::c("CIF", 20),
        Campo::c("TELEFONO", 14),
        Campo::n("EPIGRAFE", 1, 0),
        Campo::n("RETENCION", 5, 2),
        Campo::l("EXENTO"),
    ]
}

fn campos_articulo() -> Vec<Campo> {
    vec![
        Campo::c("CODIGO", 14),
        Campo::c("DESCRIPCIO", 100),
        Campo::c("FAMILIA", 14),
        Campo::c("PROVEEDOR", 40),
        Campo::c("RFAPROV", 14),
        Campo::f("COMPRA", 12, 5),
        Campo::f("MARGEN1", 7, 2),
        Campo::f("VENTA1", 12, 5),
        Campo::f("MARGEN2", 7, 2),
        Campo::f("VENTA2", 12, 5),
        Campo::f("MARGEN3", 7, 2),
        Campo::f("VENTA3", 12, 5),
        Campo::f("DESCUENTO", 6, 2),
        Campo::l("SINDTO"),
        Campo::f("COMISION", 6, 2),
        Campo::l("IVAINCL"),
        Campo::f("IVA", 1, 0),
        Campo::f("STOCK", 11, 3),
        Campo::f("STOCKMIN", 11, 3),
    ]
}

/// Cabecera común de los documentos más los campos propios de cada fichero. `con_tercero`: los
/// tiques no llevan cliente ni recargo.
fn campos_documento(propios: &[&str], con_tercero: bool) -> Vec<Campo> {
    let mut c = vec![Campo::c("NUMERO", 10), Campo::d("FECHA")];
    if con_tercero {
        c.extend([Campo::c("NOMBREF", 40), Campo::c("CIF", 20)]);
    }
    for i in 1..=5 {
        c.extend([Campo::n(&format!("BASE{i}"), 14, 2), Campo::n(&format!("IVA{i}"), 5, 2)]);
        if con_tercero {
            c.push(Campo::n(&format!("RE{i}"), 5, 2));
        }
    }
    c.extend([Campo::l("EXENTO"), Campo::l("IVAINCL"), Campo::n("DESCUENTO", 6, 2)]);
    if con_tercero {
        c.extend([Campo::n("RETENCION", 5, 2), Campo::n("RETENIDO", 14, 2), Campo::n("PENDIENTE", 14, 2)]);
    }
    c.push(Campo::d("FECHAOPERA"));
    for nombre in propios {
        c.push(match *nombre {
            "DIRECCIONF" | "CIUDADF" | "AGENTE" => Campo::c(nombre, if *nombre == "AGENTE" { 20 } else { 40 }),
            "COMISION" => Campo::n(nombre, 5, 2),
            "FORMAPAGO" => Campo::c(nombre, 20),
            "NUMFACTURA" | "RECTIFICA" => Campo::c(nombre, 10),
            "EPIGRAFE" | "DEDUCIBLE" | "VF_ESTADO" => Campo::n(nombre, 1, 0),
            _ => Campo::l(nombre),
        });
    }
    c.push(Campo::l("EURO"));
    c
}

fn campos_contenido() -> Vec<Campo> {
    vec![
        Campo::c("RFALIN", 15),
        Campo::d("FECHA"),
        Campo::c("CODIGO", 14),
        Campo::c("CONCEPTO", 100),
        Campo::n("CANTIDAD", 12, 3),
        Campo::n("PRECIO", 14, 5),
        Campo::n("DESCUENTO", 5, 2),
        Campo::n("IVA", 5, 2),
        Campo::l("VALESTOCK"),
        Campo::l("COMENTARIO"),
        Campo::l("EURO"),
    ]
}
