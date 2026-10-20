mod comun;

use serde_json::{Value, json};

fn albaran(fecha: &str) -> Value {
    json!({"datos": {"tipo": "albaran", "fecha": fecha, "tercero": {"id": 1},
        "lineas": [{"descripcion": "Algo", "precio": "10", "iva": "21"}]}})
}

async fn sesion() -> comun::Sesion {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    s
}

#[tokio::test]
async fn copia_restauracion_y_optimizar() {
    let s = sesion().await;
    let copia = s.ok("copias_hacer", json!({})).await;
    let ruta = copia["ruta"].as_str().unwrap().to_string();
    assert!(ruta.ends_with(".factora"));
    assert_eq!(copia["manifiesto"]["empresa"]["nombre"], "ACME");
    assert_eq!(s.ok("copias_listar", json!({})).await["total"], 1);
    assert_eq!(s.ok("copias_inspeccionar", json!({"origen": ruta})).await["manifiesto"]["empresa"]["codigo"], "00001");

    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 2"}})).await;
    let e = s.error("copias_restaurar", json!({"origen": ruta, "codigo": "00001"})).await;
    assert_eq!(e["tipo"], "no_permitido");
    let r = s.ok("copias_restaurar", json!({"origen": ruta, "codigo": "00001", "sobrescribir": true})).await;
    assert_eq!(r["empresa"]["codigo"], "00001");
    assert_eq!(s.ok("clientes_listar", json!({})).await["total"], 1);

    let nueva = s.ok("copias_restaurar", json!({"origen": ruta})).await;
    assert_eq!(nueva["empresa"]["codigo"], "00002");
    assert_eq!(s.ok("empresas_listar", json!({})).await["total"], 2);
    assert_eq!(s.error("copias_inspeccionar", json!({"origen": "/no/existe.factora"})).await["tipo"], "almacenamiento");

    let informe = s.ok("optimizar", json!({})).await;
    assert_eq!(informe["integra"], true);
    assert_eq!(informe["mensajes"], json!(["ok"]));
}

#[tokio::test]
async fn borrar_un_rango_de_documentos() {
    let s = sesion().await;
    for dia in 1..=4 {
        s.ok("documentos_crear", albaran(&format!("2026-10-0{dia}"))).await;
    }
    s.ok("documentos_convertir", json!({"ids": [2], "destino": "factura"})).await;
    let rango = json!({"tipo": "albaran", "ejercicio": 2026, "desde_numero": 2, "hasta_numero": 4, "simular": true});
    let simulado = s.ok("documentos_borrar_rango", rango.clone()).await;
    assert_eq!(simulado["borrados"].as_array().unwrap().len(), 2);
    assert_eq!(simulado["omitidos"][0]["numero"], 2);
    assert_eq!(s.ok("documentos_listar", json!({"tipo": "albaran"})).await["total"], 4);

    let mut real = rango;
    real["simular"] = json!(false);
    let hecho = s.ok("documentos_borrar_rango", real).await;
    assert_eq!(hecho["simulado"], false);
    assert_eq!(s.ok("documentos_listar", json!({"tipo": "albaran"})).await["total"], 2);
    let facturas = json!({"tipo": "factura", "desde": "2026-01-01", "hasta": "2026-12-31"});
    let f = s.ok("documentos_borrar_rango", facturas).await;
    assert!(f["omitidos"][0]["motivo"].as_str().unwrap().contains("anúlala"));
    assert_eq!(s.error("documentos_borrar_rango", json!({"tipo": "albaran"})).await["tipo"], "validacion");
}

#[tokio::test]
async fn archivar_un_ejercicio() {
    let s = sesion().await;
    let viejo = s.ok("documentos_crear", albaran("2025-06-01")).await;
    s.ok("documentos_crear", albaran("2026-06-01")).await;
    let estado = s.ok("ejercicios_listar", json!({})).await;
    assert_eq!((estado["en_curso"].clone(), estado["con_documentos"].clone()), (json!(2026), json!([2026, 2025])));

    assert_eq!(s.error("ejercicios_archivar", json!({"ejercicio": 2026})).await["tipo"], "no_permitido");
    let cierre = s.ok("ejercicios_archivar", json!({"ejercicio": 2025})).await;
    assert!(cierre["copia"].as_str().unwrap().contains("00001-ejercicio-2025-"));
    let copias = s.ok("copias_listar", json!({})).await;
    assert_eq!(copias["elementos"][0]["manifiesto"]["ejercicio"], 2025);

    let e = s.error("documentos_crear", albaran("2025-12-01")).await;
    assert!(e["mensaje"].as_str().unwrap().contains("2025 está archivado"));
    assert_eq!(s.error("documentos_borrar", json!({"id": viejo["id"]})).await["tipo"], "no_permitido");
    assert_eq!(s.ok("documentos_obtener", json!({"id": viejo["id"]})).await["id"], viejo["id"], "no se borra nada");

    assert_eq!(s.error("ejercicios_cambiar_en_curso", json!({"ejercicio": 2025})).await["tipo"], "no_permitido");
    assert_eq!(s.ok("ejercicios_cambiar_en_curso", json!({"ejercicio": 2027})).await["ejercicio"], 2027);
    assert_eq!(s.ok("ejercicios_listar", json!({})).await["cerrados"][0]["ejercicio"], 2025);
}
