//! Contraseñas de los certificados en el llavero del sistema: Secret Service (GNOME Keyring,
//! KWallet) en Linux, Administrador de credenciales en Windows y Llavero en macOS.

use std::sync::OnceLock;

use factora_app::CustodioClaves;
use zeroize::Zeroizing;

const SERVICIO: &str = "Factora";

#[derive(Default)]
pub struct LlaveroSistema {
    disponible: OnceLock<bool>,
}

impl LlaveroSistema {
    pub fn new() -> Self {
        Self::default()
    }

    /// Se comprueba la primera vez que hace falta (sin sesión gráfica puede no haber llavero).
    fn hay_llavero(&self) -> bool {
        *self.disponible.get_or_init(|| {
            entrada("comprobacion").is_ok_and(|e| matches!(e.get_password(), Ok(_) | Err(keyring::Error::NoEntry)))
        })
    }
}

fn entrada(huella: &str) -> keyring::Result<keyring::Entry> {
    keyring::Entry::new(SERVICIO, &format!("certificado-{huella}"))
}

impl CustodioClaves for LlaveroSistema {
    fn disponible(&self) -> bool {
        self.hay_llavero()
    }

    fn guardar(&self, huella: &str, clave: &str) -> Result<(), String> {
        if !self.hay_llavero() {
            return Err("no hay un llavero del sistema donde guardar la contraseña".into());
        }
        entrada(huella).and_then(|e| e.set_password(clave)).map_err(|e| format!("no se pudo guardar la contraseña en el llavero: {e}"))
    }

    fn leer(&self, huella: &str) -> Option<Zeroizing<String>> {
        if !self.hay_llavero() {
            return None;
        }
        entrada(huella).ok()?.get_password().ok().map(Zeroizing::new)
    }

    fn borrar(&self, huella: &str) {
        if self.hay_llavero()
            && let Ok(e) = entrada(huella)
        {
            let _ = e.delete_credential();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Escribe, lee y borra una entrada de prueba en el llavero real del usuario.
    #[test]
    #[ignore = "usa el llavero del sistema"]
    fn guarda_lee_y_borra_en_el_llavero() {
        let llavero = LlaveroSistema::new();
        assert!(llavero.disponible());
        llavero.guardar("00prueba", "secreta").unwrap();
        assert_eq!(llavero.leer("00prueba").as_deref().map(String::as_str), Some("secreta"));
        llavero.borrar("00prueba");
        assert!(llavero.leer("00prueba").is_none());
    }
}
