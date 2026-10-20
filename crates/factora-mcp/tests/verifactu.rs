mod comun;

use serde_json::json;

#[tokio::test]
async fn cada_factura_emitida_queda_registrada_y_encadenada() {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    let factura = |emitir: bool| {
        json!({"datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [{"descripcion": "Servicio", "cantidad": "1", "precio": "100", "iva": "21"}]}, "emitir": emitir})
    };
    let f1 = s.ok("documentos_crear", factura(true)).await;
    let borrador = s.ok("documentos_crear", factura(false)).await;
    assert_eq!(s.ok("verifactu_registros", json!({})).await["total"], 1);

    s.ok("documentos_emitir", json!({"id": borrador["id"]})).await;
    s.ok("documentos_anular", json!({"id": f1["id"], "motivo": "Error"})).await;
    let registros = s.ok("verifactu_registros", json!({"desde": "2026-01-01"})).await;
    assert_eq!(registros["total"], 3);
    assert_eq!(registros["elementos"][2]["tipo"], "anulacion");
    assert_eq!(registros["elementos"][1]["huella_anterior"], registros["elementos"][0]["huella"]);
    assert_eq!(s.ok("verifactu_verificar", json!({})).await["integra"], true);

    let qr = s.ok("verifactu_qr", json!({"id": f1["id"]})).await;
    assert!(qr["url"].as_str().unwrap().contains("numserie=2600001"));
    assert_eq!(s.ok("impresion_datos", json!({"id": f1["id"]})).await["qr"], qr["url"]);
}
