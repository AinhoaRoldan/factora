//! Declaración responsable de esta versión de Factora (los datos del productor son provisionales:
//! hay que completarlos y sustituirlos por los definitivos antes de firmarla).

use factora_core::declaracion::{self, Declaracion, Productor, Sistema};

use crate::envio_aeat::{FABRICANTE_NIF, FABRICANTE_NOMBRE};

pub const SISTEMA_NOMBRE: &str = "Factora";
/// Código identificador del sistema (dos caracteres), el mismo que va en cada registro.
pub const SISTEMA_CODIGO: &str = "FA";

/// Productor del programa. Dirección, contacto, lugar y fecha de la firma: por completar.
pub fn productor() -> Productor {
    Productor {
        es_persona: true,
        nombre: FABRICANTE_NOMBRE.into(),
        nif: FABRICANTE_NIF.into(),
        direccion: None,
        telefono: None,
        email: None,
        web: None,
        lugar_firma: None,
        fecha_firma: None,
    }
}

/// La declaración responsable de la versión actual.
pub fn declaracion_responsable() -> Declaracion {
    declaracion::generar(
        &productor(),
        &Sistema { nombre: SISTEMA_NOMBRE.into(), codigo: SISTEMA_CODIGO.into(), version: env!("CARGO_PKG_VERSION").into() },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn es_un_borrador_con_los_datos_del_sistema_y_lo_que_falta() {
        let d = declaracion_responsable();
        assert!(!d.lista_para_firmar());
        assert_eq!(d.apartados[0].valor, "Factora");
        assert_eq!(d.apartados[1].valor, "FA");
        assert_eq!(d.apartados[2].valor, env!("CARGO_PKG_VERSION"));
        assert!(d.datos_pendientes.iter().any(|p| p.starts_with("1.j")));
        assert!(!d.requisitos_pendientes.is_empty());
    }
}
