mod comun;

use serde_json::json;

#[tokio::test]
async fn formas_de_pago_de_factucont_y_editables() {
    let s = comun::con_empresa().await;
    let formas = s.ok("formas_pago_listar", json!({})).await;
    let nombres: Vec<_> = formas["elementos"].as_array().unwrap().iter().map(|f| f["nombre"].as_str().unwrap().to_string()).collect();
    assert_eq!(nombres, ["Contado", "30 días", "60 días", "90 días", "30/60 días", "30/60/90 días", "4 meses", "5 meses", "6 meses"]);

    let f = s.ok("formas_pago_crear", json!({"forma": {"nombre": "15/45", "vencimientos": []}})).await;
    assert_eq!(f["vencimientos"], json!([{"unidad": "dias", "cantidad": 15}, {"unidad": "dias", "cantidad": 45}]));
    let e = s.error("formas_pago_crear", json!({"forma": {"nombre": "contado", "vencimientos": []}})).await;
    assert_eq!(e["tipo"], "duplicado");

    let cambiada = s
        .ok("formas_pago_actualizar", json!({"id": f["id"], "forma": {"nombre": "A 20 días", "vencimientos": [{"unidad": "dias", "cantidad": 20}]}}))
        .await;
    assert_eq!(cambiada["nombre"], "A 20 días");
    assert_eq!(s.ok("formas_pago_obtener", json!({"id": f["id"]})).await["vencimientos"][0]["cantidad"], 20);

    // La forma del catálogo sirve tal cual para generar los plazos de un documento.
    let treinta_sesenta = &formas["elementos"][4];
    let plazos = s.ok("plazos_generar", json!({"importe": "100", "fecha": "2026-10-20", "forma_pago": {"nombre": treinta_sesenta["nombre"], "vencimientos": treinta_sesenta["vencimientos"]}})).await;
    assert_eq!(plazos["elementos"][1]["vencimiento"], "2026-12-20");

    s.ok("formas_pago_borrar", json!({"id": f["id"]})).await;
    assert_eq!(s.error("formas_pago_obtener", json!({"id": f["id"]})).await["tipo"], "no_encontrado");
}

#[tokio::test]
async fn listas_de_familias_y_rutas() {
    let s = comun::con_empresa().await;
    assert_eq!(s.ok("listas_obtener", json!({"lista": "familias"})).await["total"], 0);
    let guardada = s.ok("listas_guardar", json!({"lista": "familias", "valores": ["Tornillería ", "tornillería", "", "Pinturas"]})).await;
    assert_eq!(guardada["elementos"], json!(["Tornillería", "Pinturas"]));
    s.ok("listas_guardar", json!({"lista": "rutas", "valores": ["Norte"]})).await;
    assert_eq!(s.ok("listas_obtener", json!({"lista": "familias"})).await["total"], 2);
    assert_eq!(s.ok("listas_obtener", json!({"lista": "rutas"})).await["elementos"], json!(["Norte"]));
    assert_eq!(s.llamar("listas_obtener", json!({"lista": "colores"})).await.is_error, Some(true), "lista desconocida");
}
