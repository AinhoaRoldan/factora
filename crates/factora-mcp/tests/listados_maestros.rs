mod comun;

use serde_json::json;

/// Tarifa, existencias, inventario, fichas y liquidación de vendedores a través de informes_*.
#[tokio::test]
async fn listados_de_maestros() {
    let s = comun::con_empresa().await;
    let vendedor = s.ok("agentes_crear", json!({"datos": {"nombre": "Eva", "comision": "10"}})).await;
    s.ok("proveedores_crear", json!({"datos": {"nombre": "Suministros", "contacto": "Juan"}})).await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Ana", "nif": "75546719E", "agente_id": vendedor["id"]}})).await;
    let tornillo = s
        .ok("articulos_crear", json!({"datos": {"codigo": "TOR", "descripcion": "Tornillo", "familia": "Tornillería", "precio_compra": "5",
            "tarifas": [{"precio": "10"}, {}, {}], "existencias_iniciales": "4", "existencias_minimas": "10"}}))
        .await;
    s.ok("documentos_crear", json!({"emitir": true, "datos": {"tipo": "tique", "fecha": "2026-03-01", "agente_id": vendedor["id"],
        "lineas": [{"articulo_id": tornillo["id"], "codigo": "TOR", "descripcion": "Tornillo", "cantidad": "1", "precio": "10", "iva": "21"}]}}))
        .await;

    let sesion = &s;
    let generar = move |solicitud: serde_json::Value| async move { sesion.ok("informes_generar", json!({"solicitud": solicitud})).await };
    let tarifa = generar(json!({"informe": "tarifa_precios", "tarifa": 1, "con_iva": false})).await;
    assert_eq!(tarifa["filas"][0], json!(["TOR", "Tornillo", "Tornillería", "21 %", "10,00 €"]));
    let bajo = generar(json!({"informe": "existencias", "bajo_minimos": true})).await;
    assert_eq!(bajo["filas"][0][3], "3");
    let inventario = generar(json!({"informe": "inventario"})).await;
    assert_eq!(inventario["totales"][4], "15,00 €");
    let al_dia = generar(json!({"informe": "inventario", "fecha": "2026-02-28"})).await;
    assert_eq!(al_dia["totales"][4], "20,00 €");
    let clientes = generar(json!({"informe": "listado_clientes", "agente_id": vendedor["id"]})).await;
    assert_eq!((clientes["filas"][0][1].as_str(), clientes["subtitulo"].as_str()), (Some("Ana"), Some("Agente Eva")));
    assert_eq!(generar(json!({"informe": "listado_proveedores"})).await["filas"][0][4], "Juan");
    let vendedores = generar(json!({"informe": "liquidacion_vendedores"})).await;
    assert_eq!(vendedores["filas"][0], json!(["001", "Eva", "1", "10,00 €", "1,00 €"]));

    let catalogo = s.ok("informes_catalogo", json!({})).await;
    let ids: Vec<_> = catalogo["elementos"].as_array().unwrap().iter().map(|d| d["informe"].as_str().unwrap().to_string()).collect();
    for id in ["tarifa_precios", "existencias", "inventario", "listado_clientes", "listado_proveedores", "liquidacion_vendedores"] {
        assert!(ids.contains(&id.to_string()), "{id}");
    }
}
