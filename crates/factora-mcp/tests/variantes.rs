mod comun;

use serde_json::{Value, json};

async fn articulo(s: &comun::Sesion, codigo: &str, descripcion: &str) -> i64 {
    s.ok("articulos_crear", json!({"datos": {"codigo": codigo, "descripcion": descripcion, "familia": "Ropa", "precio_compra": "5"}}))
        .await["id"]
        .as_i64()
        .unwrap()
}

fn linea(id: i64, codigo: &str, extra: Value) -> Value {
    let mut l = json!({"articulo_id": id, "codigo": codigo, "descripcion": codigo, "cantidad": "1", "precio": "10", "iva": "21"});
    l.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    l
}

#[tokio::test]
async fn tallas_y_colores_de_punta_a_punta() {
    let s = comun::con_empresa().await;
    let herramientas = s.herramientas().await;
    for h in ["tallas_listar", "colores_guardar", "variantes_articulo_guardar", "variantes_codigo_leer", "variantes_existencias"] {
        assert!(herramientas.contains(&h.to_string()), "{h}");
    }

    // Listas predefinidas de FactuCont; la empresa no las usa por omisión.
    let config = s.ok("variantes_configuracion", json!({})).await;
    assert_eq!((config["usar_tallas"].as_bool(), config["tallas"].as_array().unwrap().len()), (Some(false), 61));
    assert_eq!(s.ok("colores_listar", json!({})).await["total"], 41);
    let id = articulo(&s, "826710", "Camisa").await;
    let combinacion = json!({"tallas": ["38", "40"], "colores": ["Granate"],
        "combinaciones": [{"talla": "38", "color": "Granate", "existencias_iniciales": "10", "existencias_minimas": "3"}]});
    assert_eq!(s.error("variantes_articulo_guardar", json!({"articulo_id": id, "variantes": combinacion})).await["tipo"], "no_permitido");

    s.ok("variantes_activar", json!({"usar_tallas": true, "usar_colores": true})).await;
    let mut tallas = s.ok("tallas_listar", json!({})).await["elementos"].clone();
    tallas.as_array_mut().unwrap().push(json!({"nombre": "xs", "codigo": "90"}));
    assert_eq!(s.ok("tallas_guardar", json!({"tallas": tallas})).await["total"], 62);
    let e = s.error("tallas_guardar", json!({"tallas": [{"nombre": "XXXXL"}]})).await;
    assert_eq!(e["errores"][0]["campo"], "tallas");

    let v = s.ok("variantes_articulo_guardar", json!({"articulo_id": id, "variantes": combinacion})).await;
    assert_eq!(v["combinaciones"].as_array().unwrap().len(), 2);
    assert_eq!(s.ok("articulos_obtener", json!({"id": id})).await["existencias"], "10");
    let e = s.error("colores_guardar", json!({"colores": [{"nombre": "Azul", "principal": "#0000FF"}]})).await;
    assert!(e["errores"][0]["mensaje"].as_str().unwrap().contains("Granate"), "{e}");

    // Venta con talla y color; la regla rechaza combinaciones que no están en uso.
    s.ok("clientes_crear", json!({"datos": {"nombre": "Ana", "nif": "75546719E"}})).await;
    let venta = |l: Value| json!({"datos": {"tipo": "albaran", "fecha": "2026-10-01", "tercero": {"id": 1}, "lineas": [l]}});
    let doc = s.ok("documentos_crear", venta(linea(id, "826710", json!({"talla": "38", "color": "Granate", "cantidad": "4"})))).await;
    assert_eq!((doc["lineas"][0]["talla"].as_str(), doc["lineas"][0]["color"].as_str()), (Some("38"), Some("Granate")));
    let e = s.error("documentos_crear", venta(linea(id, "826710", json!({"talla": "42", "color": "Granate"})))).await;
    assert!(e["errores"][0]["mensaje"].as_str().unwrap().contains("no tiene la combinación"), "{e}");

    let existencias = s.ok("variantes_existencias", json!({"articulo_id": id})).await;
    assert_eq!(existencias["elementos"][0]["existencias"], "6");
    assert_eq!(s.ok("variantes_existencias", json!({"bajo_minimos": true})).await["total"], 0);
    assert_eq!(s.ok("articulos_obtener", json!({"id": id})).await["existencias"], "6", "el total sigue cuadrando");

    // Código de barras compuesto (patrón Estándar AAAAAAAATTCC) y lectura con el lector.
    let codigo = s.ok("variantes_codigo_componer", json!({"articulo_id": id, "talla": "40", "color": "Granate"})).await["codigo"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(codigo.starts_with("008267104026"), "{codigo}");
    let leido = s.ok("variantes_codigo_leer", json!({"codigo": codigo})).await;
    assert_eq!((leido["lectura"]["talla"].as_str(), leido["lectura"]["color"].as_str()), (Some("40"), Some("Granate")));
    assert_eq!(s.ok("variantes_codigo_leer", json!({"codigo": "999"})).await["encontrado"], false);

    // Informes del catálogo.
    let informe = s.ok("informes_generar", json!({"solicitud": {"informe": "existencias_variantes", "familia": "ropa"}})).await;
    assert_eq!(informe["filas"][0], json!(["826710", "Camisa", "38", "Granate", "6", "3"]));
    let consumo = s.ok("informes_generar", json!({"solicitud": {"informe": "consumo_variantes"}})).await;
    assert_eq!(consumo["filas"][0][5], "4");
}

#[tokio::test]
async fn lotes_caducidades_y_trazar_un_lote() {
    let s = comun::con_empresa().await;
    let id = articulo(&s, "LECHE", "Leche entera").await;
    assert_eq!(s.error("lotes_trazabilidad_articulo", json!({"articulo_id": id, "activa": true})).await["tipo"], "no_permitido");
    s.ok("variantes_activar", json!({"usar_trazabilidad": true})).await;
    assert_eq!(s.ok("lotes_trazabilidad_articulo", json!({"articulo_id": id, "activa": true})).await["activa"], true);
    assert_eq!(s.ok("lotes_trazabilidad_articulo", json!({"articulo_id": id})).await["activa"], true);
    assert_eq!(s.ok("lotes_siguiente", json!({"articulo_id": id})).await["codigo"], "AA-0000");

    // Compra al proveedor: da entrada al lote con su caducidad.
    s.ok("proveedores_crear", json!({"datos": {"nombre": "Granja Sur", "nif": "B12345674"}})).await;
    let gasto = json!({"datos": {"tipo": "gasto", "fecha": "2026-10-01", "tercero": {"id": 1}, "referencia_externa": "G-7",
        "lineas": [linea(id, "LECHE", json!({"cantidad": "100", "lote": "AA-0000", "caducidad": "2026-11-05"}))]}});
    s.ok("documentos_crear", gasto).await;
    s.ok("lotes_guardar", json!({"lote": {"articulo_id": id, "lote": "fab-1", "caducidad": "2026-10-10", "existencias_iniciales": "5"}}))
        .await;

    // Ventas a dos clientes del lote; un lote inexistente no se puede vender.
    for (nombre, nif, cantidad) in [("Bar Pepe", "75546719E", "30"), ("Hotel Sol", "12345671F", "20")] {
        let cliente = s.ok("clientes_crear", json!({"datos": {"nombre": nombre, "nif": nif}})).await["id"].as_i64().unwrap();
        s.ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-10-15", "tercero": {"id": cliente},
            "lineas": [linea(id, "LECHE", json!({"cantidad": cantidad, "lote": "AA-0000"}))]}}))
            .await;
    }
    let e = s
        .error("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-10-15", "tercero": {"id": 1},
            "lineas": [linea(id, "LECHE", json!({"lote": "NO-1"}))]}}))
        .await;
    assert!(e["errores"][0]["mensaje"].as_str().unwrap().contains("no tiene el lote NO-1"), "{e}");

    let lotes = s.ok("lotes_listar", json!({"articulo_id": id})).await;
    assert_eq!(lotes["total"], 2);
    assert_eq!((lotes["elementos"][0]["lote"].as_str(), lotes["elementos"][0]["existencias"].as_str()), (Some("AA-0000"), Some("50")));
    assert_eq!(lotes["elementos"][1]["lote"], "FAB-1");
    assert_eq!(s.ok("articulos_obtener", json!({"id": id})).await["existencias"], "55");

    // Selector de lotes de las ventas: con existencias, primero el que caduca antes y los caducados al final.
    let disponibles = s.ok("lotes_disponibles", json!({"articulo_id": id})).await;
    let orden: Vec<_> = disponibles["elementos"].as_array().unwrap().iter().map(|l| l["lote"].as_str().unwrap().to_string()).collect();
    let fab_caducado = disponibles["elementos"][1]["estado"] == "caducado" || disponibles["elementos"][0]["estado"] == "caducado";
    assert_eq!(orden, if fab_caducado { ["AA-0000", "FAB-1"] } else { ["FAB-1", "AA-0000"] }, "{disponibles}");

    let caducan = s.ok("lotes_caducidades", json!({"hasta": "2026-10-31"})).await;
    assert_eq!(caducan["total"], 1);
    assert_eq!(caducan["elementos"][0]["lote"], "FAB-1");
    assert_eq!(s.ok("lotes_caducidades", json!({"hasta": "2026-12-31"})).await["total"], 2);

    let traza = s.ok("trazar_lote", json!({"codigo": "LECHE", "lote": "AA-0000"})).await;
    let quien: Vec<_> = traza["movimientos"].as_array().unwrap().iter().map(|m| (m["tercero"].clone(), m["cantidad"].clone())).collect();
    assert_eq!(quien, [(json!("Granja Sur"), json!("100")), (json!("Bar Pepe"), json!("-30")), (json!("Hotel Sol"), json!("-20"))]);
    assert_eq!((traza["entradas"].as_str(), traza["salidas"].as_str(), traza["caducidad"].as_str()), (Some("100"), Some("50"), Some("2026-11-05")));

    let informe = s.ok("informes_generar", json!({"solicitud": {"informe": "trazar_lote", "codigo": "LECHE", "lote": "AA-0000"}})).await;
    assert_eq!(informe["filas"].as_array().unwrap().len(), 3);
    let caducidad = s.ok("informes_generar", json!({"solicitud": {"informe": "caducidad_lotes", "hasta": "2026-12-31"}})).await;
    assert_eq!(caducidad["filas"].as_array().unwrap().len(), 2);
    assert_eq!(s.ok("informes_generar", json!({"solicitud": {"informe": "existencias_lotes", "codigo": "LECHE"}})).await["filas"][0][4], "50");

    s.ok("lotes_borrar", json!({"articulo_id": id, "lote": "FAB-1"})).await;
    assert_eq!(s.ok("lotes_listar", json!({})).await["total"], 1);
}
