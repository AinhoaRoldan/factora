//! Genera un PDF de muestra para revisar la plantilla: `cargo run -p factora-print --example muestra -- salida.pdf`.

use factora_app::{DocumentoImprimible, Maquetador};
use factora_core::documento::TipoDocumento;
use factora_print::MaquetadorTypst;

fn main() {
    let salida = std::env::args().nth(1).unwrap_or_else(|| "muestra.pdf".into());
    let mut datos = DocumentoImprimible::ejemplo(TipoDocumento::Factura);
    datos.ejemplares = vec!["ORIGINAL".into(), "COPIA".into()];
    // Con el QR tributario de Veri*factu, como sale en una factura registrada.
    datos.qr = Some("https://www2.agenciatributaria.gob.es/wlpl/TIKE-CONT/ValidarQR?nif=12345671F&numserie=2600001&fecha=22-10-2026&importe=121.00".into());
    if std::env::args().nth(2).as_deref() == Some("completa") {
        completar(&mut datos);
    }
    let pdf = MaquetadorTypst.documento(MaquetadorTypst.plantilla_por_defecto(TipoDocumento::Factura), &datos).unwrap();
    std::fs::write(&salida, pdf).unwrap();
    println!("{salida}");
}

/// Rellena todos los bloques opcionales de la plantilla para revisarla.
fn completar(d: &mut DocumentoImprimible) {
    let mut linea = d.lineas[0].clone();
    d.lineas.insert(0, factora_app::LineaImprimible { descripcion: "Obra de la calle Mayor, 12".into(), comentario: true, ..linea.clone() });
    for (codigo, descripcion) in [("TOR-08", "Tornillo hexagonal M8 x 40 cincado"), ("TAC-10", "Taco de nailon 10 mm")] {
        linea.codigo = codigo.into();
        linea.descripcion = descripcion.into();
        linea.descuento = "7,5 %".into();
        d.lineas.push(linea.clone());
    }
    d.hay_descuentos = true;
    d.empresa.direccion = "Calle sin número".into();
    d.empresa.poblacion = "21240 Aroche (Huelva)".into();
    d.empresa.iban = "ES91 2100 0418 4502 0005 1332".into();
    d.tercero.direccion = "Avenida de Andalucía, 3".into();
    d.tercero.poblacion = "21200 Aracena (Huelva)".into();
    d.descuento_general = Some("5 %".into());
    d.retencion = Some("Retención IRPF 15 %: -3,00 €".into());
    d.forma_pago = Some("30/60 días".into());
    d.plazos = vec![
        factora_app::PlazoImprimible { vencimiento: "15/02/2026".into(), importe: "10,60 €".into(), pagado: true },
        factora_app::PlazoImprimible { vencimiento: "15/03/2026".into(), importe: "10,60 €".into(), pagado: false },
    ];
    d.notas = "Gracias por su confianza.".into();
    d.qr = Some("https://www2.agenciatributaria.gob.es/wlpl/TIKE-CONT/ValidarQR?nif=12345671F&numserie=2600001&fecha=15-01-2026&importe=24.20".into());
    d.aviso = Some("Rectifica la factura 2600001 de 10/01/2026. Motivo: devolución".into());
}
