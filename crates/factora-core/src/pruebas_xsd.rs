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

fn huella(texto: &str) -> u64 {
    texto.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
