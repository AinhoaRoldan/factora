//! Comandos invocables desde la interfaz, uno por caso de uso y agrupados por módulo.

pub mod bancos;
pub mod clientes;
pub mod configuracion;
pub mod documentos;
pub mod empresas;
pub mod utilidades;

use factora_app::ErrorApp;

pub type Resultado<T> = Result<T, ErrorApp>;
