//! Comandos invocables desde la interfaz, uno por caso de uso y agrupados por módulo.

pub mod clientes;
pub mod documentos;
pub mod empresas;
pub mod agentes;
pub mod articulos;
pub mod catalogos;
pub mod edicion;
pub mod proveedores;

use factora_app::ErrorApp;

pub type Resultado<T> = Result<T, ErrorApp>;
