mod comun;

use serde_json::json;

#[tokio::test]
async fn imprime_original_y_despues_duplicado() {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    let f = s
        .ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [{"descripcion": "Servicio", "cantidad": "2", "precio": "50", "iva": "21"}]}}))
        .await;
    let datos = s.ok("impresion_datos", json!({"id": f["id"]})).await;
    assert_eq!(datos["total"], "121,00 €");
    assert_eq!(datos["lineas"][0]["precio"], "50,00");
    assert_eq!(datos["ejemplares"], json!(["ORIGINAL"]));

    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("f.pdf");
    let pdf = s.ok("impresion_documento_pdf", json!({"id": f["id"], "copias": 2, "ruta": ruta})).await;
    assert!(pdf["bytes"].as_u64().unwrap() > 1000);
    assert!(std::fs::read(&ruta).unwrap().starts_with(b"%PDF-"));
    assert_eq!(s.ok("impresion_datos", json!({"id": f["id"]})).await["ejemplares"], json!(["DUPLICADO"]));
}

#[tokio::test]
async fn plantillas_personalizadas() {
    let s = comun::con_empresa().await;
    let incorporada = s.ok("impresion_plantilla_obtener", json!({"tipo": "albaran"})).await;
    assert!(incorporada.as_str().unwrap().contains("sys.inputs.datos"));
    let e = s.error("impresion_plantilla_guardar", json!({"tipo": "albaran", "contenido": "#let x = ("})).await;
    assert_eq!(e["tipo"], "validacion");
    s.ok("impresion_plantilla_guardar", json!({"tipo": "albaran", "contenido": "#let d = sys.inputs.datos\n= #d.titulo #d.numero"})).await;
    assert!(s.ok("impresion_plantilla_obtener", json!({"tipo": "albaran"})).await.as_str().unwrap().starts_with("#let d"));
    s.ok("impresion_plantilla_restablecer", json!({"tipo": "albaran"})).await;
    assert_eq!(s.ok("impresion_plantilla_obtener", json!({"tipo": "albaran"})).await, incorporada);
}

#[tokio::test]
async fn vista_previa_de_plantilla_sin_guardar() {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    let f = s
        .ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [{"descripcion": "Servicio", "cantidad": "1", "precio": "10", "iva": "21"}]}}))
        .await;
    let incorporada = s.ok("impresion_plantilla_obtener", json!({"tipo": "factura"})).await;
    let dir = tempfile::tempdir().unwrap();
    let contenido = "#let d = sys.inputs.datos\n= #d.titulo #d.numero";
    for (id, nombre) in [(json!(null), "ejemplo.pdf"), (f["id"].clone(), "real.pdf")] {
        let ruta = dir.path().join(nombre);
        s.ok("impresion_vista_previa", json!({"tipo": "factura", "contenido": contenido, "id": id, "ruta": ruta})).await;
        assert!(std::fs::read(&ruta).unwrap().starts_with(b"%PDF-"));
    }
    assert_eq!(s.ok("impresion_datos", json!({"id": f["id"]})).await["ejemplares"], json!(["ORIGINAL"]), "la vista previa no cuenta como impresión");
    assert_eq!(s.ok("impresion_plantilla_obtener", json!({"tipo": "factura"})).await, incorporada, "no se guarda");
    let e = s.error("impresion_vista_previa", json!({"tipo": "factura", "contenido": "#let x = ("})).await;
    assert_eq!(e["tipo"], "validacion");
}
