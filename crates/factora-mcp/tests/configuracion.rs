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

/// Opciones que cambian el funcionamiento: aviso de albaranes, IVA de los tiques, borrado de
/// plazos pagados, precio de compra y textos de copia.
#[tokio::test]
async fn opciones_de_funcionamiento() {
    let s = comun::con_empresa().await;
    let albaran = s
        .ok("documentos_crear", json!({"datos": {"tipo": "albaran", "fecha": "2020-01-10", "tercero": {"nombre": "Cliente", "nif": "75546719E"},
            "lineas": [{"descripcion": "Entrega", "precio": "100", "iva": "21"}]}}))
        .await;
    assert_eq!(s.ok("avisos_al_abrir", json!({})).await["albaranes"], json!([]), "aviso desactivado por omisión");
    let todos = s.ok("avisos_albaranes_por_facturar", json!({"dias": 0})).await;
    assert_eq!(todos["albaranes"][0]["limite"], "2020-02-15");

    s.ok(
        "configuracion_actualizar",
        json!({"configuracion": {"aviso_albaranes": true, "ajustar_iva_tiques": false, "borrar_plazos_pagados": true,
            "actualizar_precio_compra": true, "texto_duplicado": "Reimpresión"}}),
    )
    .await;
    let aviso = s.ok("avisos_al_abrir", json!({})).await;
    assert_eq!((aviso["activo"].clone(), aviso["albaranes"][0]["id"].clone()), (json!(true), albaran["id"].clone()));

    let tique = s
        .ok("documentos_crear", json!({"emitir": true, "datos": {"tipo": "tique", "fecha": "2026-10-20", "condiciones": {"iva_incluido": true},
            "lineas": [{"descripcion": "Venta", "precio": "10", "iva": "21"}]}}))
        .await;
    assert_eq!((tique["totales"]["cuota_iva"].clone(), tique["totales"]["total"].clone()), (json!("1.73"), json!("9.99")));
    assert_eq!(tique["plazos"], json!([]), "tique cobrado al contado: plazos borrados");

    let articulo = s.ok("articulos_crear", json!({"datos": {"codigo": "A", "descripcion": "Artículo", "precio_compra": "1"}})).await;
    s.ok("documentos_crear", json!({"datos": {"tipo": "gasto", "fecha": "2026-10-20", "referencia_externa": "F-9", "tercero": {"nombre": "Proveedor"},
        "lineas": [{"articulo_id": articulo["id"], "descripcion": "Artículo", "cantidad": "5", "precio": "2.5", "iva": "21"}]}})).await;
    assert_eq!(s.ok("articulos_obtener", json!({"id": articulo["id"]})).await["precio_compra"], "2.50");

    s.ok("impresion_documento_pdf", json!({"id": tique["id"]})).await;
    let datos = s.ok("impresion_datos", json!({"id": tique["id"]})).await;
    assert_eq!(datos["ejemplares"], json!(["Reimpresión"]), "texto del duplicado de la configuración");
}
