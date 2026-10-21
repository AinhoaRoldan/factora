//! Contabilidad fiscal de extremo a extremo con importes calculados a mano.
//!
//! Escenario del 1T de 2026 (autónomo con NIF de persona física):
//! - F1 15/01 cliente 1: 1000 al 21 % + 200 al 10 % → IVA 230, total 1430.
//! - F2 10/02 cliente 1 con retención 15 %: 2000 al 21 % → IVA 420, retención 300.
//! - F3 01/03 anulada (no computa). Tique 05/03: 100 al 21 %.
//! - G1 20/01 suministros 400 al 21 %; G2 01/02 alquiler 800 al 21 % con retención 19 % (152);
//!   G3 15/02 gestor 300 al 21 % con retención 15 % (45); G4 10/03 no deducible 100 al 21 %;
//!   G5 01/01 máquina 3650 al 21 % (IVA 766,50), origen de un bien de inversión al 10 %.

mod comun;

use serde_json::{Value, json};

fn linea(precio: &str, iva: &str) -> Value {
    json!({"descripcion": "Concepto", "cantidad": "1", "precio": precio, "iva": iva})
}

async fn crear(s: &comun::Sesion, datos: Value) -> Value {
    s.ok("documentos_crear", json!({ "datos": datos })).await
}

fn gasto(fecha: &str, proveedor: &str, nif: &str, epigrafe: usize, precio: &str, retencion: &str) -> Value {
    json!({"tipo": "gasto", "fecha": fecha, "tercero": {"nombre": proveedor, "nif": nif}, "referencia_externa": format!("FP-{fecha}"),
        "epigrafe": epigrafe, "condiciones": {"retencion": retencion}, "lineas": [linea(precio, "21")]})
}

/// Crea el escenario y devuelve la sesión y los ids de G1..G5.
async fn escenario() -> (comun::Sesion, Vec<i64>) {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    crear(&s, json!({"tipo": "factura", "fecha": "2026-01-15", "tercero": {"id": 1}, "lineas": [linea("1000", "21"), linea("200", "10")]})).await;
    crear(&s, json!({"tipo": "factura", "fecha": "2026-02-10", "tercero": {"id": 1}, "condiciones": {"retencion": "15"},
        "lineas": [linea("2000", "21")]}))
    .await;
    let f3 = crear(&s, json!({"tipo": "factura", "fecha": "2026-03-01", "tercero": {"id": 1}, "lineas": [linea("500", "21")]})).await;
    s.ok("documentos_anular", json!({"id": f3["id"], "motivo": "Duplicada"})).await;
    crear(&s, json!({"tipo": "tique", "fecha": "2026-03-05", "lineas": [linea("100", "21")]})).await;

    let mut gastos = Vec::new();
    for datos in [
        gasto("2026-01-20", "Suministros SA", "A11111111", 3, "400", "0"),
        gasto("2026-02-01", "Casero", "11111111H", 4, "800", "19"),
        gasto("2026-02-15", "Gestor", "22222222J", 8, "300", "15"),
        json!({"tipo": "gasto", "fecha": "2026-03-10", "tercero": {"nombre": "Restaurante", "nif": "B33333333"},
            "referencia_externa": "T-9", "deducible": false, "lineas": [linea("100", "21")]}),
        gasto("2026-01-01", "Informática SL", "B44444444", 0, "3650", "0"),
    ] {
        gastos.push(crear(&s, datos).await["id"].as_i64().unwrap());
    }
    s.ok("fiscal_bienes_crear", json!({"datos": {"descripcion": "Máquina", "fecha_adquisicion": "2026-01-01",
        "valor_adquisicion": "3650", "iva": "21", "porcentaje_anual": "10", "gasto_id": gastos[4]}}))
    .await;
    (s, gastos)
}

#[tokio::test]
async fn libros_registro_del_trimestre() {
    let (s, _) = escenario().await;
    let emitidas = s.ok("fiscal_libro_emitidas", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!(emitidas["sumas"]["documentos"], 3, "la anulada no computa");
    assert_eq!(emitidas["sumas"]["base_imponible"], "3300.00");
    assert_eq!(emitidas["sumas"]["cuota_iva"], "671.00");
    assert_eq!(emitidas["sumas"]["retencion"], "300.00");
    assert_eq!(emitidas["por_tipo"][0]["base"], "3100.00");
    assert_eq!(emitidas["por_tipo"][1]["cuota_iva"], "20.00");

    let recibidas = s.ok("fiscal_libro_recibidas", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!(recibidas["sumas"]["documentos"], 5);
    assert_eq!(recibidas["sumas"]["base_imponible"], "5250.00");
    assert_eq!(recibidas["no_deducible"], "121.00");
    assert_eq!(s.ok("fiscal_libro_emitidas", json!({"ejercicio": 2026, "periodo": "2T"})).await["sumas"]["documentos"], 0);
}

#[tokio::test]
async fn modelo_303_con_bienes_de_inversion_y_compensacion() {
    let (s, _) = escenario().await;
    let m = s.ok("fiscal_modelo_303", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!(m["devengado"], json!([
        {"tipo": "21", "base": "3100.00", "cuota": "651.00"},
        {"tipo": "10", "base": "200.00", "cuota": "20.00"}
    ]));
    assert_eq!(m["total_devengado"], "671.00");
    assert_eq!(m["deducible_corrientes"]["base"], "1500.00");
    assert_eq!(m["deducible_corrientes"]["cuota"], "315.00");
    assert_eq!(m["deducible_bienes_inversion"]["cuota"], "766.50");
    assert_eq!(m["total_deducir"], "1081.50");
    assert_eq!(m["resultado"], "-410.50");
    assert_eq!(m["a_compensar"], "410.50");

    let sin_tiques = s.ok("fiscal_modelo_303", json!({"ejercicio": 2026, "periodo": "1T", "opciones": {"computar_tiques": false}})).await;
    assert_eq!(sin_tiques["total_devengado"], "650.00");

    // 2T: una venta de 1000 al 21 % absorbe 210 de los 410,50 pendientes.
    crear(&s, json!({"tipo": "factura", "fecha": "2026-04-10", "tercero": {"id": 1}, "lineas": [linea("1000", "21")]})).await;
    let guardada = s.ok("fiscal_guardar_303", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!(guardada["a_compensar"], "410.50");
    let m2 = s.ok("fiscal_modelo_303", json!({"ejercicio": 2026, "periodo": "2T"})).await;
    assert_eq!((m2["compensar_pendiente"].as_str(), m2["compensar_aplicado"].as_str()), (Some("410.50"), Some("210.00")));
    assert_eq!((m2["resultado"].as_str(), m2["a_compensar"].as_str()), (Some("0.00"), Some("200.50")));
    assert_eq!(s.ok("fiscal_liquidaciones", json!({"ejercicio": 2026})).await["total"], 1);
    s.ok("fiscal_borrar_liquidacion", json!({"modelo": "303", "ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!(s.error("fiscal_guardar_303", json!({"ejercicio": 2026, "periodo": "0A"})).await["tipo"], "no_permitido");
}

#[tokio::test]
async fn modelo_130_acumulado_con_amortizaciones() {
    let (s, _) = escenario().await;
    let m = s.ok("fiscal_modelo_130", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    // Ingresos 3300; gastos 1500 + amortización 3650 × 10 % × 90 / 365 = 90.
    assert_eq!(m["ingresos"], "3300.00");
    assert_eq!(m["gastos_facturas"], "1500.00");
    assert_eq!(m["amortizaciones"], "90.00");
    assert_eq!(m["rendimiento"], "1710.00");
    assert_eq!(m["cuota"], "342.00");
    assert_eq!(m["retenciones"], "300.00");
    assert_eq!(m["resultado"], "42.00");

    crear(&s, json!({"tipo": "factura", "fecha": "2026-04-10", "tercero": {"id": 1}, "lineas": [linea("1000", "21")]})).await;
    // 2T acumulado: 4300 − (1500 + 181 días de amortización = 181) = 2619 → 523,80 − 42 − 300.
    let m2 = s.ok("fiscal_modelo_130", json!({"ejercicio": 2026, "periodo": "2T"})).await;
    assert_eq!(m2["amortizaciones"], "181.00");
    assert_eq!(m2["cuota"], "523.80");
    assert_eq!(m2["pagos_anteriores"], "42.00");
    assert_eq!(m2["resultado"], "181.80");
    assert_eq!(s.error("fiscal_modelo_130", json!({"ejercicio": 2026, "periodo": "0A"})).await["tipo"], "no_permitido");
}

#[tokio::test]
async fn retenciones_111_115_180_y_190() {
    let (s, _) = escenario().await;
    let m111 = s.ok("fiscal_modelo_111", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!(m111["trabajo"]["perceptores"], 0);
    assert_eq!(m111["actividades"], json!({"perceptores": 1, "base": "300.00", "retenciones": "45.00"}));
    assert_eq!(m111["a_ingresar"], "45.00");
    let m115 = s.ok("fiscal_modelo_115", json!({"ejercicio": 2026, "periodo": "1T"})).await;
    assert_eq!(m115["arrendamientos"], json!({"perceptores": 1, "base": "800.00", "retenciones": "152.00"}));

    let m190 = s.ok("fiscal_modelo_190", json!({"ejercicio": 2026})).await;
    assert_eq!(m190["perceptores"][0]["clave"], "G");
    assert_eq!(m190["total_retenciones"], "45.00");
    assert_eq!(m190["trimestres"], json!(["45.00", "0", "0", "0"]));
    let m180 = s.ok("fiscal_modelo_180", json!({"ejercicio": 2026})).await;
    assert_eq!(m180["perceptores"][0]["nif"], "11111111H");
    assert_eq!(m180["total_base"], "800.00");
}

#[tokio::test]
async fn modelo_347_y_terceros_que_superan() {
    let (s, _) = escenario().await;
    crear(&s, json!({"tipo": "factura", "fecha": "2026-04-10", "tercero": {"id": 1}, "lineas": [linea("1000", "21")]})).await;
    crear(&s, json!({"tipo": "factura", "fecha": "2026-07-01", "tercero": {"id": 1}, "lineas": [linea("1000", "21")]})).await;
    let m = s.ok("fiscal_modelo_347", json!({"ejercicio": 2026})).await;
    // Cliente 1: 1430 + 1210 + 1210 (la factura con retención y el tique no cuentan).
    let declarados = m["declarados"].as_array().unwrap();
    assert_eq!(declarados.len(), 2);
    assert_eq!(declarados[0]["nif"], "75546719E");
    assert_eq!(declarados[0]["clave"], "B");
    assert_eq!(declarados[0]["importe"], "3850.00");
    assert_eq!(declarados[0]["trimestres"], json!(["1430.00", "1210.00", "1210.00", "0"]));
    assert_eq!(declarados[1]["nif"], "B44444444");
    assert_eq!(declarados[1]["clave"], "A");
    assert_eq!(declarados[1]["importe"], "4416.50");

    let superan = s.ok("fiscal_terceros_superan", json!({"desde": "2026-01-01", "hasta": "2026-03-31", "umbral": "500"})).await;
    let nifs: Vec<_> = superan["elementos"].as_array().unwrap().iter().map(|t| t["nif"].as_str().unwrap()).collect();
    // Con retenciones incluidas: cliente 1 (1430 + 2120 + 300 retenidos), máquina y casero (968); suministros (484) no.
    assert_eq!(nifs, ["75546719E", "B44444444", "11111111H"]);
}

#[tokio::test]
async fn modelo_390_resumen_anual() {
    let (s, _) = escenario().await;
    crear(&s, json!({"tipo": "factura", "fecha": "2026-07-01", "tercero": {"id": 1}, "lineas": [linea("1000", "21")]})).await;
    let m = s.ok("fiscal_modelo_390", json!({"ejercicio": 2026})).await;
    assert_eq!(m["volumen_operaciones"], "4300.00");
    assert_eq!(m["anual"]["total_devengado"], "881.00");
    assert_eq!(m["anual"]["total_deducir"], "1081.50");
    assert_eq!(m["anual"]["resultado"], "-200.50");
    let resultados: Vec<_> = m["trimestres"].as_array().unwrap().iter().map(|t| t["resultado"].as_str().unwrap().to_string()).collect();
    assert_eq!(resultados, ["-410.50", "0", "0.00", "0"]);
}

#[tokio::test]
async fn bienes_de_inversion_cuadro_y_libro() {
    let (s, _) = escenario().await;
    let bienes = s.ok("fiscal_bienes_listar", json!({})).await;
    assert_eq!(bienes["total"], 1);
    let bien = &bienes["elementos"][0];
    assert_eq!(bien["proveedor"], "Informática SL", "se completa desde el gasto de origen");
    let cuadro = s.ok("fiscal_bienes_cuadro", json!({"id": bien["id"]})).await;
    assert_eq!(cuadro["filas"].as_array().unwrap().len(), 10);
    assert_eq!(cuadro["filas"][0]["cuota"], "365.00");
    let libro = s.ok("fiscal_libro_bienes", json!({"ejercicio": 2026})).await;
    assert_eq!(libro["sumas"]["amortizacion_ejercicio"], "365.00");
    assert_eq!(libro["sumas"]["pendiente"], "3285.00");

    // Otro bien sin gasto de origen con vida útil de 4 años, en uso desde el 1 de julio.
    let mesa = s
        .ok("fiscal_bienes_crear", json!({"datos": {"descripcion": "Mesa", "fecha_adquisicion": "2026-06-15",
            "fecha_inicio_uso": "2026-07-01", "valor_adquisicion": "1000", "iva": "21", "anios": 4}}))
        .await;
    assert_eq!(mesa["porcentaje_anual"], "25");
    // 250 × 184 / 365 = 126,03.
    let cuadro = s.ok("fiscal_bienes_cuadro", json!({"id": mesa["id"]})).await;
    assert_eq!(cuadro["filas"][0]["cuota"], "126.03");
    // Su IVA (210) entra en el 303 del 2T, fecha de adquisición.
    let m = s.ok("fiscal_modelo_303", json!({"ejercicio": 2026, "periodo": "2T"})).await;
    assert_eq!(m["deducible_bienes_inversion"]["cuota"], "210.00");

    let baja = s
        .ok("fiscal_bienes_actualizar", json!({"id": mesa["id"], "datos": {"descripcion": "Mesa", "fecha_adquisicion": "2026-06-15",
            "fecha_inicio_uso": "2026-07-01", "valor_adquisicion": "1000", "iva": "21", "anios": 4,
            "fecha_baja": "2026-12-31", "importe_venta": "900"}}))
        .await;
    assert_eq!(baja["fecha_baja"], "2026-12-31");
    assert_eq!(s.ok("fiscal_bienes_cuadro", json!({"id": mesa["id"]})).await["variacion_patrimonial"], "26.03");
    s.ok("fiscal_bienes_borrar", json!({"id": mesa["id"]})).await;
    assert_eq!(s.error("fiscal_bienes_obtener", json!({"id": mesa["id"]})).await["tipo"], "no_encontrado");
    let e = s.error("fiscal_bienes_crear", json!({"datos": {"descripcion": "", "fecha_adquisicion": "2026-01-01", "valor_adquisicion": "0"}})).await;
    assert_eq!(e["tipo"], "validacion");
}

#[tokio::test]
async fn reordenar_gastos_por_fecha() {
    let (s, gastos) = escenario().await;
    let simulados = s.ok("fiscal_reordenar_gastos", json!({"ejercicio": 2026, "simular": true})).await;
    assert_eq!(simulados["total"], 5);
    assert_eq!(simulados["elementos"][0], json!({"id": gastos[4], "anterior": "2600005", "nuevo": "2600001"}));
    s.ok("fiscal_reordenar_gastos", json!({"ejercicio": 2026})).await;
    let maquina = s.ok("documentos_obtener", json!({"id": gastos[4]})).await;
    assert_eq!((maquina["numero"].as_u64(), maquina["referencia_externa"].as_str()), (Some(1), Some("FP-2026-01-01")));
    assert_eq!(s.ok("documentos_obtener", json!({"id": gastos[3]})).await["numero"], 5);
    let facturas = s.ok("documentos_listar", json!({"tipo": "factura"})).await;
    let numeros: Vec<_> = facturas["elementos"].as_array().unwrap().iter().map(|f| f["numero"].as_u64().unwrap()).collect();
    assert_eq!(numeros, [3, 2, 1], "las facturas no se tocan");
    assert_eq!(s.ok("fiscal_reordenar_gastos", json!({"ejercicio": 2026})).await["total"], 0);
}

#[tokio::test]
async fn exportar_libros_a_csv() {
    let (s, _) = escenario().await;
    let directorio = tempfile::tempdir().unwrap();
    let ruta = directorio.path().join("emitidas.csv");
    let r = s
        .ok("fiscal_exportar_libro", json!({"tipo": "libro_emitidas", "ejercicio": 2026, "periodo": "1T", "ruta": ruta.to_str().unwrap()}))
        .await;
    assert_eq!(r["nombre"], "libro-emitidas-2026-1T.csv");
    assert_eq!(r["filas"], 4);
    let texto = std::fs::read_to_string(&ruta).unwrap();
    assert!(texto.contains("15/01/2026;;;2600001;Factura;75546719E;Cliente 1;1000,00;21;210,00;0;0,00;0;0,00;1430,00\r\n"));
    assert!(texto.contains("10/02/2026;;;2600002;Factura;75546719E;Cliente 1;2000,00;21;420,00;0;0,00;15;300,00;2120,00\r\n"));

    let recibidas = s.ok("fiscal_exportar_libro", json!({"tipo": "libro_recibidas", "ejercicio": 2026, "periodo": "1T"})).await;
    assert!(recibidas["contenido"].as_str().unwrap().contains(";FP-2026-02-01;11111111H;Casero;Alquileres;Sí;800,00;21;168,00;0;0,00;19;152,00;816,00"));
    let contable = s.ok("fiscal_exportar_libro", json!({"tipo": "contable_recibidas", "ejercicio": 2026})).await;
    let cabecera = contable["contenido"].as_str().unwrap().lines().next().unwrap().to_string();
    assert!(cabecera.ends_with("Base IVA 21 %;Cuota IVA 21 %;Retención 19 %;Retención 15 %;Total"), "{cabecera}");
    let bienes = s.ok("fiscal_exportar_libro", json!({"tipo": "libro_bienes", "ejercicio": 2026})).await;
    assert!(bienes["contenido"].as_str().unwrap().contains("Máquina;FP-2026-01-01;Informática SL;01/01/2026"));
}

#[tokio::test]
async fn ficheros_de_presentacion_de_los_modelos_anuales() {
    let (s, _) = escenario().await;
    let directorio = tempfile::tempdir().unwrap();
    let ruta = directorio.path().join("347.txt");
    let r = s.ok("fiscal_fichero_modelo", json!({"modelo": "modelo_347", "ejercicio": 2026, "ruta": ruta.to_str().unwrap(),
        "opciones": {"telefono": "600112233", "contacto": "Ana"}})).await;
    assert_eq!((r["nombre"].as_str(), r["registros"].as_u64()), (Some("modelo-347-2026.txt"), Some(2)));
    let bytes = std::fs::read(&ruta).unwrap();
    assert_eq!(bytes.len(), 2 * 502, "dos registros de 500 posiciones con CR LF");
    let texto = String::from_utf8(bytes).unwrap();
    // Informática SL: 3650 + 21 % = 4416,50 en adquisiciones (clave A), todo en el 1T.
    let declarado = texto.lines().nth(1).unwrap();
    assert_eq!(&declarado[17..26], "B44444444");
    assert_eq!(&declarado[81..98], "A 000000000441650");
    assert_eq!(&texto[58..67], "600112233");

    let r190 = s.ok("fiscal_fichero_modelo", json!({"modelo": "modelo_190", "ejercicio": 2026})).await;
    let gestor = r190["contenido"].as_str().unwrap().lines().nth(1).unwrap().to_string();
    assert_eq!(&gestor[77..107], "G01 00000000300000000000004500");
    let r180 = s.ok("fiscal_fichero_modelo", json!({"modelo": "modelo_180", "ejercicio": 2026})).await;
    assert_eq!(r180["registros"], 2);
    assert!(r180["avisos"].as_array().unwrap().iter().any(|a| a.as_str().unwrap().contains("inmueble")));
    let r390 = s.ok("fiscal_fichero_modelo", json!({"modelo": "modelo_390", "ejercicio": 2026})).await;
    assert!(r390["contenido"].as_str().unwrap().starts_with("<T390020260A0000>"));
}

#[tokio::test]
async fn pdf_de_libros_y_modelos() {
    let (s, _) = escenario().await;
    let directorio = tempfile::tempdir().unwrap();
    for (impreso, periodo) in [("libro_emitidas", "1T"), ("libro_bienes", "0A"), ("modelo_303", "1T"), ("modelo_347", "0A"), ("modelo_190", "0A")] {
        let ruta = directorio.path().join(format!("{impreso}.pdf"));
        let r = s.ok("fiscal_imprimir", json!({"impreso": impreso, "ejercicio": 2026, "periodo": periodo, "ruta": ruta.to_str().unwrap()})).await;
        assert!(std::fs::read(&ruta).unwrap().starts_with(b"%PDF"), "{impreso}");
        assert!(r["bytes"].as_u64().unwrap() > 1000);
    }
}

#[tokio::test]
async fn herramientas_fiscales_publicadas() {
    let s = comun::con_empresa().await;
    let nombres = s.herramientas().await;
    for h in ["fiscal_modelo_303", "fiscal_modelo_130", "fiscal_modelo_111", "fiscal_modelo_115", "fiscal_modelo_347",
        "fiscal_modelo_390", "fiscal_modelo_180", "fiscal_modelo_190", "fiscal_bienes_crear", "fiscal_exportar_libro",
        "fiscal_fichero_modelo", "fiscal_imprimir"] {
        assert!(nombres.iter().any(|n| n == h), "falta {h}");
    }
}
