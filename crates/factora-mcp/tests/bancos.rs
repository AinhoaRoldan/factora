mod comun;

use serde_json::json;

#[tokio::test]
async fn cuentas_apuntes_saldo_y_extracto() {
    let s = comun::con_empresa().await;
    let c = s
        .ok("bancos_cuenta_crear", json!({"datos": {"nombre": "Caixa", "iban": "es91 2100 0418 4502 0005 1332",
            "saldo_inicial": "1000", "fecha_saldo_inicial": "2026-01-01"}}))
        .await;
    assert_eq!(c["iban"], "ES9121000418450200051332");
    assert_eq!(s.error("bancos_cuenta_crear", json!({"datos": {"nombre": "caixa"}})).await["tipo"], "duplicado");
    assert_eq!(s.error("bancos_cuenta_crear", json!({"datos": {"nombre": "X", "iban": "ES00"}})).await["tipo"], "validacion");

    let id = c["id"].clone();
    for (fecha, concepto, importe) in
        [("2026-01-05", "Transferencia", "250"), ("2026-02-10", "Comisiones", "-3.50"), ("2026-03-01", "Tarjeta", "-40")]
    {
        s.ok("bancos_apunte_crear", json!({"cuenta_id": id, "datos": {"fecha": fecha, "concepto": concepto, "importe": importe}}))
            .await;
    }
    let e = s
        .error("bancos_apunte_crear", json!({"cuenta_id": id, "datos": {"fecha": "2025-12-31", "concepto": "x", "importe": "1"}}))
        .await;
    assert_eq!(e["errores"][0]["campo"], "fecha");

    assert_eq!(s.ok("bancos_saldo", json!({"cuenta_id": id, "fecha": "2026-02-28"})).await["saldo"], "1246.50");
    let extracto = s.ok("bancos_extracto", json!({"cuenta_id": id, "desde": "2026-02-01", "hasta": "2026-03-31"})).await;
    assert_eq!(extracto["saldo_anterior"], "1250.00");
    assert_eq!(extracto["lineas"][1]["saldo"], "1206.50");
    assert_eq!((extracto["ingresos"].clone(), extracto["cargos"].clone()), (json!("0.00"), json!("43.50")));

    // Buscar en el extracto (concepto o importe): los saldos siguen siendo los de la cuenta.
    let por_concepto = s.ok("bancos_extracto", json!({"cuenta_id": id, "texto": "comis"})).await;
    assert_eq!((por_concepto["lineas"].as_array().unwrap().len(), por_concepto["apuntes_periodo"].clone()), (1, json!(3)));
    assert_eq!(por_concepto["lineas"][0]["saldo"], "1246.50");
    let por_importe = s.ok("bancos_extracto", json!({"cuenta_id": id, "texto": "-40,00"})).await;
    assert_eq!(por_importe["lineas"][0]["concepto"], "Tarjeta");
    // Buscar cuentas por nombre.
    assert_eq!(s.ok("bancos_cuentas_listar", json!({"texto": "no existe"})).await["total"], 0);
    assert_eq!(s.ok("bancos_cuentas_listar", json!({"texto": "ES91 2100"})).await["total"], 1);

    let cuentas = s.ok("bancos_cuentas_listar", json!({})).await;
    let primera = &cuentas["elementos"][0];
    assert_eq!((primera["saldo"].clone(), primera["apuntes"].clone()), (json!("1206.50"), json!(3)));
    assert_eq!(s.error("bancos_cuenta_borrar", json!({"id": id})).await["tipo"], "no_permitido");
    let apuntes = s.ok("bancos_apuntes_listar", json!({"cuenta_id": id, "desde": "2026-02-01"})).await;
    assert_eq!(apuntes["total"], 2);
    let a = &apuntes["elementos"][0];
    let cambiado = s
        .ok("bancos_apunte_actualizar", json!({"id": a["id"], "datos": {"fecha": "2026-02-11", "concepto": "Comisiones", "importe": "-4"}}))
        .await;
    assert_eq!(cambiado["importe"], "-4.00");
    s.ok("bancos_apunte_borrar", json!({"id": a["id"]})).await;
    assert_eq!(s.ok("bancos_conceptos", json!({})).await["elementos"][6], "Transferencia");
    s.ok("bancos_cuenta_actualizar", json!({"id": id, "datos": {"nombre": "Caixa principal", "activa": false}})).await;
    assert_eq!(s.ok("bancos_cuenta_obtener", json!({"id": id})).await["nombre"], "Caixa principal");
}

#[tokio::test]
async fn cobrar_un_plazo_en_una_cuenta() {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    let cuenta = s.ok("bancos_cuenta_crear", json!({"datos": {"nombre": "Banco"}})).await;
    let f = s
        .ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": 1},
            "lineas": [{"descripcion": "Servicio", "precio": "100", "iva": "21"}],
            "forma_pago": {"nombre": "30/60", "vencimientos": [{"unidad": "meses", "cantidad": 1}, {"unidad": "meses", "cantidad": 2}]}}}))
        .await;
    let r = s
        .ok("bancos_cobrar_plazo", json!({"documento_id": f["id"], "numero": 1, "cuenta_id": cuenta["id"], "fecha": "2026-11-20"}))
        .await;
    assert_eq!(r["documento"]["pendiente"], "60.50");
    assert_eq!(r["apunte"]["importe"], "60.50");
    assert_eq!(r["apunte"]["concepto"], "Cobro factura 2600001 (1/2)");
    assert_eq!(r["apunte"]["documento_id"], f["id"]);
    let otra_vez = s.error("bancos_cobrar_plazo", json!({"documento_id": f["id"], "numero": 1, "cuenta_id": cuenta["id"]})).await;
    assert_eq!(otra_vez["tipo"], "no_permitido");
}
