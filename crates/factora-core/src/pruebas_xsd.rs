//! Validación de XML contra los esquemas oficiales de ISO 20022 (`esquemas/*.xsd`) con `xmllint`.
//! Solo para pruebas: las que la usan van marcadas `#[ignore]` porque necesitan libxml2.

use std::path::PathBuf;
use std::process::Command;

use sha2::Digest;

/// Valida `xml` contra `esquemas/<esquema>.xsd`; si no valida, falla con la salida de `xmllint`.
pub fn validar(esquema: &str, xml: &str) {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let xsd = base.join("esquemas").join(format!("{esquema}.xsd"));
    let fichero = std::env::temp_dir().join(format!("factora-{esquema}-{}-{:x}.xml", std::process::id(), huella(xml)));
    std::fs::write(&fichero, xml).unwrap();
    let salida = Command::new("xmllint")
        .arg("--noout")
        .arg("--schema")
        .arg(&xsd)
        .arg(&fichero)
        .output()
        .expect("hace falta xmllint (libxml2) para esta prueba");
    let _ = std::fs::remove_file(&fichero);
    assert!(salida.status.success(), "no valida contra {esquema}.xsd:\n{}", String::from_utf8_lossy(&salida.stderr));
}

/// Valida `xml` (elemento raíz `RegFactuSistemaFacturacion`…) contra los esquemas de la AEAT de
/// `esquemas/aeat`. El catálogo resuelve en local el esquema de firmas del W3C que importan.
pub fn validar_aeat(esquema: &str, xml: &str) {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("esquemas").join("aeat");
    let fichero = std::env::temp_dir().join(format!("factora-aeat-{}-{:x}.xml", std::process::id(), huella(xml)));
    std::fs::write(&fichero, xml).unwrap();
    let salida = Command::new("xmllint")
        .env("XML_CATALOG_FILES", base.join("catalogo.xml"))
        .arg("--noout")
        .arg("--schema")
        .arg(base.join(esquema))
        .arg(&fichero)
        .output()
        .expect("hace falta xmllint (libxml2) para esta prueba");
    let _ = std::fs::remove_file(&fichero);
    assert!(salida.status.success(), "no valida contra {esquema}:\n{}", String::from_utf8_lossy(&salida.stderr));
}

/// Las copias de `esquemas/` son idénticas a las descargadas de iso20022.org (SHA-256 anotado en
/// `esquemas/LEEME.md`); si git o un editor las tocan (fin de línea…), esta prueba avisa.
#[test]
fn los_esquemas_son_copias_sin_modificar_de_los_oficiales() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("esquemas");
    for (fichero, sha) in [
        ("pain.008.001.02.xsd", "7900F72A3A0D872A99E5BE1C7A94586C59E412BF9781EA4C4E78959F84191CD6"),
        ("pain.002.001.03.xsd", "DFB211E63F09825EA89F0CEEE870DB9E82AB2840FBE8B8148D9C4C2A9A99FD87"),
        ("camt.054.001.02.xsd", "7FF18DD9CEB927EA6576CC1C367B1E14AA10DF3332B21629E1CA5D001FA4CADA"),
    ] {
        let texto = std::fs::read_to_string(base.join(fichero)).unwrap();
        assert_eq!(crate::verifactu::sha256(&texto), sha, "{fichero} no es la copia oficial");
    }
}

fn huella(texto: &str) -> u64 {
    texto.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// Igual para los de la AEAT (`esquemas/aeat/LEEME.md`).
#[test]
fn los_esquemas_de_la_aeat_son_copias_sin_modificar() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("esquemas").join("aeat");
    for (fichero, sha) in [
        ("SuministroLR.xsd", "CBDAC8D427CC5AB5D77CA48974CAB0F35D6BB819C4C66DB361681E3710AEBA36"),
        ("SuministroInformacion.xsd", "EE4C1655175644DE44C4C25055FFEB8E5F4BB4BC3834CE8254D4222EF18C8AA1"),
        ("RespuestaSuministro.xsd", "82ACF80F785643CAAC13087AAE66808ED721A13F08CA5218CF8AE81B695549EF"),
        ("ConsultaLR.xsd", "BF2CDB8FC4B95B291757A72B76D8FFFCA06A6D30D9329122CA2FD6B2D5F8F1B1"),
        ("RespuestaConsultaLR.xsd", "DE35063ACB8D9ba0d6ae51acc6b595de9c2b12333250e95e13108ef5f2670d45"),
        ("SistemaFacturacion.wsdl", "05919120708FF7650612FA6683C9336EAF919335D9A4DB10E86759190AF48602"),
        ("xmldsig-core-schema.xsd", "D102AD3DF7664C307E0C2C776BA4A90513B1969974D8A940BAE1A77F9F21E15D"),
    ] {
        let bytes = std::fs::read(base.join(fichero)).unwrap();
        let obtenido: String = sha2::Sha256::digest(&bytes).iter().map(|b| format!("{b:02X}")).collect();
        assert_eq!(obtenido, sha.to_uppercase(), "{fichero} no es la copia oficial");
    }
}
