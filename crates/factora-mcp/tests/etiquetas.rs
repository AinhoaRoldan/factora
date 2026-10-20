mod comun;

use serde_json::json;

#[tokio::test]
async fn etiquetas_de_correspondencia_y_de_articulos_en_pdf() {
    let s = comun::con_empresa().await;
    for (nombre, cp) in [("Ana", "21240"), ("Luis", "28001")] {
        s.ok("clientes_crear", json!({"datos": {"nombre": nombre, "direccion": "C/ Mayor, 1", "codigo_postal": cp, "poblacion": "Aroche"}})).await;
    }
    s.ok("articulos_crear", json!({"datos": {"codigo": "2937", "descripcion": "Tornillo", "tarifas": [{"precio": "10"}, {}, {}]}})).await;

    let huelva = s.ok("etiquetas_correspondencia", json!({"solicitud": {"codigo_postal": "21", "copias": 2}})).await;
    assert_eq!(huelva["total"], 1);
    assert_eq!(huelva["elementos"][0]["lineas"], json!(["Ana", "C/ Mayor, 1", "21240 Aroche"]));
    assert_eq!(huelva["elementos"][0]["copias"], 2);

    let dir = tempfile::tempdir().unwrap();
    let pdf = dir.path().join("correspondencia.pdf");
    let formato = json!({"filas": 7, "columnas": 2, "margen_superior": 10, "margen_izquierdo": 5, "margen_derecho": 5, "primera": 3});
    s.ok("etiquetas_correspondencia_pdf", json!({"solicitud": {"formato": formato}, "ruta": pdf})).await;
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF-"));
    let mala = s.error("etiquetas_correspondencia_pdf", json!({"solicitud": {"formato": {"filas": 99}}, "ruta": pdf})).await;
    assert_eq!(mala["errores"][0]["campo"], "filas");

    let articulos = s.ok("etiquetas_articulos", json!({"solicitud": {"simbologia": "ean13"}})).await;
    assert_eq!(articulos["elementos"][0]["codigo_barras"], "0000000029377");
    assert_eq!(articulos["elementos"][0]["precio"], "12,10 €");
    let pdf = dir.path().join("articulos.pdf");
    s.ok("etiquetas_articulos_pdf", json!({"solicitud": {"simbologia": "code39", "copias": 5}, "ruta": pdf})).await;
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF-"));
}
