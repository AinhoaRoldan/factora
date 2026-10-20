mod comun;

use serde_json::{Value, json};

fn linea(descripcion: &str, cantidad: &str, precio: &str) -> Value {
    json!({"descripcion": descripcion, "cantidad": cantidad, "precio": precio, "iva": "21"})
}

async fn sesion_con_cliente() -> comun::Sesion {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    s
}

#[tokio::test]
async fn facturar_albaranes_como_en_la_demo() {
    let s = sesion_con_cliente().await;
    let a1 = s
        .ok("documentos_crear", json!({"datos": {"tipo": "albaran", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [linea("puntillas", "380", "0.09")]}}))
        .await;
    let a2 = s
        .ok("documentos_crear", json!({"datos": {"tipo": "albaran", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [linea("Tornillo", "10", "10")]}}))
        .await;
    assert_eq!(a1["tercero"]["nombre"], "Cliente 1");

    let pendientes = s.ok("documentos_listar", json!({"tipo": "albaran", "sin_convertir": true})).await;
    assert_eq!(pendientes["total"], 2);

    let f = s
        .ok("documentos_convertir", json!({"ids": [a1["id"], a2["id"]], "destino": "factura", "opciones": {"fecha": "2026-10-20"}}))
        .await;
    assert_eq!(f["totales"]["base_imponible"], "134.20");
    assert_eq!(f["lineas"].as_array().unwrap().len(), 4);
    assert_eq!(s.ok("documentos_listar", json!({"tipo": "albaran", "sin_convertir": true})).await["total"], 0);

    let e = s.error("documentos_actualizar", json!({"id": a1["id"], "datos": {"tipo": "albaran", "fecha": "2026-10-20"}})).await;
    assert_eq!(e["tipo"], "no_permitido");
}

#[tokio::test]
async fn borrador_emision_rectificativa_y_anulacion() {
    let s = sesion_con_cliente().await;
    let b = s
        .ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [linea("Servicio", "2", "50")]}, "emitir": false}))
        .await;
    assert_eq!(b["estado"], "borrador");
    assert_eq!(b["numero"], Value::Null);

    let f = s.ok("documentos_emitir", json!({"id": b["id"]})).await;
    assert_eq!(f["numero"], 1);
    assert_eq!(s.error("documentos_borrar", json!({"id": f["id"]})).await["tipo"], "no_permitido");

    let r = s.ok("documentos_rectificar", json!({"id": f["id"], "motivo": "Devolución"})).await;
    assert_eq!(r["serie"], "R");
    assert_eq!(r["totales"]["total"], "-121.00");
    assert_eq!(r["rectifica"], f["id"]);

    let anulada = s.ok("documentos_anular", json!({"id": r["id"], "motivo": "Duplicada"})).await;
    assert_eq!(anulada["estado"], "anulado");
    assert_eq!(s.ok("documentos_series", json!({"tipo": "factura"})).await["elementos"], json!(["", "R"]));
}

#[tokio::test]
async fn plazos_a_30_60_90_y_cobro_de_un_plazo() {
    let s = sesion_con_cliente().await;
    let f = s
        .ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [linea("Plazos", "1", "100")],
            "forma_pago": {"nombre": "30/60/90 días", "vencimientos": [
                {"unidad": "meses", "cantidad": 1}, {"unidad": "meses", "cantidad": 2}, {"unidad": "meses", "cantidad": 3}]}}}))
        .await;
    assert_eq!(f["pendiente"], "121.00");
    let cobrada = s.ok("documentos_marcar_plazo", json!({"id": f["id"], "numero": 1, "pagado": true})).await;
    assert_eq!(cobrada["pendiente"], "80.67");
    assert_eq!(s.ok("documentos_listar", json!({"pendientes": true})).await["total"], 1);
}

#[tokio::test]
async fn numeracion_y_propuesta_de_cliente() {
    let s = sesion_con_cliente().await;
    assert_eq!(s.ok("documentos_siguiente_numero", json!({"tipo": "factura", "serie": "b", "ejercicio": 2026})).await["numero"], 1);
    let p = s.ok("documentos_propuesta_cliente", json!({"cliente_id": 1})).await;
    assert_eq!(p["tercero"]["nif"], "75546719E");
    assert_eq!(p["condiciones"]["retencion"], "0");
}
