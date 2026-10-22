//! Validación de XML contra los esquemas oficiales de ISO 20022 (`esquemas/*.xsd`) con `xmllint`.
//! Solo para pruebas: las que la usan van marcadas `#[ignore]` porque necesitan libxml2.

use std::path::PathBuf;
use std::process::Command;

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
