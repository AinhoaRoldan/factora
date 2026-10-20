mod comun;

use serde_json::json;

#[tokio::test]
async fn ean13_ean8_code39_y_svg_sin_empresa() {
    let s = comun::sin_empresa().await;
    let ean = s.ok("codigo_barras_ean13", json!({"codigo": "2937"})).await;
    assert_eq!((ean["codigo"].clone(), ean["modulos"].clone()), (json!("0000000029377"), json!(95)));
    let e = s.error("codigo_barras_ean13", json!({"codigo": "4006381333932"})).await;
    assert_eq!(e["tipo"], "validacion");
    assert!(e["errores"][0]["mensaje"].as_str().unwrap().contains("debería ser 1"));

    assert_eq!(s.ok("codigo_barras_ean8", json!({"codigo": "9638507"})).await["codigo"], "96385074");
    assert_eq!(s.ok("codigo_barras_code39", json!({"codigo": "CODE39"})).await["control_code39"], "W");
    assert_eq!(s.error("codigo_barras_code39", json!({"codigo": "abc"})).await["tipo"], "validacion");

    let svg = s.ok("codigo_barras_svg", json!({"simbologia": "optima", "codigo": "AB12", "opciones": {"texto": false}})).await;
    let svg = svg["svg"].as_str().unwrap();
    assert!(svg.starts_with("<svg") && !svg.contains("<text"));
}
