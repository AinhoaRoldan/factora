mod comun;

use serde_json::json;

async fn con_articulos() -> comun::Sesion {
    let s = comun::con_empresa().await;
    for (codigo, familia) in [("A1", "Tornillería"), ("A2", "Tornillería"), ("B1", "Pinturas")] {
        s.ok("articulos_crear", json!({"datos": {"codigo": codigo, "descripcion": codigo, "familia": familia,
            "precio_compra": "10.00", "existencias_iniciales": "5",
            "tarifas": [{"margen": "50", "precio": "0"}, {"precio": "20.00"}, {}]}}))
            .await;
    }
    s
}

#[tokio::test]
async fn modificacion_automatica_de_precios() {
    let s = con_articulos().await;
    let modificacion = json!({"seleccion": {"familia": "Tornillería"}, "precio": "compra", "variacion": {"tipo": "porcentaje", "valor": "10"}});
    let simulacion = s.ok("editar_precios", json!({"modificacion": modificacion})).await;
    assert_eq!(simulacion["total"], 2);
    assert_eq!((simulacion["elementos"][0]["antes"].as_str(), simulacion["elementos"][0]["despues"].as_str()), (Some("10.00"), Some("11.00")));
    assert_eq!(s.ok("articulos_obtener", json!({"id": 1})).await["precio_compra"], "10.00", "simular no guarda");

    s.ok("editar_precios", json!({"modificacion": modificacion, "aplicar": true})).await;
    let a1 = s.ok("articulos_obtener", json!({"id": 1})).await;
    assert_eq!((a1["precio_compra"].as_str(), a1["tarifas"][0]["precio"].as_str()), (Some("11.00"), Some("16.50")));

    let por_rango = json!({"seleccion": {"codigo_desde": "B", "codigo_hasta": "B9"}, "precio": "tarifa2", "variacion": {"tipo": "importe", "valor": "-2.5"}});
    let r = s.ok("editar_precios", json!({"modificacion": por_rango, "aplicar": true})).await;
    assert_eq!((r["total"].as_u64(), r["elementos"][0]["despues"].as_str()), (Some(1), Some("17.50")));

    let negativo = json!({"precio": "tarifa2", "variacion": {"tipo": "importe", "valor": "-100"}});
    assert_eq!(s.error("editar_precios", json!({"modificacion": negativo, "aplicar": true})).await["tipo"], "validacion");
}

#[tokio::test]
async fn comisiones_agentes_por_ruta_y_existencias_a_cero() {
    let s = con_articulos().await;
    assert_eq!(s.ok("editar_comisiones", json!({"seleccion": {"familia": "pinturas"}, "comision": "3"})).await["afectados"], 1);
    assert_eq!(s.ok("articulos_obtener", json!({"id": 3})).await["comision"], "3");

    let agente = s.ok("agentes_crear", json!({"datos": {"nombre": "Ana", "comision": "4"}})).await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "C1", "ruta": "Norte"}})).await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "C2", "ruta": "Sur"}})).await;
    let r = s.ok("editar_agentes_por_ruta", json!({"ruta": "norte", "agente_id": agente["id"], "copiar_comision": true})).await;
    assert_eq!(r["afectados"], 1);
    let c1 = s.ok("clientes_obtener", json!({"id": 1})).await;
    assert_eq!((c1["agente_id"].as_i64(), c1["comision"].as_str()), (agente["id"].as_i64(), Some("4")));
    assert_eq!(s.ok("clientes_obtener", json!({"id": 2})).await["agente_id"], json!(null));

    s.ok("documentos_crear", json!({"datos": {"tipo": "albaran", "fecha": "2026-10-20", "tercero": {"id": 1},
        "lineas": [{"articulo_id": 1, "descripcion": "A1", "cantidad": "2", "precio": "1", "iva": "21"}]}}))
        .await;
    assert_eq!(s.ok("articulos_obtener", json!({"id": 1})).await["existencias"], "3");
    assert_eq!(s.ok("editar_existencias_a_cero", json!({})).await["afectados"], 3);
    let listado = s.ok("articulos_listar", json!({})).await;
    assert!(listado["elementos"].as_array().unwrap().iter().all(|a| a["existencias"] == "0"));
}
