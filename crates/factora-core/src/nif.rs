//! Identificadores fiscales españoles: NIF de persona física (DNI), NIE y NIF de entidad (CIF).

use serde::Serialize;
use thiserror::Error;

const LETRAS_DNI: &[u8; 23] = b"TRWAGMYFPDXBNJZSQVHLCKE";
const LETRAS_CONTROL_CIF: &[u8; 10] = b"JABCDEFGHI";
const LETRAS_ENTIDAD: &str = "ABCDEFGHJNPQRSUVW";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum TipoNif {
    PersonaFisica,
    Extranjero,
    Entidad,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorNif {
    #[error("el NIF «{0}» no tiene un formato español válido")]
    Formato(String),
    #[error("el carácter de control del NIF «{0}» no es correcto")]
    Control(String),
}

/// Normaliza (mayúsculas, sin espacios ni guiones) y valida un NIF, NIE o CIF.
pub fn validar(entrada: &str) -> Result<(String, TipoNif), ErrorNif> {
    let nif: String = entrada
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '.')
        .collect::<String>()
        .to_uppercase();
    let error_formato = || ErrorNif::Formato(entrada.trim().to_string());
    if nif.len() != 9 || !nif.is_ascii() {
        return Err(error_formato());
    }
    let (primero, resto) = nif.split_at(1);
    let (cuerpo, control) = resto.split_at(7);
    let control = control.as_bytes()[0];
    let primero = primero.as_bytes()[0];

    let tipo = if primero.is_ascii_digit() {
        TipoNif::PersonaFisica
    } else if matches!(primero, b'X' | b'Y' | b'Z') {
        TipoNif::Extranjero
    } else if LETRAS_ENTIDAD.as_bytes().contains(&primero) {
        TipoNif::Entidad
    } else {
        return Err(error_formato());
    };
    if !cuerpo.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error_formato());
    }

    let valido = match tipo {
        TipoNif::PersonaFisica => control == letra_dni(&nif[..8]),
        TipoNif::Extranjero => {
            let prefijo = char::from(b'0' + (primero - b'X'));
            control == letra_dni(&format!("{prefijo}{cuerpo}"))
        }
        TipoNif::Entidad => control_cif_valido(primero, cuerpo, control),
    };
    if valido { Ok((nif, tipo)) } else { Err(ErrorNif::Control(nif)) }
}

fn letra_dni(numero: &str) -> u8 {
    let n: u32 = numero.parse().expect("8 dígitos");
    LETRAS_DNI[(n % 23) as usize]
}

fn control_cif_valido(letra: u8, cuerpo: &str, control: u8) -> bool {
    let suma: u32 = cuerpo
        .bytes()
        .map(|b| u32::from(b - b'0'))
        .enumerate()
        .map(|(i, d)| if i % 2 == 0 { (d * 2) / 10 + (d * 2) % 10 } else { d })
        .sum();
    let digito = (10 - suma % 10) % 10;
    let como_digito = b'0' + u8::try_from(digito).expect("0..=9");
    let como_letra = LETRAS_CONTROL_CIF[digito as usize];
    match letra {
        b'P' | b'Q' | b'R' | b'S' | b'N' | b'W' => control == como_letra,
        b'A' | b'B' | b'E' | b'H' => control == como_digito,
        _ => control == como_digito || control == como_letra,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_dni() {
        assert_eq!(validar("75546719E"), Ok(("75546719E".into(), TipoNif::PersonaFisica)));
        assert_eq!(validar(" 12.345.671-f "), Ok(("12345671F".into(), TipoNif::PersonaFisica)));
        assert_eq!(validar("75546719A"), Err(ErrorNif::Control("75546719A".into())));
    }

    #[test]
    fn valida_nie() {
        assert_eq!(validar("X1234567L"), Ok(("X1234567L".into(), TipoNif::Extranjero)));
        assert!(validar("X1234567A").is_err());
    }

    #[test]
    fn valida_cif() {
        assert_eq!(validar("B12345674"), Ok(("B12345674".into(), TipoNif::Entidad)));
        assert_eq!(validar("Q1234567D"), Ok(("Q1234567D".into(), TipoNif::Entidad)));
        assert!(validar("B1234567D").is_err());
        assert!(validar("Q12345674").is_err());
    }

    #[test]
    fn rechaza_formatos_extranjeros_o_incompletos() {
        assert!(matches!(validar("FR123456789"), Err(ErrorNif::Formato(_))));
        assert!(matches!(validar("1234"), Err(ErrorNif::Formato(_))));
    }
}
