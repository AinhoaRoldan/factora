//! Clientes.
//!
//! A diferencia de FactuCont (que mezcla CP y población en un campo y enlaza documentos por
//! nombre), Factora guarda los datos postales separados y referencia al cliente por su `id`.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::{iban, nif, sepa};
use crate::validacion::{
    ErroresValidacion, Validador, es_codigo_postal, porcentaje, recortar, siguiente_codigo_numerico,
};

/// Datos editables de un cliente.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosCliente {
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
    /// Tarifa de precios (1 a 3).
    pub tarifa: u8,
    pub recargo_equivalencia: bool,
    /// El cliente practica retención de IRPF.
    pub retiene: bool,
    pub exento_iva: bool,
    pub notas: String,
    /// Agente comercial asignado.
    pub agente_id: Option<i64>,
    /// % de comisión del agente para este cliente (se propone el del agente al asignarlo).
    pub comision: Decimal,
    /// % de descuento habitual: va al descuento general del documento o al de cada línea, según
    /// la configuración (`Configuracion::descuento_cliente`).
    pub descuento: Decimal,
    /// Ruta comercial (de la lista de rutas de la empresa).
    pub ruta: String,
    /// Cuenta para domiciliar los recibos (se guarda sin espacios).
    pub iban: String,
    pub bic: String,
    /// Referencia única del mandato SEPA firmado por el cliente.
    pub mandato_referencia: String,
    /// Fecha de firma del mandato.
    pub mandato_fecha: Option<NaiveDate>,
}

/// Cliente guardado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Cliente {
    pub id: i64,
    #[serde(flatten)]
    pub datos: DatosCliente,
}

impl DatosCliente {
    /// Normaliza y valida los datos; devuelve todos los errores encontrados a la vez.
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
            &mut self.bic,
            &mut self.mandato_referencia,
        ]);
        self.pais = match self.pais.trim() {
            "" => "ES".into(),
            pais => pais.to_uppercase(),
        };
        if self.tarifa == 0 {
            self.tarifa = 1;
        }

        let mut v = Validador::default();
        v.obligatorio(&self.codigo, "codigo");
        v.obligatorio(&self.nombre, "nombre");
        v.exigir(self.tarifa <= 3, "tarifa", "debe ser 1, 2 o 3");
        if !self.nif.is_empty() && self.pais == "ES" {
            match nif::validar(&self.nif) {
                Ok((normalizado, _)) => self.nif = normalizado,
                Err(e) => v.error("nif", e.to_string()),
            }
        }
        v.exigir(
            self.pais != "ES" || self.codigo_postal.is_empty() || es_codigo_postal(&self.codigo_postal),
            "codigo_postal",
            "debe tener 5 dígitos",
        );
        v.exigir(self.email.is_empty() || self.email.contains('@'), "email", "no parece una dirección de correo");
        v.exigir(
            !(self.recargo_equivalencia && self.exento_iva),
            "recargo_equivalencia",
            "un cliente exento de IVA no puede estar en recargo de equivalencia",
        );
        self.ruta = self.ruta.trim().to_string();
        porcentaje(&mut v, self.comision, "comision");
        porcentaje(&mut v, self.descuento, "descuento");
        self.validar_sepa(&mut v);
        v.resultado(self)
    }

    /// Cuenta, BIC y mandato: el IBAN y el BIC se normalizan; un mandato exige referencia, fecha e IBAN.
    fn validar_sepa(&mut self, v: &mut Validador) {
        if !self.iban.trim().is_empty() {
            match iban::validar(&self.iban) {
                Ok(normalizado) => self.iban = normalizado,
                Err(e) => v.error("iban", e.to_string()),
            }
        } else {
            self.iban.clear();
        }
        if !self.bic.is_empty() {
            match sepa::validar_bic(&self.bic) {
                Ok(normalizado) => self.bic = normalizado,
                Err(e) => v.error("bic", e.to_string()),
            }
        }
        if !self.mandato_referencia.is_empty() {
            if let Err(e) = sepa::validar_mandato(&self.mandato_referencia) {
                v.error("mandato_referencia", e.to_string());
            }
            v.exigir(self.mandato_fecha.is_some(), "mandato_fecha", "indica la fecha de firma del mandato");
            v.exigir(!self.iban.is_empty(), "iban", "el mandato necesita la cuenta del cliente");
        } else {
            v.exigir(self.mandato_fecha.is_none(), "mandato_referencia", "indica la referencia del mandato");
        }
    }

    /// El cliente tiene cuenta y mandato para domiciliarle recibos; si no, el motivo.
    pub fn domiciliable(&self) -> Result<(), String> {
        if self.iban.is_empty() {
            Err("el cliente no tiene IBAN".into())
        } else if self.mandato_referencia.is_empty() || self.mandato_fecha.is_none() {
            Err("el cliente no tiene mandato SEPA".into())
        } else {
            Ok(())
        }
    }

    /// Nombre que figura en las facturas.
    pub fn nombre_facturacion(&self) -> &str {
        if self.nombre_fiscal.is_empty() { &self.nombre } else { &self.nombre_fiscal }
    }
}

/// Siguiente código correlativo a partir del mayor existente, conservando la longitud
/// ("000009" → "000010"). Si no hay ninguno numérico, empieza en "000001".
pub fn siguiente_codigo<'a>(existentes: impl IntoIterator<Item = &'a str>) -> String {
    siguiente_codigo_numerico(existentes, 6)
}

/// Dos rutas son la misma sin distinguir mayúsculas ni espacios sobrantes.
/// (Duda abierta de la especificación: FactuCont no documenta cómo compara.)
pub fn misma_ruta(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valido() -> DatosCliente {
        DatosCliente {
            codigo: "000001".into(),
            nombre: "Cliente 1".into(),
            nif: "75546719e".into(),
            codigo_postal: "21240".into(),
            ..Default::default()
        }
    }

    #[test]
    fn normaliza_datos_validos() {
        let datos = valido().validar().unwrap();
        assert_eq!(datos.nif, "75546719E");
        assert_eq!(datos.pais, "ES");
        assert_eq!(datos.tarifa, 1);
        assert_eq!(datos.nombre_facturacion(), "Cliente 1");
    }

    #[test]
    fn devuelve_todos_los_errores() {
        let datos = DatosCliente { nif: "75546719A".into(), codigo_postal: "212".into(), ..Default::default() };
        let campos: Vec<_> = datos.validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, vec!["codigo", "nombre", "nif", "codigo_postal"]);
    }

    #[test]
    fn no_valida_nif_extranjero() {
        let datos = DatosCliente { pais: "fr".into(), nif: "FR12345678901".into(), ..valido() };
        assert_eq!(datos.validar().unwrap().pais, "FR");
    }

    #[test]
    fn exento_y_recargo_son_incompatibles() {
        let datos = DatosCliente { exento_iva: true, recargo_equivalencia: true, ..valido() };
        assert!(datos.validar().is_err());
    }

    #[test]
    fn comision_entre_0_y_100_y_ruta_recortada() {
        let datos = DatosCliente { comision: Decimal::from(101), ..valido() };
        assert_eq!(datos.validar().unwrap_err().0[0].campo, "comision");
        let datos = DatosCliente { descuento: Decimal::from(-1), ..valido() };
        assert_eq!(datos.validar().unwrap_err().0[0].campo, "descuento");
        let datos = DatosCliente { ruta: " Norte ".into(), ..valido() }.validar().unwrap();
        assert_eq!(datos.ruta, "Norte");
        assert!(misma_ruta("norte ", "NORTE"));
        assert!(!misma_ruta("Norte", "Sur"));
    }

    #[test]
    fn datos_sepa() {
        let fecha = NaiveDate::from_ymd_opt(2026, 1, 15);
        let datos = DatosCliente {
            iban: "es91 2100 0418 4502 0005 1332".into(),
            bic: "caixesbbxxx".into(),
            mandato_referencia: "M-1".into(),
            mandato_fecha: fecha,
            ..valido()
        }
        .validar()
        .unwrap();
        assert_eq!((datos.iban.as_str(), datos.bic.as_str()), ("ES9121000418450200051332", "CAIXESBBXXX"));
        assert_eq!(datos.domiciliable(), Ok(()));
        assert_eq!(valido().validar().unwrap().domiciliable(), Err("el cliente no tiene IBAN".into()));

        let mal = DatosCliente { iban: "ES9121000418450200051333".into(), bic: "X".into(), mandato_referencia: "Ñ".into(), ..valido() };
        let campos: Vec<_> = mal.validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["iban", "bic", "mandato_referencia", "mandato_fecha"]);
        let sin_cuenta = DatosCliente { mandato_referencia: "M-1".into(), mandato_fecha: fecha, ..valido() };
        assert_eq!(sin_cuenta.validar().unwrap_err().0[0].campo, "iban");
        let sin_referencia = DatosCliente { mandato_fecha: fecha, ..valido() };
        assert_eq!(sin_referencia.validar().unwrap_err().0[0].campo, "mandato_referencia");
    }

    #[test]
    fn codigo_siguiente() {
        assert_eq!(siguiente_codigo(["000001", "000009", "ABC"]), "000010");
        assert_eq!(siguiente_codigo(Vec::<&str>::new()), "000001");
        assert_eq!(siguiente_codigo(["99"]), "100");
    }
}
