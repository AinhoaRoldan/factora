//! Cuentas bancarias IBAN (ISO 13616).

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorIban {
    #[error("el IBAN «{0}» no tiene un formato válido")]
    Formato(String),
    #[error("los dígitos de control del IBAN «{0}» no son correctos")]
    Control(String),
}

/// Normaliza (sin espacios, en mayúsculas) y valida un IBAN. Para España exige 24 caracteres.
pub fn validar(entrada: &str) -> Result<String, ErrorIban> {
    let iban: String = entrada.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    let error_formato = || ErrorIban::Formato(entrada.trim().to_string());
    let bytes = iban.as_bytes();
    if !(15..=34).contains(&iban.len())
        || !bytes[..2].iter().all(u8::is_ascii_uppercase)
        || !bytes[2..4].iter().all(u8::is_ascii_digit)
        || !bytes.iter().all(u8::is_ascii_alphanumeric)
        || (iban.starts_with("ES") && iban.len() != 24)
    {
        return Err(error_formato());
    }

    // Se mueven los 4 primeros caracteres al final, las letras pasan a 10..35 y el resto mod 97 debe ser 1.
    let resto = iban[4..].bytes().chain(iban[..4].bytes()).fold(0u32, |resto, b| {
        let valor = if b.is_ascii_digit() { u32::from(b - b'0') } else { u32::from(b - b'A') + 10 };
        if valor >= 10 { (resto * 100 + valor) % 97 } else { (resto * 10 + valor) % 97 }
    });
    if resto == 1 { Ok(iban) } else { Err(ErrorIban::Control(iban)) }
}

/// IBAN en grupos de cuatro, como se imprime en documentos: "ES91 2100 0418 …".
pub fn agrupado(iban: &str) -> String {
    iban.as_bytes().chunks(4).map(|g| String::from_utf8_lossy(g).into_owned()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_iban_espanol() {
        assert_eq!(validar("es91 2100 0418 4502 0005 1332"), Ok("ES9121000418450200051332".into()));
        assert_eq!(validar("ES36 1563 8328 2478 8365 3330"), Ok("ES3615638328247883653330".into()));
    }

    #[test]
    fn rechaza_control_y_formato() {
        assert!(matches!(validar("ES9121000418450200051333"), Err(ErrorIban::Control(_))));
        assert!(matches!(validar("ES91210004184502000513"), Err(ErrorIban::Formato(_))));
        assert!(matches!(validar("1234"), Err(ErrorIban::Formato(_))));
    }

    #[test]
    fn valida_iban_extranjero() {
        assert!(validar("DE89 3704 0044 0532 0130 00").is_ok());
    }

    #[test]
    fn agrupa_de_cuatro_en_cuatro() {
        assert_eq!(agrupado("ES9121000418450200051332"), "ES91 2100 0418 4502 0005 1332");
    }
}
