mod comun;

use serde_json::json;

#[tokio::test]
async fn configuracion_y_limite_de_tiques() {
    let s = comun::con_empresa().await;
    let c = s.ok("configuracion_obtener", json!({})).await;
    assert_eq!((c["limite_tique"].clone(), c["texto_copia"].clone()), (json!("400.00"), json!("COPIA")));

    let tique = |precio: &str| {
        json!({"datos": {"tipo": "tique", "fecha": "2026-10-20",
            "lineas": [{"descripcion": "Venta", "precio": precio, "iva": "21"}]}})
    };
    let e = s.error("documentos_crear", tique("400")).await;
    assert_eq!(e["tipo"], "no_permitido");
    assert!(e["mensaje"].as_str().unwrap().contains("400"));

    let nueva = s
        .ok("configuracion_actualizar", json!({"configuracion": {"limite_tique": "3000", "conceptos_bancarios": ["Bizum", " Recibo "]}}))
        .await;
    assert_eq!(nueva["conceptos_bancarios"], json!(["Bizum", "Recibo"]));
    s.ok("documentos_crear", tique("400")).await;
    assert_eq!(s.ok("bancos_conceptos", json!({})).await["elementos"], json!(["Bizum", "Recibo"]));

    let e = s.error("configuracion_actualizar", json!({"configuracion": {"limite_tique": "0"}})).await;
    assert_eq!(e["errores"][0]["campo"], "limite_tique");
    assert_eq!(s.ok("configuracion_restablecer", json!({})).await["limite_tique"], "400.00");
}
