//! Importador desde FactuCont 5 (adaptador del puerto [`factora_app::LectorFactuCont`]).
//!
//! - [`dbf`]: lector de ficheros dBase III/IV (y escritor, para pruebas y muestras).
//! - [`ini`]: ficheros INI de FactuCont.
//! - [`traduccion`]: funciones puras de registro de FactuCont → datos de Factora.
//! - [`variantes`]: tallas, colores y lotes (`TALLASYC`, `TRAZABIL`, columnas de `CONTENI`).
//! - [`LectorDbf`]: recorre la carpeta de FactuCont (`EMPRESA.dbf`, `FactuCont.ini` y una
//!   subcarpeta por empresa con `CLIENTE.dbf`, `INGRESO1.dbf`…, `Empresa.ini`).
//! - [`muestra`]: carpeta de FactuCont sintética para pruebas de extremo a extremo.

pub mod dbf;
pub mod ini;
mod lector;
pub mod muestra;
pub mod traduccion;
pub mod variantes;

pub use lector::LectorDbf;
