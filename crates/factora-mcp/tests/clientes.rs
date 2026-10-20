mod comun;

use serde_json::json;

#[tokio::test]
async fn ciclo_completo_de_clientes() {
    let s = comun::con_empresa().await;

    let creado = s.ok("clientes_crear", json!({"datos": {"nombre": "Ferretería Núñez", "nif": "75546719e"}})).await;
    assert_eq!(creado["codigo"], "000001");
    assert_eq!(creado["nif"], "75546719E");
    let id = creado["id"].as_i64().unwrap();

    let error = s.error("clientes_crear", json!({"datos": {"nombre": "Mal", "nif": "75546719A"}})).await;
    assert_eq!(error["tipo"], "validacion");
    assert_eq!(error["errores"][0]["campo"], "nif");

    let mut cambio = creado.clone();
    cambio["telefono"] = json!("959 000 000");
    let actualizado = s.ok("clientes_actualizar", json!({"id": id, "datos": cambio})).await;
    assert_eq!(actualizado["telefono"], "959 000 000");

    assert_eq!(s.ok("clientes_listar", json!({"filtro": "núñez"})).await["total"], 1);
    assert_eq!(s.ok("clientes_siguiente_codigo", json!({})).await["codigo"], "000002");

    s.ok("clientes_borrar", json!({"id": id})).await;
    assert_eq!(s.error("clientes_obtener", json!({"id": id})).await["tipo"], "no_encontrado");
}
