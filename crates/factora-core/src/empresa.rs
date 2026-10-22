//! Datos de la empresa que factura.
//!
//! En FactuCont cada empresa es una carpeta con sus ficheros; en Factora cada empresa es una
//! base de datos propia, identificada por un código de 5 dígitos ("00001").

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::validacion::{ErroresValidacion, Validador, es_codigo_postal, recortar};
use crate::{iban, nif, sepa};

/// Datos editables de una empresa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct DatosEmpresa {
    /// Código de 5 dígitos; también nombra el fichero de la base de datos.
    pub codigo: String,
    pub nombre: String,
    /// Razón social; si está vacía se usa `nombre`.
    pub nombre_fiscal: String,
    pub nif: String,
    pub direccion: String,
    pub codigo_postal: String,
    pub poblacion: String,
    pub provincia: String,
    pub telefono: String,
    pub email: String,
    pub web: String,
    /// Cuenta para domiciliaciones y para imprimir en las facturas.
    pub iban: String,
    pub bic: String,
    /// La empresa es un comerciante minorista en recargo de equivalencia (le repercuten RE).
    pub recargo_equivalencia: bool,
    /// % de retención de IRPF que aplican los clientes que retienen (profesionales: 15 %).
    pub retencion: Decimal,
    /// Tipos de IVA ofrecidos en las líneas, en orden de preferencia (el primero es el habitual).
    pub tipos_iva: Vec<Decimal>,
    /// Ejercicio en curso (año natural).
    pub ejercicio: i32,
    /// Epígrafes de gasto (FactuCont admite 10, p. ej. "Compras", "Suministros"…).
    pub epigrafes_gasto: Vec<String>,
    /// Identificador de acreedor SEPA (AT-02) para remesas de adeudos, p. ej. «ES98ZZZ12345671F».
    pub identificador_sepa: String,
}

impl Default for DatosEmpresa {
    fn default() -> Self {
        Self {
            codigo: String::new(),
            nombre: String::new(),
            nombre_fiscal: String::new(),
            nif: String::new(),
            direccion: String::new(),
            codigo_postal: String::new(),
            poblacion: String::new(),
            provincia: String::new(),
            telefono: String::new(),
            email: String::new(),
            web: String::new(),
            iban: String::new(),
            bic: String::new(),
            recargo_equivalencia: false,
            retencion: Decimal::new(15, 0),
            tipos_iva: [21, 10, 4, 0].map(Decimal::from).to_vec(),
            ejercicio: 0,
            epigrafes_gasto: EPIGRAFES_POR_DEFECTO.iter().map(ToString::to_string).collect(),
            identificador_sepa: String::new(),
        }
    }
}

/// Epígrafes de gasto habituales para la estimación directa del IRPF.
pub const EPIGRAFES_POR_DEFECTO: [&str; 10] = [
    "Compras y servicios",
    "Sueldos y salarios",
    "Seguridad Social",
    "Suministros",
    "Alquileres",
    "Gastos financieros y seguros",
    "Tributos no estatales",
    "Amortizaciones",
    "Servicios profesionales",
    "Otros gastos",
];

/// Resumen para el selector de empresas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenEmpresa {
    pub codigo: String,
    pub nombre: String,
    pub nif: String,
    /// Ejercicio en curso de la empresa.
    #[serde(default)]
    pub ejercicio: i32,
    /// Última vez que se escribió en el fichero de la empresa (cualquier cambio, no solo un
    /// documento). Lo rellena el almacén al listar; sin él (copias, informes) va vacío.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modificada: Option<NaiveDateTime>,
}

impl DatosEmpresa {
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
            &mut self.iban,
            &mut self.bic,
            &mut self.identificador_sepa,
        ]);
        self.bic = self.bic.to_uppercase();
        self.tipos_iva.dedup();
        self.epigrafes_gasto.iter_mut().for_each(|e| *e = e.trim().to_string());

        let mut v = Validador::default();
        v.exigir(es_codigo_empresa(&self.codigo), "codigo", "debe tener 5 dígitos");
        v.obligatorio(&self.nombre, "nombre");
        if self.nif.is_empty() {
            v.error("nif", "es obligatorio");
        } else {
            match nif::validar(&self.nif) {
                Ok((normalizado, _)) => self.nif = normalizado,
                Err(e) => v.error("nif", e.to_string()),
            }
        }
        v.exigir(
            self.codigo_postal.is_empty() || es_codigo_postal(&self.codigo_postal),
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
        v.exigir(
            (Decimal::ZERO..Decimal::ONE_HUNDRED).contains(&self.retencion),
            "retencion",
            "debe estar entre 0 y 100",
        );
        v.exigir(!self.tipos_iva.is_empty(), "tipos_iva", "debe haber al menos un tipo de IVA");
        v.exigir(
            self.tipos_iva.iter().all(|t| (Decimal::ZERO..Decimal::ONE_HUNDRED).contains(t)),
            "tipos_iva",
            "cada tipo debe estar entre 0 y 100",
        );
        v.exigir((2000..=2100).contains(&self.ejercicio), "ejercicio", "no es un año válido");
        if !self.identificador_sepa.is_empty() {
            match sepa::validar_identificador_acreedor(&self.identificador_sepa) {
                Ok(normalizado) => self.identificador_sepa = normalizado,
                Err(e) => v.error("identificador_sepa", e.to_string()),
            }
        }
        v.resultado(self)
    }

    pub fn nombre_facturacion(&self) -> &str {
        if self.nombre_fiscal.is_empty() { &self.nombre } else { &self.nombre_fiscal }
    }

    /// Tipo de IVA habitual (el primero de la lista).
    pub fn iva_habitual(&self) -> Decimal {
        self.tipos_iva.first().copied().unwrap_or_default()
    }

    pub fn resumen(&self) -> ResumenEmpresa {
        ResumenEmpresa {
            codigo: self.codigo.clone(),
            nombre: self.nombre.clone(),
            nif: self.nif.clone(),
            ejercicio: self.ejercicio,
            modificada: None,
        }
    }
}

pub fn es_codigo_empresa(codigo: &str) -> bool {
    codigo.len() == 5 && codigo.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valida() -> DatosEmpresa {
        DatosEmpresa {
            codigo: "00001".into(),
            nombre: "ACME".into(),
            nif: "12345671f".into(),
            iban: "ES36 1563 8328 2478 8365 3330".into(),
            ejercicio: 2026,
            ..Default::default()
        }
    }

    #[test]
    fn normaliza_y_valida() {
        let e = valida().validar().unwrap();
        assert_eq!(e.nif, "12345671F");
        assert_eq!(e.iban, "ES3615638328247883653330");
        assert_eq!(e.iva_habitual(), Decimal::from(21));
        assert_eq!(e.epigrafes_gasto.len(), 10);
    }

    #[test]
    fn exige_codigo_nombre_nif_y_ejercicio() {
        let errores = DatosEmpresa::default().validar().unwrap_err().0;
        let campos: Vec<_> = errores.iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["codigo", "nombre", "nif", "ejercicio"]);
    }

    #[test]
    fn rechaza_iban_y_tipos_incorrectos() {
        let datos = DatosEmpresa {
            iban: "ES9121000418450200051333".into(),
            tipos_iva: vec![Decimal::from(150)],
            ..valida()
        };
        let campos: Vec<_> = datos.validar().unwrap_err().0.into_iter().map(|e| e.campo).collect();
        assert_eq!(campos, ["iban", "tipos_iva"]);
    }

    #[test]
    fn identificador_sepa_con_control() {
        let e = DatosEmpresa { identificador_sepa: "es98zzz12345671f".into(), ..valida() }.validar().unwrap();
        assert_eq!(e.identificador_sepa, "ES98ZZZ12345671F");
        let mal = DatosEmpresa { identificador_sepa: "ES71ZZZ12345671F".into(), ..valida() }.validar().unwrap_err();
        assert_eq!(mal.0[0].campo, "identificador_sepa");
    }
}
