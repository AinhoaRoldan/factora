//! Medición con cientos de certificados (una gestoría). No se ejecuta sola: necesita una carpeta
//! con los .p12 de prueba, todos con la contraseña «factora» salvo los que quieras que fallen.
//!
//! ```text
//! FACTORA_CARPETA_CERTIFICADOS=/ruta/a/200-p12 cargo test -p factora-certificados --test escala --release -- --ignored --nocapture
//! ```
//!
//! Solo lee la carpeta indicada y guarda en un directorio temporal: nunca toca el almacén real.

use std::sync::Arc;
use std::time::Instant;

use factora_app::{GestorCertificados, RelojSistema, SinCustodio};
use factora_certificados::{ArchivoEnDisco, LectorPkcs12, leer_carpeta};

#[test]
#[ignore = "necesita FACTORA_CARPETA_CERTIFICADOS con cientos de .p12 de prueba"]
fn mide_importar_y_listar_cientos_de_certificados() {
    let carpeta = std::env::var("FACTORA_CARPETA_CERTIFICADOS").expect("indica FACTORA_CARPETA_CERTIFICADOS");
    // Con FACTORA_DATOS_SALIDA los certificados quedan en `<esa carpeta>/certificados`, para abrir
    // la aplicación con `FACTORA_DATOS=<esa carpeta>` y probar la pantalla (siempre una carpeta de pruebas).
    let temporal = tempfile::tempdir().unwrap();
    let datos = std::env::var_os("FACTORA_DATOS_SALIDA").map(std::path::PathBuf::from).unwrap_or_else(|| temporal.path().to_path_buf());
    let gestor = GestorCertificados::new(
        Arc::new(LectorPkcs12),
        Arc::new(ArchivoEnDisco::new(datos.join("certificados")).unwrap()),
        Arc::new(SinCustodio),
        Arc::new(RelojSistema),
    );

    let t = Instant::now();
    let ficheros = leer_carpeta(std::path::Path::new(&carpeta)).unwrap();
    println!("leer {} ficheros: {:?}", ficheros.len(), t.elapsed());

    let t = Instant::now();
    let informe = gestor.importar_varios(&ficheros, "factora", false).unwrap();
    println!(
        "importar (una contraseña común): {:?} -> {} importados, {} ya estaban, {} con otra contraseña, {} ilegibles",
        t.elapsed(),
        informe.importados,
        informe.ya_estaban,
        informe.clave_incorrecta,
        informe.ilegibles
    );

    let t = Instant::now();
    let lista = gestor.listar().unwrap();
    println!("listar {}: {:?}", lista.len(), t.elapsed());

    let t = Instant::now();
    let resumen = gestor.resumen_caducidades().unwrap();
    println!("resumen de caducidades {resumen:?}: {:?}", t.elapsed());

    let t = Instant::now();
    let otra_vez = gestor.importar_varios(&ficheros, "factora", false).unwrap();
    println!("importar otra vez (todos ya estaban): {:?} -> {} ya estaban", t.elapsed(), otra_vez.ya_estaban);
}
