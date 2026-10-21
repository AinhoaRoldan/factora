mod comun;

use serde_json::json;

/// Recibos pendientes, recibos en PDF y remesa SEPA de extremo a extremo (con deshacer).
#[tokio::test]
async fn recibos_y_remesa_sepa() {
    let s = comun::con_empresa().await;
    let id_acreedor = s.ok("remesas_identificador_acreedor", json!({"nif": "12345671F", "sufijo": "ZZZ"})).await;
    assert_eq!(id_acreedor["identificador"], "ES98ZZZ12345671F");
    let con_configuracion = s.ok("remesas_identificador_acreedor", json!({"nif": "12345671F"})).await;
    assert_eq!(con_configuracion["identificador"], "ES9800012345671F", "sufijo de recibos de la configuración");

    let cliente = s
        .ok(
            "clientes_crear",
            json!({"datos": {"nombre": "Ferretería Núñez", "nif": "75546719E", "iban": "ES91 2100 0418 4502 0005 1332",
                "bic": "CAIXESBBXXX", "mandato_referencia": "M-000001", "mandato_fecha": "2026-01-15"}}),
        )
        .await;
    assert_eq!(cliente["iban"], "ES9121000418450200051332");
    let error = s.error("clientes_crear", json!({"datos": {"nombre": "Mal", "mandato_referencia": "M-2"}})).await;
    assert_eq!(error["errores"][0]["campo"], "mandato_fecha");

    let factura = s
        .ok(
            "documentos_crear",
            json!({"emitir": true, "datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": cliente["id"]},
                "forma_pago": {"nombre": "30/60/90 días", "vencimientos": [{"unidad": "meses", "cantidad": 1}, {"unidad": "meses", "cantidad": 2}, {"unidad": "meses", "cantidad": 3}]},
                "lineas": [{"descripcion": "Servicio", "cantidad": "1", "precio": "100", "iva": "21"}]}}),
        )
        .await;
    let doc = factura["id"].as_i64().unwrap();

    let pendientes = s.ok("remesas_recibos_pendientes", json!({"filtro": {"cliente_id": cliente["id"]}})).await;
    assert_eq!(pendientes["total"], 3);
    assert_eq!(pendientes["elementos"][0]["numero"], "2600001-1");
    assert_eq!(pendientes["elementos"][2]["importe"], "40.34");
    assert_eq!(pendientes["elementos"][0]["domiciliable"], true);

    let plazos = json!([{"documento_id": doc, "numero": 1}, {"documento_id": doc, "numero": 2}]);
    let datos = s.ok("remesas_recibos_datos", json!({"plazos": plazos})).await;
    assert_eq!(datos["recibos"][0]["importe_letra"], "cuarenta euros con treinta y tres céntimos");
    let dir = tempfile::tempdir().unwrap();
    let pdf = dir.path().join("recibos.pdf");
    s.ok("remesas_recibos_pdf", json!({"plazos": plazos, "ruta": pdf})).await;
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF-"));

    // Sin identificador de acreedor la remesa no se puede generar.
    let error = s.error("remesas_generar", json!({"solicitud": {"plazos": plazos}})).await;
    assert_eq!(error["tipo"], "validacion");
    let mut empresa = s.ok("empresa_obtener", json!({})).await;
    empresa["iban"] = json!("ES3615638328247883653330");
    empresa["identificador_sepa"] = json!("ES71ZZZ12345671F");
    assert_eq!(s.error("empresa_actualizar", json!({"datos": empresa})).await["errores"][0]["campo"], "identificador_sepa");
    empresa["identificador_sepa"] = json!("ES98ZZZ12345671F");
    s.ok("empresa_actualizar", json!({"datos": empresa})).await;

    let xml = dir.path().join("remesa.xml");
    let remesa = s.ok("remesas_generar", json!({"solicitud": {"plazos": plazos}, "ruta": xml})).await;
    assert_eq!(remesa["remesa"]["recibos"], 2);
    assert_eq!(remesa["remesa"]["total"], "80.66");
    let fichero = std::fs::read_to_string(&xml).unwrap();
    assert!(fichero.contains("urn:iso:std:iso:20022:tech:xsd:pain.008.001.02"));
    assert!(fichero.contains("<EndToEndId>2600001-2</EndToEndId>") && fichero.contains("<Dbtr><Nm>Ferreteria Nunez</Nm></Dbtr>"));
    assert!(fichero.contains("<Id>ES9800012345671F</Id>"), "el sufijo del acreedor sale de la configuración");
    assert_eq!(s.ok("remesas_recibos_pendientes", json!({})).await["total"], 1, "los remesados quedan cobrados");

    let id = remesa["remesa"]["id"].clone();
    assert_eq!(s.ok("remesas_listar", json!({})).await["total"], 1);
    assert_eq!(s.ok("remesas_xml", json!({"id": id})).await["xml"], fichero);
    assert_eq!(s.ok("remesas_deshacer", json!({"id": id})).await["deshecha"], true);
    assert_eq!(s.ok("remesas_recibos_pendientes", json!({})).await["total"], 3);
    assert_eq!(s.error("remesas_deshacer", json!({"id": id})).await["tipo"], "no_permitido");
}
