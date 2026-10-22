//! El cliente contra un servidor HTTP local (sin red ni AEAT). El TLS mutuo con certificado se
//! prueba a mano contra el entorno de pruebas de la AEAT.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use factora_aeat::ClienteHttpsAeat;
use factora_app::{ClienteAeat, Identidad, LectorCertificados};
use factora_certificados::LectorPkcs12;

const P12: &[u8] = include_bytes!("../../factora-certificados/tests/datos/persona-aes.p12");

fn identidad() -> Identidad {
    LectorPkcs12.leer(P12, "factora").unwrap()
}

/// Servidor de un solo uso: lee la petición completa y contesta con `estado` y `cuerpo`.
fn servidor(estado: &'static str, cuerpo: &'static str) -> (String, thread::JoinHandle<String>) {
    let escucha = TcpListener::bind("127.0.0.1:0").unwrap();
    let direccion = escucha.local_addr().unwrap().to_string();
    let hilo = thread::spawn(move || {
        let (mut conexion, _) = escucha.accept().unwrap();
        let mut recibido = Vec::new();
        let mut trozo = [0u8; 4096];
        loop {
            let n = conexion.read(&mut trozo).unwrap();
            recibido.extend_from_slice(&trozo[..n]);
            let texto = String::from_utf8_lossy(&recibido).to_string();
            if let Some((cabecera, cuerpo)) = texto.split_once("\r\n\r\n") {
                let longitud = cabecera
                    .lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
                    .unwrap_or(0);
                if cuerpo.len() >= longitud {
                    break;
                }
            }
            assert!(n > 0, "la conexión se cerró antes de tiempo");
        }
        let respuesta = format!("HTTP/1.1 {estado}\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}", cuerpo.len());
        conexion.write_all(respuesta.as_bytes()).unwrap();
        String::from_utf8_lossy(&recibido).to_string()
    });
    (direccion, hilo)
}

#[test]
fn envia_el_sobre_y_devuelve_el_cuerpo_aunque_sea_un_error_http() {
    for (estado, cuerpo) in [("200 OK", "<ok/>"), ("500 Internal Server Error", "<env:Fault>fallo</env:Fault>")] {
        let (direccion, hilo) = servidor(estado, cuerpo);
        let cliente = ClienteHttpsAeat::new().con_servidor_de_pruebas(direccion.clone());
        let respuesta = cliente.enviar(&format!("http://{direccion}/ws/VerifactuSOAP"), "<sobre>ñ</sobre>", &identidad()).unwrap();
        assert_eq!(respuesta, cuerpo);
        let peticion = hilo.join().unwrap();
        assert!(peticion.starts_with("POST /ws/VerifactuSOAP HTTP/1.1"), "{peticion}");
        assert!(peticion.to_lowercase().contains("content-type: text/xml; charset=utf-8"));
        assert!(peticion.ends_with("<sobre>ñ</sobre>"));
    }
}

#[test]
fn rechaza_destinos_que_no_son_de_la_aeat_y_avisa_si_no_hay_servidor() {
    let cliente = ClienteHttpsAeat::new();
    let e = cliente.enviar("https://ejemplo.com/ws", "<x/>", &identidad()).unwrap_err();
    assert!(e.contains("destino no permitido"), "{e}");
    let libre = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
    let cliente = ClienteHttpsAeat::new().con_servidor_de_pruebas(libre.clone());
    assert!(cliente.enviar(&format!("http://{libre}/ws"), "<x/>", &identidad()).is_err());
}
