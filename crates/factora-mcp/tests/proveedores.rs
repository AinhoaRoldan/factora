mod comun;

use serde_json::json;

#[tokio::test]
async fn ciclo_de_proveedores_y_gasto_con_sus_condiciones() {
    let s = comun::con_empresa().await;
    let p = s
        .ok("proveedores_crear", json!({"datos": {"nombre": "Asesoría López", "nif": "b12345674",
            "iban": "ES91 2100 0418 4502 0005 1332", "retencion": "15"}}))
        .await;
    assert_eq!((p["codigo"].as_str(), p["nif"].as_str()), (Some("000001"), Some("B12345674")));
    assert_eq!(p["iban"], "ES9121000418450200051332");
    let id = p["id"].as_i64().unwrap();

    let e = s.error("proveedores_crear", json!({"datos": {"nombre": "Mal", "iban": "ES9121000418450200051333"}})).await;
    assert_eq!(e["errores"][0]["campo"], "iban");
    assert_eq!(s.ok("proveedores_siguiente_codigo", json!({})).await["codigo"], "000002");
    assert_eq!(s.ok("proveedores_listar", json!({"filtro": "lópez"})).await["total"], 1);

    let propuesta = s.ok("documentos_propuesta_proveedor", json!({"proveedor_id": id})).await;
    assert_eq!(propuesta["condiciones"]["retencion"], "15");
    assert_eq!(propuesta["condiciones"]["recargo_equivalencia"], false);

    let gasto = s
        .ok("documentos_crear", json!({"datos": {"tipo": "gasto", "fecha": "2026-10-20", "tercero": {"id": id},
            "referencia_externa": "A-77", "condiciones": propuesta["condiciones"],
            "lineas": [{"descripcion": "Asesoría", "cantidad": "1", "precio": "100", "iva": "21"}]}}))
        .await;
    assert_eq!(gasto["tercero"]["nombre"], "Asesoría López");
    assert_eq!(gasto["totales"]["total"], "106.00");

    let mut cambio = p.clone();
    cambio["telefono"] = json!("959 000 000");
    assert_eq!(s.ok("proveedores_actualizar", json!({"id": id, "datos": cambio})).await["telefono"], "959 000 000");
    s.ok("proveedores_borrar", json!({"id": id})).await;
    assert_eq!(s.error("proveedores_obtener", json!({"id": id})).await["tipo"], "no_encontrado");
}

#[tokio::test]
async fn empresa_en_recargo_recibe_recargo_de_sus_proveedores() {
    let s = comun::con_empresa().await;
    let mut empresa = s.ok("empresa_obtener", json!({})).await;
    empresa["recargo_equivalencia"] = json!(true);
    s.ok("empresa_actualizar", json!({"datos": empresa})).await;
    let p = s.ok("proveedores_crear", json!({"datos": {"nombre": "Mayorista"}})).await;
    let propuesta = s.ok("documentos_propuesta_proveedor", json!({"proveedor_id": p["id"]})).await;
    assert_eq!(propuesta["condiciones"]["recargo_equivalencia"], true);
}
