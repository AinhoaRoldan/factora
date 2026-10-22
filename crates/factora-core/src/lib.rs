//! Dominio de Factora.
//!
//! Este crate solo contiene reglas de negocio puras: no accede a disco, red ni reloj.
//! Las reglas de cálculo reproducen las observadas en FactuCont 5 (ver
//! `docs/hallazgos-demo.md`), salvo donde Factora corrige un defecto de forma intencionada;
//! esos casos están marcados como **diferencia intencionada** en la documentación.

pub mod agente;
pub mod albaranes;
pub mod articulo;
pub mod banco;
pub mod calculo;
pub mod certificado;
pub mod cliente;
pub mod codigo_barras;
pub mod configuracion;
pub mod correo;
pub mod dinero;
pub mod documento;
pub mod edicion;
pub mod ejercicio;
pub mod empresa;
pub mod fiscal;
pub mod iban;
pub mod impresion;
pub mod informes;
pub mod listas;
pub mod nif;
pub mod plazos;
pub mod proveedor;
pub mod validacion;
pub mod verifactu;
pub mod verifactu_xml;
pub mod envio_aeat;
pub mod declaracion;
pub mod letras;
pub mod sepa;
pub mod recibos;
pub mod devoluciones;
pub mod etiquetas;
pub mod listados_maestros;
pub mod variantes;
pub mod trazabilidad;
pub mod importacion_csv;
pub mod copias_programadas;
pub mod empresas_csv;

#[cfg(test)]
mod pruebas_xsd;
