//! Configuración de funcionamiento de la empresa (apartado [Funcionamiento] de `Empresa.ini` y
//! Opciones → Listas de FactuCont).
//!
//! Se guarda como un único documento JSON por empresa: las opciones nuevas toman su valor por
//! omisión al leer configuraciones antiguas.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::banco::{CONCEPTOS_POR_DEFECTO, LONGITUD_CONCEPTO};
use crate::dinero::redondear;
use crate::validacion::{ErroresValidacion, Validador};

/// Límite general de la factura simplificada (art. 4.1 del Reglamento de facturación).
pub const LIMITE_FACTURA_SIMPLIFICADA: Decimal = Decimal::from_parts(40000, 0, 0, false, 2);

/// Dónde se aplica el descuento habitual del cliente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum DestinoDescuento {
    /// Descuento general del documento.
    #[default]
    General,
    /// Descuento de cada línea (salvo que el artículo tenga uno propio).
    Lineas,
}

/// Quien presenta los registros Veri*factu en nombre de la empresa (una gestoría o un asesor).
/// Con representante, el envío usa **su** certificado (no el de la empresa) y el mensaje lo declara
/// en la cabecera (`Representante`). Hace falta que la empresa le haya dado apoderamiento o
/// representación ante la AEAT: sin ella, la AEAT rechaza el envío.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RepresentanteAeat {
    /// Nombre o razón social del representante (hasta 120 caracteres).
    pub nombre: String,
    /// NIF del representante: el del titular del certificado con el que se envía.
    pub nif: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Configuracion {
    /// Al añadir a un documento un artículo que ya está, sumar la cantidad en vez de otra línea.
    pub resumir_articulos: bool,
    pub descuento_cliente: DestinoDescuento,
    /// Avisar (sin impedirlo) al vender más unidades de las que hay en existencias.
    pub aviso_existencias: bool,
    /// Al cobrar el último plazo, borrar todos los plazos del documento (se pierde el historial).
    pub borrar_plazos_pagados: bool,
    /// Gastos y pedidos recibidos actualizan el precio de compra del artículo.
    pub actualizar_precio_compra: bool,
    /// Tiques con IVA incluido: cuota = total − base para que cuadre el total tecleado.
    pub ajustar_iva_tiques: bool,
    /// Una línea de comentario se une con la siguiente al imprimir.
    pub concatenar_comentarios: bool,
    /// Impedir tiques (facturas simplificadas) por encima de `limite_tique`.
    pub limitar_tiques: bool,
    /// Importe máximo (IVA incluido) de un tique. **Diferencia intencionada**: FactuCont fija
    /// 3.000 €; Factora usa por omisión el límite general de 400 € y lo deja configurable.
    pub limite_tique: Decimal,
    /// Avisar al abrir la empresa de los albaranes sin facturar próximos a cumplir el plazo.
    pub aviso_albaranes: bool,
    /// Días de antelación del aviso de albaranes.
    pub dias_aviso_albaranes: u32,
    /// Sufijo de la empresa en los ficheros de recibos bancarios (SEPA); solo si lo pide el banco.
    pub sufijo_recibos: String,
    /// Texto del campo COPIA de los formatos de impresión.
    pub texto_copia: String,
    /// Texto del campo DUPLICADO.
    pub texto_duplicado: String,
    /// Sugerencias del concepto de los apuntes bancarios.
    pub conceptos_bancarios: Vec<String>,
    /// Huella del certificado electrónico de la empresa en el almacén de certificados.
    pub certificado: Option<String>,
    /// Enviar solos a la AEAT los registros de facturación (VERI*FACTU), en cuanto se pueda. Hoy
    /// solo al entorno de pruebas; necesita el certificado con la contraseña recordada.
    pub envio_automatico_aeat: bool,
    /// Modo «represento a esta empresa»: quién envía en su nombre. `None` = la empresa envía con su
    /// propio certificado.
    pub representante_aeat: Option<RepresentanteAeat>,
}

impl Default for Configuracion {
    fn default() -> Self {
        Self {
            resumir_articulos: false,
            descuento_cliente: DestinoDescuento::General,
            aviso_existencias: true,
            borrar_plazos_pagados: false,
            actualizar_precio_compra: false,
            ajustar_iva_tiques: true,
            concatenar_comentarios: true,
            limitar_tiques: true,
            limite_tique: LIMITE_FACTURA_SIMPLIFICADA,
            aviso_albaranes: false,
            dias_aviso_albaranes: 5,
            sufijo_recibos: "000".into(),
            texto_copia: "COPIA".into(),
            texto_duplicado: "DUPLICADO".into(),
            conceptos_bancarios: CONCEPTOS_POR_DEFECTO.iter().map(ToString::to_string).collect(),
            certificado: None,
            envio_automatico_aeat: false,
            representante_aeat: None,
        }
    }
}

impl Configuracion {
    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        self.sufijo_recibos = self.sufijo_recibos.trim().to_uppercase();
        self.texto_copia = self.texto_copia.trim().to_string();
        self.texto_duplicado = self.texto_duplicado.trim().to_string();
        self.limite_tique = redondear(self.limite_tique);
        self.certificado = self.certificado.map(|c| c.trim().to_lowercase()).filter(|c| !c.is_empty());
        let mut conceptos: Vec<String> = Vec::new();
        for c in self.conceptos_bancarios.iter().map(|c| c.trim()).filter(|c| !c.is_empty()) {
            if !conceptos.iter().any(|x| x.eq_ignore_ascii_case(c)) {
                conceptos.push(c.to_string());
            }
        }
        self.conceptos_bancarios = conceptos;

        let mut v = Validador::default();
        if let Some(r) = self.representante_aeat.take() {
            let nombre = r.nombre.trim().to_string();
            v.exigir(!nombre.is_empty(), "representante_nombre", "es obligatorio");
            v.exigir(nombre.chars().count() <= 120, "representante_nombre", "admite como máximo 120 caracteres");
            match crate::nif::validar(&r.nif) {
                Ok((nif, _)) => self.representante_aeat = Some(RepresentanteAeat { nombre, nif }),
                Err(e) => v.error("representante_nif", e.to_string()),
            }
        }
        v.exigir(self.limite_tique > Decimal::ZERO, "limite_tique", "debe ser mayor que cero");
        v.exigir(self.dias_aviso_albaranes <= 31, "dias_aviso_albaranes", "entre 0 y 31 días");
        v.exigir(
            self.sufijo_recibos.len() == 3 && self.sufijo_recibos.chars().all(|c| c.is_ascii_alphanumeric()),
            "sufijo_recibos",
            "debe tener 3 letras o números",
        );
        v.exigir(
            self.conceptos_bancarios.iter().all(|c| c.chars().count() <= LONGITUD_CONCEPTO),
            "conceptos_bancarios",
            "cada concepto admite como máximo 36 caracteres",
        );
        v.resultado(self)
    }

    /// Mensaje de error si un tique de `total` supera el límite configurado.
    pub fn comprobar_tique(&self, total: Decimal) -> Result<(), String> {
        if self.limitar_tiques && total.abs() > self.limite_tique {
            Err(format!(
                "un tique (factura simplificada) no puede superar {} €: emite una factura completa",
                self.limite_tique
            ))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;

    #[test]
    fn valores_por_omision_y_json_antiguo() {
        let c = Configuracion::default();
        assert_eq!(c.limite_tique, dec!(400));
        assert_eq!(c.conceptos_bancarios.len(), 7);
        let antigua: Configuracion = serde_json::from_str(r#"{"limitar_tiques": false}"#).unwrap();
        assert!(!antigua.limitar_tiques);
        assert_eq!(antigua.texto_copia, "COPIA");
    }

    #[test]
    fn normaliza_y_valida() {
        let c = Configuracion {
            sufijo_recibos: " a01 ".into(),
            conceptos_bancarios: vec![" Recibo".into(), "".into(), "recibo".into(), "Bizum".into()],
            ..Default::default()
        };
        let c = c.validar().unwrap();
        assert_eq!(c.sufijo_recibos, "A01");
        assert_eq!(c.conceptos_bancarios, ["Recibo", "Bizum"]);
        let mal = Configuracion { limite_tique: dec!(0), sufijo_recibos: "1".into(), dias_aviso_albaranes: 40, ..Default::default() };
        assert_eq!(mal.validar().unwrap_err().0.len(), 3);
    }

    #[test]
    fn el_representante_se_normaliza_y_se_valida() {
        let con = |nombre: &str, nif: &str| Configuracion {
            representante_aeat: Some(RepresentanteAeat { nombre: nombre.into(), nif: nif.into() }),
            ..Default::default()
        };
        assert_eq!(Configuracion::default().representante_aeat, None);
        let c = con("  Gestoría Pérez SL ", "b-12345674").validar().unwrap();
        assert_eq!(c.representante_aeat, Some(RepresentanteAeat { nombre: "Gestoría Pérez SL".into(), nif: "B12345674".into() }));
        let campos = |c: Configuracion| c.validar().unwrap_err().0.iter().map(|e| e.campo).collect::<Vec<_>>();
        assert_eq!(campos(con("", "B12345674")), ["representante_nombre"]);
        assert_eq!(campos(con("X", "123")), ["representante_nif"]);
        assert_eq!(campos(con(&"x".repeat(121), "B12345674")), ["representante_nombre"]);
        // Un JSON sin el campo (configuraciones anteriores) no tiene representante.
        let antigua: Configuracion = serde_json::from_str(r#"{"envio_automatico_aeat": true}"#).unwrap();
        assert!(antigua.envio_automatico_aeat && antigua.representante_aeat.is_none());
    }

    #[test]
    fn limite_de_tiques() {
        let c = Configuracion::default();
        assert!(c.comprobar_tique(dec!(400)).is_ok());
        assert!(c.comprobar_tique(dec!(400.01)).is_err());
        assert!(c.comprobar_tique(dec!(-500)).is_err(), "también las devoluciones");
        assert!(Configuracion { limitar_tiques: false, ..c }.comprobar_tique(dec!(5000)).is_ok());
    }
}
