mod comun;

use serde_json::json;

#[tokio::test]
async fn enviar_una_factura_por_correo_a_una_carpeta() {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Ana", "nif": "75546719E", "email": "ana@cliente.es"}})).await;
    let f = s
        .ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [{"descripcion": "Servicio", "cantidad": "1", "precio": "100", "iva": "21"}]}}))
        .await;

    let m = s.ok("correo_documento", json!({"id": f["id"]})).await;
    assert_eq!(m["para"], json!(["ana@cliente.es"]));
    assert_eq!(m["asunto"], "Factura 2600001 de ACME");
    assert!(m["adjuntos"][0]["tamano"].as_u64().unwrap() > 1000);

    assert_eq!(s.error("correo_enviar_pendientes", json!({})).await["tipo"], "validacion");
    let carpeta = tempfile::tempdir().unwrap();
    s.ok("correo_configurar", json!({"configuracion": {"modo": "carpeta", "carpeta": carpeta.path(),
        "remitente_nombre": "ACME", "remitente_email": "facturas@acme.es"}}))
        .await;
    assert_eq!(s.ok("correo_enviar_pendientes", json!({})).await["enviados"], 1);
    assert_eq!(s.ok("correo_mensajes", json!({"estado": "enviado"})).await["total"], 1);
    // Buscador por destinatario y asunto.
    assert_eq!(s.ok("correo_mensajes", json!({"texto": "FACTURA 2600001"})).await["total"], 1);
    assert_eq!(s.ok("correo_mensajes", json!({"texto": "no existe"})).await["total"], 0);
    assert_eq!(s.ok("correo_mensajes", json!({"estado": "pendiente", "texto": "factura"})).await["total"], 0);
    let eml = std::fs::read_dir(carpeta.path()).unwrap().next().unwrap().unwrap().path();
    assert!(std::fs::read_to_string(eml).unwrap().contains("Factura 2600001.pdf"));
}
