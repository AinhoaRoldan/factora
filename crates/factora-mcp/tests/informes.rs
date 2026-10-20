mod comun;

use serde_json::json;

#[tokio::test]
async fn listados_y_estadisticas_en_tabla_pdf_y_csv() {
    let s = comun::con_empresa().await;
    s.ok("clientes_crear", json!({"datos": {"nombre": "Ana", "nif": "75546719E"}})).await;
    for (cantidad, precio) in [("2", "10"), ("1", "5")] {
        s.ok("documentos_crear", json!({"datos": {"tipo": "factura", "fecha": "2026-03-01", "tercero": {"id": 1},
            "lineas": [{"codigo": "A", "descripcion": "Tornillo", "cantidad": cantidad, "precio": precio, "iva": "21"}]}}))
            .await;
    }

    let consumo = s.ok("informes_generar", json!({"solicitud": {"informe": "consumo_articulos"}})).await;
    assert_eq!(consumo["filas"][0], json!(["A", "Tornillo", "3", "25,00 €"]));
    let facturas = s.ok("informes_generar", json!({"solicitud": {"informe": "documentos", "tipo": "factura", "desde": "2026-03-01"}})).await;
    assert_eq!(facturas["totales"][5], "30,25 €");

    let dir = tempfile::tempdir().unwrap();
    let pdf = dir.path().join("cobros.pdf");
    s.ok("informes_pdf", json!({"solicitud": {"informe": "cobros", "pagados": false}, "ruta": pdf})).await;
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF-"));
    let csv = dir.path().join("clientes.csv");
    s.ok("informes_csv", json!({"solicitud": {"informe": "consumo_clientes"}, "ruta": csv})).await;
    assert!(std::fs::read_to_string(&csv).unwrap().starts_with("NIF;Cliente;Documentos;Importe\r\n75546719E;Ana;2;25,00"));
}
