//! Lectura de PKCS#12 generados con OpenSSL (certificados inventados, de una AC de pruebas).

use factora_app::{ErrorLectura, LectorCertificados};
use factora_certificados::LectorPkcs12;

const PERSONA_AES: &[u8] = include_bytes!("datos/persona-aes.p12");
const PERSONA_LEGACY: &[u8] = include_bytes!("datos/persona-legacy.p12");
const ENTIDAD_EC: &[u8] = include_bytes!("datos/entidad-ec.p12");
const PERSONA_SIN_CLAVE: &[u8] = include_bytes!("datos/persona-sin-clave.p12");

#[test]
fn lee_pbes2_con_aes_y_el_formato_antiguo_con_rc2_y_3des() {
    let moderno = LectorPkcs12.leer(PERSONA_AES, "factora").unwrap();
    let antiguo = LectorPkcs12.leer(PERSONA_LEGACY, "factora").unwrap();
    assert_eq!(moderno.datos, antiguo.datos);
    assert_eq!(moderno.clave_privada, antiguo.clave_privada);
    let d = moderno.datos;
    assert_eq!(d.titular, "PRUEBA ANA - 99999999R");
    assert_eq!(d.nif_titular.as_deref(), Some("99999999R"));
    assert_eq!(d.nif_entidad, None);
    assert_eq!(d.emisor, "AC FACTORA PRUEBAS");
    assert_eq!(d.numero_serie, "1234");
    assert_eq!(d.huella.len(), 64);
    assert!(d.autenticacion_cliente);
    // Primero el del titular y después el de la AC.
    assert_eq!(moderno.cadena.len(), 2);
}

#[test]
fn certificado_de_representante_con_clave_de_curva_eliptica() {
    let d = LectorPkcs12.leer(ENTIDAD_EC, "factora").unwrap().datos;
    assert_eq!(d.entidad.as_deref(), Some("TALLERES PRUEBA SL"));
    assert_eq!(d.nif_entidad.as_deref(), Some("B12345674"));
    assert!(d.sirve_para("B12345674") && d.sirve_para("99999999R"));
}

#[test]
fn contrasena_incorrecta_vacia_y_ficheros_que_no_son_pkcs12() {
    for p12 in [PERSONA_AES, PERSONA_LEGACY, ENTIDAD_EC] {
        assert!(matches!(LectorPkcs12.leer(p12, "otra"), Err(ErrorLectura::ClaveIncorrecta)));
    }
    assert!(LectorPkcs12.leer(PERSONA_SIN_CLAVE, "").is_ok());
    assert!(matches!(LectorPkcs12.leer(b"no soy un certificado", "x"), Err(ErrorLectura::Formato(_))));
    let mut cortado = PERSONA_AES.to_vec();
    cortado.truncate(500);
    assert!(matches!(LectorPkcs12.leer(&cortado, "factora"), Err(ErrorLectura::Formato(_))));
}
