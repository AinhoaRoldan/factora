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

#[tokio::test]
async fn el_envio_automatico_esta_apagado_y_avisa_de_lo_que_falta_al_encenderlo() {
    let s = con_facturas().await;
    let e = s.ok("verifactu_envio_automatico_estado", json!({})).await;
    assert_eq!((&e["activado"], &e["pendientes"], &e["decision"]["tipo"]), (&json!(false), &json!(2), &json!("desactivado")));
    // Un paso con el envío apagado no hace nada.
    assert_eq!(s.ok("verifactu_envio_automatico_paso", json!({})).await["decision"]["tipo"], "desactivado");

    let mut conf = s.ok("configuracion_obtener", json!({})).await;
    conf["envio_automatico_aeat"] = json!(true);
    s.ok("configuracion_actualizar", json!({"configuracion": conf})).await;
    let e = s.ok("verifactu_envio_automatico_paso", json!({})).await;
    assert_eq!(e["decision"]["tipo"], "bloqueado");
    assert!(e["decision"]["motivo"].as_str().unwrap().contains("no tiene certificado"), "{e}");
    assert_eq!((&e["pendientes"], &e["incidencia"]), (&json!(2), &json!(false)));
    assert_eq!(s.ok("verifactu_envios", json!({})).await["total"], 0);
}

#[tokio::test]
async fn sin_envios_no_hay_nada_que_subsanar() {
    let s = con_facturas().await;
    assert_eq!(s.ok("verifactu_registros_con_problemas", json!({})).await["total"], 0);
    let r = s.llamar("verifactu_subsanar", json!({"registro_id": 1})).await;
    assert_eq!(r.is_error, Some(true));
    assert!(format!("{r:?}").contains("nada que subsanar"), "{r:?}");
    let r = s.llamar("verifactu_subsanar", json!({"registro_id": 1, "destinatario_nombre": "X"})).await;
    assert!(format!("{r:?}").contains("nombre y el NIF"), "{r:?}");
}

#[tokio::test]
async fn con_representante_se_exige_su_certificado_y_el_mensaje_lo_declara() {
    let s = con_facturas().await;
    let c = s.ok("certificados_importar", json!({"ruta": format!("{DATOS}/persona-aes.p12"), "clave": "factora"})).await;
    let nif_certificado = c["nif_titular"].as_str().unwrap().to_string();
    let mut conf = s.ok("configuracion_obtener", json!({})).await;
    assert!(conf["representante_aeat"].is_null());
    conf["certificado"] = c["huella"].clone();
    conf["envio_automatico_aeat"] = json!(true);
    s.ok("configuracion_actualizar", json!({"configuracion": conf.clone()})).await;
    // Sin representante, el certificado de otra persona no sirve para la empresa.
    let e = s.ok("verifactu_envio_automatico_estado", json!({})).await;
    assert!(e["decision"]["motivo"].as_str().unwrap().contains("no es de ACME"), "{e}");
    assert!(e["representante"].is_null());
    assert!(!s.ok("verifactu_envio_previa", json!({})).await["xml"].as_str().unwrap().contains("Representante"));

    // Un representante con NIF inválido se rechaza.
    conf["representante_aeat"] = json!({"nombre": "GESTORÍA PÉREZ SL", "nif": "123"});
    let r = s.llamar("configuracion_actualizar", json!({"configuracion": conf.clone()})).await;
    assert_eq!(r.is_error, Some(true));
    assert!(format!("{r:?}").contains("representante_nif"), "{r:?}");

    // Con el NIF del titular del certificado, el certificado ya sirve (falta la contraseña recordada)
    // y la vista previa lleva el representante en la cabecera.
    conf["representante_aeat"] = json!({"nombre": "Gestoría Pérez SL", "nif": nif_certificado});
    let guardada = s.ok("configuracion_actualizar", json!({"configuracion": conf})).await;
    assert_eq!(guardada["representante_aeat"]["nombre"], "Gestoría Pérez SL");
    let e = s.ok("verifactu_envio_automatico_estado", json!({})).await;
    assert!(e["decision"]["motivo"].as_str().unwrap().contains("contraseña del certificado no está recordada"), "{e}");
    assert_eq!(e["representante"]["nombre"], "Gestoría Pérez SL");
    let xml = s.ok("verifactu_envio_previa", json!({})).await["xml"].as_str().unwrap().to_string();
    assert!(xml.contains("<sum1:Representante><sum1:NombreRazon>Gestoría Pérez SL</sum1:NombreRazon>"), "{xml}");
    assert_eq!(s.ok("verifactu_envios", json!({})).await["total"], 0, "no se envió nada");
}

#[tokio::test]
async fn todas_las_empresas_muestran_su_estado_y_el_paso_general_no_envia_si_no_toca() {
    let s = con_facturas().await;
    // Una segunda empresa, sin facturas; queda abierta.
    s.ok("empresas_crear", json!({"datos": {"nombre": "BETA", "nif": "75546719E", "ejercicio": 2026}})).await;
    let r = s.ok("verifactu_todas_empresas", json!({})).await;
    assert_eq!(r["total"], 2);
    let (acme, beta) = (&r["elementos"][0], &r["elementos"][1]);
    assert_eq!((&acme["codigo"], &acme["nombre"], &acme["pendientes"], &acme["activado"]), (&json!("00001"), &json!("ACME"), &json!(2), &json!(false)));
    assert_eq!((&acme["con_problemas"], &acme["certificado"]["tipo"]), (&json!(false), &json!("sin_certificado")));
    assert_eq!((&beta["codigo"], &beta["pendientes"], &beta["decision"]["tipo"]), (&json!("00002"), &json!(0), &json!("desactivado")));

    // El paso general atiende las dos empresas (la abierta y la otra) y no envía nada (apagado).
    let paso = s.ok("verifactu_envio_todas_paso", json!({})).await;
    assert_eq!((&paso["empresas"], &paso["revisadas"], &paso["envios"]), (&json!(2), &json!(2), &json!([])));
    // Un segundo paso inmediato solo revisa la abierta.
    assert_eq!(s.ok("verifactu_envio_todas_paso", json!({})).await["revisadas"], 1);

    // Con el envío encendido en ACME y sin certificado, aparece bloqueada y con problemas.
    s.ok("empresas_abrir", json!({"codigo": "00001"})).await;
    let mut conf = s.ok("configuracion_obtener", json!({})).await;
    conf["envio_automatico_aeat"] = json!(true);
    s.ok("configuracion_actualizar", json!({"configuracion": conf})).await;
    let r = s.ok("verifactu_todas_empresas", json!({})).await;
    assert_eq!((&r["elementos"][0]["con_problemas"], &r["elementos"][0]["decision"]["tipo"]), (&json!(true), &json!("bloqueado")));
    assert_eq!(s.ok("verifactu_envios", json!({})).await["total"], 0);
}
