//! Comandos invocables desde la interfaz, uno por caso de uso y agrupados por módulo.

pub mod agentes;
pub mod articulos;
pub mod catalogos;
pub mod clientes;
pub mod correo;
pub mod documentos;
pub mod edicion;
pub mod empresas;
pub mod impresion;
pub mod informes;
pub mod proveedores;
pub mod verifactu;
pub mod fiscal;

use factora_app::ErrorApp;

pub type Resultado<T> = Result<T, ErrorApp>;
