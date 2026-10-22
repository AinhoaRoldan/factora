mod comun;

use serde_json::json;

const DATOS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../factora-certificados/tests/datos");

async fn con_facturas() -> comun::Sesion {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Cliente 1", "nif": "75546719E"}})).await;
    for precio in ["100", "50"] {
        s.ok(
            "documentos_crear",
            json!({"datos": {"tipo": "factura", "fecha": "2026-10-20", "tercero": {"id": 1},
                "lineas": [{"descripcion": "Servicio", "cantidad": "1", "precio": precio, "iva": "21"}]}, "emitir": true}),
        )
        .await;
    }
    s
}

#[tokio::test]
async fn la_vista_previa_muestra_el_xml_sin_enviar_nada() {
    let s = con_facturas().await;
    let previa = s.ok("verifactu_envio_previa", json!({})).await;
    assert_eq!((&previa["entorno"], &previa["registros"], &previa["sin_datos"], &previa["espera"]), (&json!("pruebas"), &json!(2), &json!(0), &json!(0)));
    assert!(previa["url"].as_str().unwrap().starts_with("https://prewww1.aeat.es/"));
    let xml = previa["xml"].as_str().unwrap();
    assert!(xml.contains("<sum1:NIF>12345671F</sum1:NIF>") && xml.contains("<sum1:PrimerRegistro>S</sum1:PrimerRegistro>"), "{xml}");
    assert_eq!(s.ok("verifactu_envios", json!({})).await["total"], 0);
}

#[tokio::test]
async fn el_envio_exige_certificado_vigente_de_la_empresa_y_no_va_a_produccion() {
    let s = con_facturas().await;
    // Producción, bloqueada.
    let r = s.llamar("verifactu_enviar", json!({"entorno": "produccion"})).await;
    assert_eq!(r.is_error, Some(true));
    assert!(format!("{r:?}").contains("producción está bloqueado"), "{r:?}");
    // Sin certificado elegido.
    let r = s.llamar("verifactu_enviar", json!({})).await;
    assert!(format!("{r:?}").contains("no tiene certificado"), "{r:?}");
    // Con un certificado de otra persona (el de pruebas es del 99999999R, la empresa es 12345671F).
    let c = s.ok("certificados_importar", json!({"ruta": format!("{DATOS}/persona-aes.p12"), "clave": "factora"})).await;
    let mut conf = s.ok("configuracion_obtener", json!({})).await;
    conf["certificado"] = c["huella"].clone();
    s.ok("configuracion_actualizar", json!({"configuracion": conf})).await;
    let r = s.llamar("verifactu_enviar", json!({"clave": "factora"})).await;
    assert!(format!("{r:?}").contains("no es de ACME"), "{r:?}");
    assert_eq!(s.ok("verifactu_envios", json!({})).await["total"], 0, "no se llegó a enviar nada");
}

#[tokio::test]
async fn la_declaracion_responsable_es_un_borrador_con_lo_que_falta() {
    let s = comun::sin_empresa().await;
    let d = s.ok("verifactu_declaracion_responsable", json!({})).await;
    assert_eq!(d["titulo"], "DECLARACIÓN RESPONSABLE DEL SISTEMA INFORMÁTICO DE FACTURACIÓN");
    assert_eq!(d["lista_para_firmar"], false);
    assert_eq!(d["apartados"].as_array().unwrap().len(), 12);
    assert_eq!(d["apartados"][0]["valor"], "Factora");
    assert!(d["texto"].as_str().unwrap().starts_with("*** BORRADOR"));
    assert!(!d["requisitos_pendientes"].as_array().unwrap().is_empty());
}
