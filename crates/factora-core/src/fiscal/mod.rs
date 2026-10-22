//! Contabilidad fiscal: libros registro, modelos de la AEAT (303, 130, 111, 115, 347, 390, 180,
//! 190) y bienes de inversión, con los ficheros de presentación de los modelos anuales (diseños de
//! registro de la AEAT) y sus resúmenes imprimibles. No hay presentación telemática ni certificados.
//!
//! Los números de casilla citados en la documentación de cada modelo son los que se han podido
//! contrastar; el resto se nombran de forma descriptiva (ver `docs/spec/07-fiscal.md`).

pub mod aeat;
pub mod autoliquidaciones;
pub mod bienes;
pub mod csv;
pub mod epigrafes;
pub mod fichero390;
pub mod impresos;
pub mod irpf;
pub mod iva;
pub mod libros;
pub mod liquidacion;
pub mod periodo;
pub mod presentacion;
pub mod registro;
pub mod reordenar;
pub mod retenciones;
pub mod terceros;
