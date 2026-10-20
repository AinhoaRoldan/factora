//! Proveedores: ficha análoga a la de clientes con los datos que se proponen en gastos y pedidos.
//!
//! Diferencias intencionadas con FactuCont: los artículos y documentos referencian al proveedor
//! por `id` (no por nombre) y la ficha guarda el IBAN (validado) para pagos por transferencia.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::iban;
use crate::validacion::{ErroresValidacion, Validador, es_codigo_postal, nif_espanol, recortar, siguiente_codigo_numerico};

/// Datos editables de un proveedor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosProveedor {
    /// Código visible, único por empresa (p. ej. "000001").
    pub codigo: String,
    /// Nombre comercial.
    pub nombre: String,
    /// Razón social; si está vacía se usa `nombre`.
    pub nombre_fiscal: String,
    pub nif: String,
    /// Código ISO del país; el NIF solo se valida para "ES".
    pub pais: String,
    pub direccion: String,
    pub codigo_postal: String,
    pub poblacion: String,
    pub provincia: String,
    pub telefono: String,
    pub email: String,
    pub web: String,
    /// Persona de contacto.
    pub contacto: String,
    /// Cuenta del proveedor (se guarda sin espacios).
    pub iban: String,
    pub bic: String,
    /// Posición del epígrafe de gasto habitual en `DatosEmpresa::epigrafes_gasto`.
    pub epigrafe: Option<usize>,
    /// % de retención de IRPF que la empresa practica al proveedor (profesionales, alquileres).
    pub retencion: Decimal,
    /// El proveedor factura sin IVA (p. ej. compras en el extranjero).
    pub exento_iva: bool,
    pub notas: String,
}

/// Proveedor guardado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Proveedor {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosProveedor,
}

impl DatosProveedor {
    /// Normaliza y valida los datos; devuelve todos los errores a la vez.
    pub fn validar(mut self) -> Result<Self, ErroresValidacion> {
        recortar(&mut [
            &mut self.codigo,
            &mut self.nombre,
            &mut self.nombre_fiscal,
            &mut self.nif,
            &mut self.direccion,
            &mut self.codigo_postal,
            &mut self.poblacion,
            &mut self.provincia,
            &mut self.telefono,
            &mut self.email,
            &mut self.web,
            &mut self.contacto,
            &mut self.iban,
            &mut self.bic,
        ]);
        self.pais = match self.pais.trim() {
            "" => "ES".into(),
            pais => pais.to_uppercase(),
        };
        self.bic = self.bic.to_uppercase();

        let mut v = Validador::default();
        v.obligatorio(&self.codigo, "codigo");
        v.obligatorio(&self.nombre, "nombre");
        nif_espanol(&mut v, &mut self.nif, &self.pais);
        v.exigir(
            self.pais != "ES" || self.codigo_postal.is_empty() || es_codigo_postal(&self.codigo_postal),
            "codigo_postal",
            "debe tener 5 dígitos",
        );
        v.exigir(self.email.is_empty() || self.email.contains('@'), "email", "no parece una dirección de correo");
        if !self.iban.is_empty() {
            match iban::validar(&self.iban) {
                Ok(normalizado) => self.iban = normalizado,
                Err(e) => v.error("iban", e.to_string()),
            }
        }
        // Como FactuCont, un BIC8 se completa a BIC11 con «XXX» (oficina principal).
        if self.bic.len() == 8 {
            self.bic.push_str("XXX");
        }
        v.exigir(
            self.bic.is_empty() || (self.bic.len() == 11 && self.bic.bytes().all(|b| b.is_ascii_alphanumeric())),
            "bic",
            "debe tener 8 u 11 letras o números",
        );
        v.exigir(self.bic.is_empty() || !self.iban.is_empty(), "bic", "indica también el IBAN");
        v.exigir(
            (Decimal::ZERO..Decimal::ONE_HUNDRED).contains(&self.retencion),
            "retencion",
            "debe estar entre 0 y 100",
        );
        v.exigir(self.epigrafe.is_none_or(|e| e < 10), "epigrafe", "debe ser un epígrafe del 1 al 10");
        v.resultado(self)
    }

    /// Nombre que figura en los documentos.
    pub fn nombre_facturacion(&self) -> &str {
        if self.nombre_fiscal.is_empty() { &self.nombre } else { &self.nombre_fiscal }
    }
}

/// Siguiente código de proveedor ("000001", "000002"…).
pub fn siguiente_codigo<'a>(existentes: impl IntoIterator<Item = &'a str>) -> String {
    siguiente_codigo_numerico(existentes, 6)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn valido() -> DatosProveedor {
        DatosProveedor {
            codigo: "000001".into(),
            nombre: "Suministros Sur".into(),
            nif: "b12345674".into(),
            iban: "es91 2100 0418 4502 0005 1332".into(),
            bic: "caixesbb".into(),
            ..Default::default()
        }
    }

    #[test]
    fn normaliza_nif_iban_y_bic() {
        let p = valido().validar().unwrap();
        assert_eq!(p.nif, "B12345674");
        assert_eq!(p.iban, "ES9121000418450200051332");
        assert_eq!(p.bic, "CAIXESBBXXX");
        assert_eq!(p.pais, "ES");
        assert_eq!(p.nombre_facturacion(), "Suministros Sur");
    }

    #[test]
    fn rechaza_iban_retencion_y_epigrafe_incorrectos() {
        let p = DatosProveedor {
            iban: "ES9121000418450200051333".into(),
            retencion: dec!(100),
            epigrafe: Some(10),
            ..valido()
        };
        let campos: Vec<_> = p.validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["iban", "retencion", "epigrafe"]);
    }

    #[test]
    fn obligatorios_y_bic_sin_iban() {
        let p = DatosProveedor { bic: "CAIXESBBXXX".into(), ..Default::default() };
        let campos: Vec<_> = p.validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["codigo", "nombre", "bic"]);
    }

    #[test]
    fn codigos() {
        assert_eq!(siguiente_codigo(["000004"]), "000005");
    }
}
