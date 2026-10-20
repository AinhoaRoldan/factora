mod comun;

use serde_json::json;

#[tokio::test]
async fn agentes_y_clientes_con_agente_y_ruta() {
    let s = comun::con_empresa().await;
    let a = s.ok("agentes_crear", json!({"datos": {"nombre": "Ana", "comision": "5", "rutas": ["Norte", " norte", "Sur"]}})).await;
    assert_eq!(a["codigo"], "001");
    assert_eq!(a["rutas"], json!(["Norte", "Sur"]));
    let id = a["id"].as_i64().unwrap();
    assert_eq!(s.ok("agentes_siguiente_codigo", json!({})).await["codigo"], "002");
    assert_eq!(s.ok("agentes_listar", json!({"filtro": "an"})).await["total"], 1);

    let c = s.ok("clientes_crear", json!({"datos": {"nombre": "Bar Pepe", "agente_id": id, "comision": "5", "ruta": "Norte"}})).await;
    assert_eq!((c["agente_id"].as_i64(), c["ruta"].as_str()), (Some(id), Some("Norte")));
    let e = s.error("clientes_crear", json!({"datos": {"nombre": "Otro", "agente_id": 99}})).await;
    assert_eq!(e["errores"][0]["campo"], "agente_id");

    let mut cambio = a.clone();
    cambio["comision"] = json!("6.5");
    assert_eq!(s.ok("agentes_actualizar", json!({"id": id, "datos": cambio})).await["comision"], "6.5");
    assert_eq!(s.ok("agentes_obtener", json!({"id": id})).await["comision"], "6.5");

    s.ok("agentes_borrar", json!({"id": id})).await;
    assert_eq!(s.ok("clientes_obtener", json!({"id": c["id"]})).await["agente_id"], json!(null), "el cliente queda sin agente");
}
