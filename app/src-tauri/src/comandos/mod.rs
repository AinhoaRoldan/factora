//! Comandos invocables desde la interfaz, uno por caso de uso y agrupados por módulo.

pub mod clientes;
pub mod correo;
pub mod documentos;
pub mod empresas;
pub mod impresion;
pub mod informes;
pub mod verifactu;

use factora_app::ErrorApp;

pub type Resultado<T> = Result<T, ErrorApp>;
