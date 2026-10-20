mod comun;

use serde_json::{Value, json};

fn importados(informe: &Value, elemento: &str) -> u64 {
    informe["importados"].as_array().unwrap().iter().find(|r| r["elemento"] == elemento).unwrap()["importados"].as_u64().unwrap()
}

#[tokio::test]
async fn analiza_e_importa_una_carpeta_de_factucont() {
    let carpeta = tempfile::tempdir().unwrap();
    let raiz = factora_import::muestra::crear(carpeta.path()).unwrap();
    let raiz = raiz.to_str().unwrap();
    let s = comun::sin_empresa().await;

    let analisis = s.ok("importacion_analizar", json!({"carpeta": raiz})).await;
    assert_eq!(analisis["empresas"][0]["nombre"], "ACME");
    assert_eq!(analisis["empresas"][0]["con_clave"], true);
    let tablas = analisis["empresas"][0]["tablas"].as_array().unwrap();
    let ingresos = tablas.iter().find(|t| t["tabla"] == "INGRESO1").unwrap();
    assert_eq!((ingresos["registros"].as_u64(), ingresos["borrados"].as_u64()), (Some(3), Some(1)));

    let informe = s.ok("importacion_ejecutar", json!({"carpeta": raiz, "empresa": "00001"})).await;
    assert_eq!(informe["empresa"]["codigo"], "00001");
    assert_eq!((importados(&informe, "clientes"), importados(&informe, "artículos")), (2, 1));
    assert_eq!((importados(&informe, "facturas"), importados(&informe, "albaranes"), importados(&informe, "tiques")), (3, 2, 2));
    assert_eq!(
        (importados(&informe, "gastos"), importados(&informe, "pedidos a proveedor"), importados(&informe, "presupuestos")),
        (1, 1, 1)
    );
    let omitidos = informe["omitidos"].as_array().unwrap();
    assert!(omitidos.iter().any(|o| o["elemento"] == "artículo ROTO"), "{omitidos:?}");
    assert_eq!(
        informe["descuadres"],
        json!([{"documento": "factura 2600001", "concepto": "base al 21 %", "factucont": "38.21", "factora": "38.20"}])
    );
    let avisos = informe["avisos"].to_string();
    assert!(avisos.contains("Cliente 000002") && avisos.contains("nif"), "el NIF erróneo se descarta: {avisos}");
    assert!(avisos.contains("Bienes de inversión"), "{avisos}");

    // La empresa importada queda abierta, con sus documentos enlazados y sin Veri*factu.
    let empresa = s.ok("empresa_obtener", json!({})).await;
    assert_eq!(
        (empresa["iban"].as_str(), empresa["recargo_equivalencia"].as_bool()),
        (Some("ES3615638328247883653330"), Some(true))
    );
    let facturas = s.ok("documentos_listar", json!({"tipo": "factura"})).await;
    let facturas = facturas["elementos"].as_array().unwrap();
    let numeros: Vec<&str> = facturas.iter().map(|f| f["numero_visible"].as_str().unwrap()).collect();
    assert_eq!(numeros.len(), 3);
    assert!(numeros.contains(&"B/2600001") && numeros.contains(&"2600007"), "{numeros:?}");
    let f7 = facturas.iter().find(|f| f["numero_visible"] == "2600007").unwrap();
    assert_eq!(f7["pendiente"], "80.67");
    assert!(f7["tercero_id"].is_number());
    let albaranes = s.ok("documentos_listar", json!({"tipo": "albaran", "sin_convertir": true})).await;
    assert_eq!(albaranes["total"], 1, "el albarán 2600001 quedó facturado en la 2600001");
    assert_eq!(s.ok("verifactu_registros", json!({})).await["total"], 0);
    let articulos = s.ok("articulos_listar", json!({})).await;
    assert_eq!(articulos["elementos"][0]["existencias"], "90.000");
}

#[tokio::test]
async fn errores_de_importacion() {
    let s = comun::sin_empresa().await;
    let carpeta = tempfile::tempdir().unwrap();
    let e = s.error("importacion_analizar", json!({"carpeta": carpeta.path().to_str().unwrap()})).await;
    assert_eq!(e["tipo"], "validacion");
    let raiz = factora_import::muestra::crear(carpeta.path()).unwrap();
    let raiz = raiz.to_str().unwrap();
    let e = s.error("importacion_ejecutar", json!({"carpeta": raiz, "empresa": "00009"})).await;
    assert_eq!(e["tipo"], "no_encontrado");
    s.ok("importacion_ejecutar", json!({"carpeta": raiz, "empresa": "00001", "codigo_destino": "00005"})).await;
    let e = s.error("importacion_ejecutar", json!({"carpeta": raiz, "empresa": "00001", "codigo_destino": "00005"})).await;
    assert_eq!(e["tipo"], "duplicado");
}
