//! Escribe la declaración responsable de esta versión: `cargo run -p factora-print --example
//! declaracion -- salida.pdf` (o `salida.txt` para el texto plano).

fn main() {
    let ruta = std::env::args().nth(1).expect("uso: declaracion <salida.pdf|salida.txt>");
    let declaracion = factora_app::declaracion_responsable();
    let contenido =
        if ruta.ends_with(".txt") { declaracion.a_texto().into_bytes() } else { factora_print::declaracion_pdf(&declaracion).expect("no se pudo generar el PDF") };
    std::fs::write(&ruta, contenido).expect("no se pudo escribir el fichero");
    println!("{ruta}{}", if declaracion.lista_para_firmar() { "" } else { " (BORRADOR: no firmar)" });
}
