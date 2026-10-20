mod comun;

use serde_json::{Value, json};

fn tornillo() -> Value {
    json!({
        "codigo": "TOR6", "descripcion": "Tornillo 6 mm", "familia": "Tornillería",
        "precio_compra": "30.05", "iva": "21", "descuento": "5",
        "tarifas": [{"margen": "30", "precio": "0"}, {"margen": null, "precio": "45"}, {}],
        "existencias_iniciales": "100", "existencias_minimas": "20"
    })
}

#[tokio::test]
async fn ficha_de_articulo_con_margenes_y_existencias() {
    let s = comun::con_empresa().await;
    let a = s.ok("articulos_crear", json!({"datos": tornillo()})).await;
    assert_eq!(a["tarifas"][0]["precio"], "39.07", "30,05 al 30 % con los decimales de la compra");
    assert_eq!(a["existencias"], "100");
    let id = a["id"].as_i64().unwrap();

    let e = s.error("articulos_crear", json!({"datos": tornillo()})).await;
    assert_eq!((e["tipo"].as_str(), e["campo"].as_str()), (Some("duplicado"), Some("codigo")));
    let mut mal = tornillo();
    mal["codigo"] = json!("OTRO");
    mal["iva"] = json!("7");
    assert_eq!(s.error("articulos_crear", json!({"datos": mal})).await["errores"][0]["campo"], "iva");

    // Venta de 85 unidades: queda bajo mínimos.
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    let linea = s.ok("documentos_propuesta_linea", json!({"articulo_id": id, "tarifa": 1})).await;
    assert_eq!((linea["precio"].as_str(), linea["descuento"].as_str(), linea["iva"].as_str()), (Some("39.07"), Some("5"), Some("21")));
    let mut linea = linea;
    linea["cantidad"] = json!("85");
    s.ok("documentos_crear", json!({"datos": {"tipo": "albaran", "fecha": "2026-10-20", "tercero": {"id": 1}, "lineas": [linea]}}))
        .await;
    assert_eq!(s.ok("articulos_obtener", json!({"id": id})).await["existencias"], "15");
    let bajo = s.ok("articulos_bajo_minimos", json!({})).await;
    assert_eq!(bajo["total"], 1);
    assert_eq!(s.ok("articulos_listar", json!({"bajo_minimos": true, "familia": "tornillería"})).await["total"], 1);
    assert_eq!(s.ok("articulos_listar", json!({"texto": "tornillo"})).await["total"], 1);

    let con_iva = s.ok("documentos_propuesta_linea", json!({"articulo_id": id, "tarifa": 2, "iva_incluido": true})).await;
    assert_eq!(con_iva["precio"], "54.45");

    // Recalcular mientras se edita y guardar.
    let mut ficha = s.ok("articulos_obtener", json!({"id": id})).await;
    ficha["tarifas"][0]["precio"] = json!("45.075");
    let recalculada = s.ok("articulos_recalcular", json!({"datos": ficha, "tarifa_editada": 0})).await;
    assert_eq!(recalculada["tarifas"][0]["margen"], "50");
    ficha["precio_compra"] = json!("40.00");
    let actualizada = s.ok("articulos_actualizar", json!({"id": id, "datos": ficha})).await;
    assert_eq!(actualizada["tarifas"][0]["precio"], "52.00", "el margen sigue a la compra");
    assert_eq!(actualizada["existencias"], "15");

    s.ok("articulos_borrar", json!({"id": id})).await;
    assert_eq!(s.error("articulos_obtener", json!({"id": id})).await["tipo"], "no_encontrado");
}
