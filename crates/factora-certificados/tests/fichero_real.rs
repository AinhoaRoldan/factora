//! Prueba con un certificado real, fuera del repositorio:
//! `FACTORA_P12=<ruta> FACTORA_P12_CLAVE=<contraseña> cargo test -p factora-certificados -- --ignored`

use factora_app::{ErrorLectura, LectorCertificados};
use factora_certificados::LectorPkcs12;

#[test]
#[ignore = "necesita un certificado real en FACTORA_P12"]
fn lee_un_certificado_real() {
    let ruta = std::env::var("FACTORA_P12").expect("FACTORA_P12");
    let clave = std::env::var("FACTORA_P12_CLAVE").expect("FACTORA_P12_CLAVE");
    let pkcs12 = std::fs::read(ruta).unwrap();
    let identidad = LectorPkcs12.leer(&pkcs12, &clave).unwrap();
    let d = &identidad.datos;
    println!("{} ({:?}) emitido por {}, del {} al {}, cliente TLS: {}", d.titular, d.nif_titular, d.emisor, d.valido_desde, d.valido_hasta, d.autenticacion_cliente);
    println!("clave privada: {} bytes; cadena: {} certificados", identidad.clave_privada.len(), identidad.cadena.len());
    assert!(!identidad.clave_privada.is_empty());
    assert!(matches!(LectorPkcs12.leer(&pkcs12, "no-es-la-clave"), Err(ErrorLectura::ClaveIncorrecta)));
}
