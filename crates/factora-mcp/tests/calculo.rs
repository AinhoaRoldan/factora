mod comun;

use serde_json::json;

#[tokio::test]
async fn calcula_la_factura_de_referencia() {
    let s = comun::con_empresa().await;
    let linea = |cantidad: &str, precio: &str, descuento: &str, iva: &str| {
        json!({"cantidad": cantidad, "precio": precio, "descuento": descuento, "iva": iva})
    };
    let totales = s
        .ok(
            "documento_calcular",
            json!({
                "lineas": [
                    linea("1", "0.005", "0", "21"),
                    linea("1", "0.005", "0", "21"),
                    linea("3", "10.333", "7.5", "21"),
                    linea("1.5", "19.99", "0", "10"),
                    linea("7", "0.155", "3", "4"),
                ],
                "condiciones": {"descuento_general": "5", "retencion": "21"}
            }),
        )
        .await;
    assert_eq!(totales["base_imponible"], "56.75");
    assert_eq!(totales["retencion"], "11.92");
    assert_eq!(totales["total"], "53.44");
}

#[tokio::test]
async fn genera_plazos_a_meses() {
    let s = comun::con_empresa().await;
    let plazos = s
        .ok(
            "plazos_generar",
            json!({
                "importe": "121",
                "fecha": "2026-10-20",
                "forma_pago": {"nombre": "30/60/90", "vencimientos": [
                    {"unidad": "meses", "cantidad": 1}, {"unidad": "meses", "cantidad": 2}, {"unidad": "meses", "cantidad": 3}
                ]}
            }),
        )
        .await;
    let importes: Vec<_> = plazos["elementos"].as_array().unwrap().iter().map(|p| p["importe"].clone()).collect();
    assert_eq!(importes, [json!("40.33"), json!("40.33"), json!("40.34")]);
    assert_eq!(plazos["elementos"][2]["vencimiento"], "2027-01-20");
}
