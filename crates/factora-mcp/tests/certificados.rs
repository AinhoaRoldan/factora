mod comun;

use serde_json::json;

const DATOS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../factora-certificados/tests/datos");

#[tokio::test]
async fn importa_comprueba_y_elimina_certificados() {
    let s = comun::con_empresa().await;
    assert_eq!(s.ok("certificados_llavero", json!({})).await["disponible"], false);
    let ruta = format!("{DATOS}/persona-legacy.p12");

    let mal = s.llamar("certificados_importar", json!({"ruta": ruta, "clave": "otra"})).await;
    assert_eq!(mal.is_error, Some(true));

    let c = s.ok("certificados_importar", json!({"ruta": ruta, "clave": "factora"})).await;
    assert_eq!(c["nif_titular"], "99999999R");
    assert_eq!(c["estado"]["tipo"], "vigente");
    assert_eq!(c["clave_guardada"], false);
    let huella = c["huella"].as_str().unwrap().to_string();

    // Sin llavero no se puede recordar; hay que dar la contraseña para usarlo.
    let recordar = s.llamar("certificados_recordar_clave", json!({"huella": huella, "clave": "factora"})).await;
    assert_eq!(recordar.is_error, Some(true));
    assert_eq!(s.llamar("certificados_comprobar", json!({"huella": huella})).await.is_error, Some(true));
    s.ok("certificados_comprobar", json!({"huella": huella, "clave": "factora"})).await;

    // La empresa de pruebas (12345671F) no es la titular; la entidad tampoco.
    assert_eq!(s.ok("certificados_empresa", json!({})).await["total"], 0);
    s.ok("certificados_importar", json!({"ruta": format!("{DATOS}/entidad-ec.p12"), "clave": "factora"})).await;
    assert_eq!(s.ok("certificados_listar", json!({})).await["total"], 2);

    // La empresa elige su certificado en la configuración.
    let mut conf = s.ok("configuracion_obtener", json!({})).await;
    conf["certificado"] = json!(huella.to_uppercase());
    let conf = s.ok("configuracion_actualizar", json!({"configuracion": conf})).await;
    assert_eq!(conf["certificado"], huella);

    s.ok("certificados_eliminar", json!({"huella": huella})).await;
    assert_eq!(s.ok("certificados_listar", json!({})).await["total"], 1);
}
