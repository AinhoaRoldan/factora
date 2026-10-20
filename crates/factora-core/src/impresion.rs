//! Reglas de impresión de documentos que no dependen del formato.

use serde::{Deserialize, Serialize};

/// Ejemplar impreso. Solo existe un original del documento (RD 1496/2003): el resto son copias y,
/// si el original ya se imprimió antes, duplicados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Ejemplar {
    Original,
    Copia,
    Duplicado,
}

impl Ejemplar {
    pub fn texto(self) -> &'static str {
        match self {
            Self::Original => "ORIGINAL",
            Self::Copia => "COPIA",
            Self::Duplicado => "DUPLICADO",
        }
    }
}

/// Ejemplares de una impresión de `copias` (≥ 1) según cuántas veces se imprimió antes.
/// Como FactuCont: la primera impresión lleva original y copias; las siguientes, duplicados.
pub fn ejemplares(copias: u32, impresiones_previas: u32) -> Vec<Ejemplar> {
    let copias = copias.max(1) as usize;
    if impresiones_previas > 0 {
        return vec![Ejemplar::Duplicado; copias];
    }
    std::iter::once(Ejemplar::Original).chain(std::iter::repeat_n(Ejemplar::Copia, copias - 1)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primera_impresion_un_original_y_copias() {
        assert_eq!(ejemplares(2, 0), [Ejemplar::Original, Ejemplar::Copia]);
        assert_eq!(ejemplares(0, 0), [Ejemplar::Original]);
    }

    #[test]
    fn reimpresion_solo_duplicados() {
        assert_eq!(ejemplares(2, 1), [Ejemplar::Duplicado, Ejemplar::Duplicado]);
    }
}
