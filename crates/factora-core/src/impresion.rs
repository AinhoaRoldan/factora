//! Reglas de impresión de documentos que no dependen del formato.

use serde::{Deserialize, Serialize};

use crate::configuracion::Configuracion;
use crate::variantes::ConfiguracionVariantes;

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
    /// Texto por omisión del ejemplar.
    pub fn texto(self) -> &'static str {
        match self {
            Self::Original => "ORIGINAL",
            Self::Copia => "COPIA",
            Self::Duplicado => "DUPLICADO",
        }
    }

    /// Texto que se imprime en el ejemplar: copias y duplicados llevan los de la configuración.
    pub fn texto_con(self, opciones: &OpcionesImpresion) -> &str {
        match self {
            Self::Original => Self::Original.texto(),
            Self::Copia => &opciones.texto_copia,
            Self::Duplicado => &opciones.texto_duplicado,
        }
    }
}

/// Opciones de la configuración de la empresa que afectan a la impresión de documentos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpcionesImpresion {
    /// Texto de los ejemplares que son copia.
    pub texto_copia: String,
    /// Texto de las reimpresiones (duplicados).
    pub texto_duplicado: String,
    /// Una línea de comentario se une con la siguiente.
    pub concatenar_comentarios: bool,
    /// La empresa usa tallas, colores o trazabilidad: las líneas llevan esos datos a la plantilla.
    pub variantes: VariantesImpresion,
}

/// Datos de las líneas que solo se imprimen si la empresa los usa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VariantesImpresion {
    pub tallas: bool,
    pub colores: bool,
    /// Lote y caducidad.
    pub lotes: bool,
}

impl From<&ConfiguracionVariantes> for VariantesImpresion {
    fn from(c: &ConfiguracionVariantes) -> Self {
        Self { tallas: c.usar_tallas, colores: c.usar_colores, lotes: c.usar_trazabilidad }
    }
}

impl From<&Configuracion> for OpcionesImpresion {
    fn from(c: &Configuracion) -> Self {
        let texto = |t: &str, omision: Ejemplar| if t.trim().is_empty() { omision.texto().to_string() } else { t.to_string() };
        Self {
            texto_copia: texto(&c.texto_copia, Ejemplar::Copia),
            texto_duplicado: texto(&c.texto_duplicado, Ejemplar::Duplicado),
            concatenar_comentarios: c.concatenar_comentarios,
            variantes: VariantesImpresion::default(),
        }
    }
}

impl Default for OpcionesImpresion {
    fn default() -> Self {
        Self::from(&Configuracion::default())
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
    fn textos_de_la_configuracion() {
        let c = Configuracion { texto_copia: "Copia para el cliente".into(), texto_duplicado: String::new(), ..Default::default() };
        let opciones = OpcionesImpresion::from(&c);
        assert_eq!(Ejemplar::Copia.texto_con(&opciones), "Copia para el cliente");
        assert_eq!(Ejemplar::Duplicado.texto_con(&opciones), "DUPLICADO", "vacío = el de siempre");
        assert_eq!(Ejemplar::Original.texto_con(&opciones), "ORIGINAL");
    }

    #[test]
    fn variantes_segun_la_empresa() {
        let c = ConfiguracionVariantes { usar_tallas: true, usar_trazabilidad: true, ..Default::default() };
        assert_eq!(VariantesImpresion::from(&c), VariantesImpresion { tallas: true, colores: false, lotes: true });
        assert_eq!(OpcionesImpresion::default().variantes, VariantesImpresion::default(), "por omisión no se imprimen");
    }

    #[test]
    fn reimpresion_solo_duplicados() {
        assert_eq!(ejemplares(2, 1), [Ejemplar::Duplicado, Ejemplar::Duplicado]);
    }
}
