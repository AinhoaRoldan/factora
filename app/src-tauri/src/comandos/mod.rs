//! Comandos invocables desde la interfaz, uno por caso de uso y agrupados por módulo.

pub mod agentes;
pub mod articulos;
pub mod bancos;
pub mod catalogos;
pub mod certificados;
pub mod clientes;
pub mod configuracion;
pub mod correo;
pub mod documentos;
pub mod edicion;
pub mod empresas;
pub mod fiscal;
pub mod impresion;
pub mod informes;
pub mod multiempresa;
pub mod proveedores;
pub mod utilidades;
pub mod verifactu;
pub mod importacion;
pub mod remesas;
pub mod etiquetas;
pub mod variantes;

use factora_app::ErrorApp;

pub type Resultado<T> = Result<T, ErrorApp>;
