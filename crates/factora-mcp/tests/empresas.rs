mod comun;

use serde_json::json;

#[tokio::test]
async fn sin_empresa_abierta_las_herramientas_lo_indican() {
    let s = comun::sin_empresa().await;
    assert_eq!(s.error("clientes_listar", json!({})).await["tipo"], "sin_empresa");
    assert_eq!(s.ok("empresas_listar", json!({})).await["total"], 0);
}

#[tokio::test]
async fn crear_abrir_y_actualizar_empresas() {
    let s = comun::sin_empresa().await;
    let acme = s.ok("empresas_crear", json!({"datos": {"nombre": "ACME", "nif": "12345671f", "ejercicio": 2026}})).await;
    assert_eq!(acme["codigo"], "00001");
    assert_eq!(acme["nif"], "12345671F");
    assert_eq!(acme["tipos_iva"], json!(["21", "10", "4", "0"]));

    s.ok("empresas_crear", json!({"datos": {"nombre": "Beta", "nif": "B12345674", "ejercicio": 2026}})).await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Solo en Beta"}})).await;

    s.ok("empresas_abrir", json!({"codigo": "00001"})).await;
    assert_eq!(s.ok("clientes_listar", json!({})).await["total"], 0);
    assert_eq!(s.ok("empresas_listar", json!({})).await["total"], 2);

    let mut datos = s.ok("empresa_obtener", json!({})).await;
    datos["iban"] = json!("ES91 2100 0418 4502 0005 1332");
    let cambiada = s.ok("empresa_actualizar", json!({"datos": datos})).await;
    assert_eq!(cambiada["iban"], "ES9121000418450200051332");
}

#[tokio::test]
async fn errores_de_empresa() {
    let s = comun::sin_empresa().await;
    let e = s.error("empresas_crear", json!({"datos": {"nombre": "", "nif": "123", "ejercicio": 1900}})).await;
    assert_eq!(e["tipo"], "validacion");
    assert_eq!(s.error("empresas_abrir", json!({"codigo": "00007"})).await["tipo"], "no_encontrado");
}
