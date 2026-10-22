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

/// Copia los certificados de prueba a una carpeta temporal (más un fichero que no lo es).
fn carpeta_con_certificados() -> tempfile::TempDir {
    let carpeta = tempfile::tempdir().unwrap();
    for nombre in ["persona-aes.p12", "persona-legacy.p12", "entidad-ec.p12", "persona-sin-clave.p12"] {
        std::fs::copy(format!("{DATOS}/{nombre}"), carpeta.path().join(nombre)).unwrap();
    }
    std::fs::write(carpeta.path().join("notas.txt"), "no es un certificado").unwrap();
    std::fs::write(carpeta.path().join("roto.pfx"), "basura").unwrap();
    carpeta
}

#[tokio::test]
async fn importa_una_carpeta_y_da_el_informe() {
    let s = comun::con_empresa().await;
    let carpeta = carpeta_con_certificados();
    let ruta = carpeta.path().to_str().unwrap();

    let informe = s.ok("certificados_importar_carpeta", json!({"carpeta": ruta, "clave": "factora"})).await;
    // persona-aes y persona-legacy son el mismo certificado con distinto cifrado.
    assert_eq!(informe["importados"], 2, "{informe}");
    assert_eq!(informe["ya_estaban"], 1);
    assert_eq!(informe["clave_incorrecta"], 1, "el que tiene otra contraseña");
    assert_eq!(informe["ilegibles"], 1, "roto.pfx");
    assert_eq!(informe["ficheros"].as_array().unwrap().len(), 5, "notas.txt no cuenta");
    assert_eq!(s.ok("certificados_listar", json!({})).await["total"], 2);

    let otra_vez = s.ok("certificados_importar_carpeta", json!({"carpeta": ruta, "clave": "factora"})).await;
    assert_eq!((otra_vez["importados"].as_u64(), otra_vez["ya_estaban"].as_u64()), (Some(0), Some(3)));

    // Pedir recordar sin llavero es un error; una carpeta que no existe, también.
    let sin_llavero = s.llamar("certificados_importar_carpeta", json!({"carpeta": ruta, "clave": "factora", "recordar": true})).await;
    assert_eq!(sin_llavero.is_error, Some(true));
    let no_existe = s.llamar("certificados_importar_carpeta", json!({"carpeta": format!("{ruta}/nada"), "clave": "x"})).await;
    assert_eq!(no_existe.is_error, Some(true));
}

#[tokio::test]
async fn avisos_de_caducidad_y_acciones_en_bloque() {
    let s = comun::con_empresa().await;
    let carpeta = carpeta_con_certificados();
    s.ok("certificados_importar_carpeta", json!({"carpeta": carpeta.path().to_str().unwrap(), "clave": "factora"})).await;

    let avisos = s.ok("certificados_avisos", json!({})).await;
    assert_eq!((avisos["total"].as_u64(), avisos["caducados"].as_u64()), (Some(2), Some(0)));

    let listado = s.ok("certificados_listar", json!({})).await;
    let huellas: Vec<String> = listado["elementos"].as_array().unwrap().iter().map(|c| c["huella"].as_str().unwrap().to_string()).collect();
    // Sin llavero ninguno tiene contraseña recordada: no hay nada que comprobar ni que olvidar.
    for accion in ["comprobar", "olvidar_claves"] {
        let r = s.ok("certificados_en_bloque", json!({"accion": accion, "huellas": huellas})).await;
        assert_eq!((r["correctos"].as_u64(), r["omitidos"].as_u64()), (Some(0), Some(2)), "{r}");
    }

    let r = s.ok("certificados_en_bloque", json!({"accion": "eliminar", "huellas": [huellas[0], "ffff"]})).await;
    assert_eq!(r["correctos"], 1);
    assert_eq!(r["fallidos"][0]["huella"], "ffff");
    assert_eq!(s.ok("certificados_listar", json!({})).await["total"], 1);
}

#[tokio::test]
async fn usos_de_un_certificado_por_las_empresas() {
    let s = comun::con_empresa().await;
    let c = s.ok("certificados_importar", json!({"ruta": format!("{DATOS}/persona-legacy.p12"), "clave": "factora"})).await;
    let huella = c["huella"].as_str().unwrap().to_string();
    assert_eq!(s.ok("certificados_usos", json!({})).await["total"], 0);

    // ACME lo elige; el índice (ya construido) se actualiza al guardar su configuración.
    let mut conf = s.ok("configuracion_obtener", json!({})).await;
    conf["certificado"] = json!(huella);
    s.ok("configuracion_actualizar", json!({"configuracion": conf})).await;
    let usos = s.ok("certificados_usos", json!({})).await;
    assert_eq!(usos["total"], 1);
    assert_eq!(usos["elementos"][0]["huella"], huella);
    assert_eq!(usos["elementos"][0]["empresas"][0]["nombre"], "ACME");

    // Una segunda empresa, con el mismo certificado.
    s.ok("empresas_crear", json!({"datos": {"nombre": "Beta", "nif": "75546719E", "ejercicio": 2026}})).await;
    let mut conf = s.ok("configuracion_obtener", json!({})).await;
    conf["certificado"] = json!(huella);
    s.ok("configuracion_actualizar", json!({"configuracion": conf})).await;
    assert_eq!(s.ok("certificados_usos", json!({})).await["elementos"][0]["empresas"].as_array().unwrap().len(), 2);
    // Reconstruir desde las empresas da lo mismo.
    let de_cero = s.ok("certificados_usos", json!({"reconstruir": true})).await;
    assert_eq!(de_cero["elementos"][0]["empresas"].as_array().unwrap().len(), 2);
}
