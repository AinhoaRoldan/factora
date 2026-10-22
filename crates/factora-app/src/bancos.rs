//! Casos de uso del menú Bancos: cuentas, apuntes, saldo y extracto.

use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::banco::{self, Apunte, Cuenta, DatosApunte, DatosCuenta, Extracto};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::configuracion::RepositorioConfiguracion;
use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reloj::Reloj;
use crate::RepositorioDocumentos;

/// Puerto de persistencia de cuentas bancarias y sus apuntes.
pub trait RepositorioBancos: Send + Sync {
    /// Cuentas ordenadas por nombre.
    fn listar_cuentas(&self) -> Result<Vec<Cuenta>, ErrorRepositorio>;
    fn obtener_cuenta(&self, id: i64) -> Result<Option<Cuenta>, ErrorRepositorio>;
    /// Búsqueda sin distinguir mayúsculas.
    fn cuenta_por_nombre(&self, nombre: &str) -> Result<Option<Cuenta>, ErrorRepositorio>;
    fn insertar_cuenta(&self, datos: &DatosCuenta) -> Result<Cuenta, ErrorRepositorio>;
    fn actualizar_cuenta(&self, cuenta: &Cuenta) -> Result<(), ErrorRepositorio>;
    fn borrar_cuenta(&self, id: i64) -> Result<bool, ErrorRepositorio>;
    /// Apuntes de una cuenta (entre fechas, ambas incluidas) por fecha y orden de introducción.
    fn apuntes(&self, cuenta_id: i64, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Vec<Apunte>, ErrorRepositorio>;
    fn obtener_apunte(&self, id: i64) -> Result<Option<Apunte>, ErrorRepositorio>;
    fn insertar_apunte(&self, cuenta_id: i64, datos: &DatosApunte) -> Result<Apunte, ErrorRepositorio>;
    fn actualizar_apunte(&self, apunte: &Apunte) -> Result<(), ErrorRepositorio>;
    fn borrar_apunte(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Cuenta con su saldo actual (todos los apuntes) y su número de apuntes, para la lista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CuentaConSaldo {
    #[serde(flatten)]
    pub cuenta: Cuenta,
    pub saldo: Decimal,
    pub apuntes: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Saldo {
    pub cuenta_id: i64,
    pub fecha: NaiveDate,
    pub saldo: Decimal,
}

#[derive(Clone)]
pub struct ServicioBancos {
    bancos: Arc<dyn RepositorioBancos>,
    documentos: Arc<dyn RepositorioDocumentos>,
    configuracion: Arc<dyn RepositorioConfiguracion>,
    reloj: Arc<dyn Reloj>,
}

impl ServicioBancos {
    pub fn new(
        bancos: Arc<dyn RepositorioBancos>,
        documentos: Arc<dyn RepositorioDocumentos>,
        configuracion: Arc<dyn RepositorioConfiguracion>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { bancos, documentos, configuracion, reloj }
    }

    pub fn listar_cuentas(&self) -> Result<Vec<CuentaConSaldo>, ErrorApp> {
        self.buscar_cuentas(None)
    }

    /// Cuentas cuyo nombre, IBAN, BIC o notas contienen `texto` (todas si está vacío o es `None`).
    pub fn buscar_cuentas(&self, texto: Option<&str>) -> Result<Vec<CuentaConSaldo>, ErrorApp> {
        self.bancos
            .listar_cuentas()?
            .into_iter()
            .filter(|c| texto.is_none_or(|t| banco::cuenta_coincide(&c.datos, t)))
            .map(|cuenta| {
                let apuntes = self.bancos.apuntes(cuenta.id, None, None)?;
                let saldo = cuenta.datos.saldo_inicial + apuntes.iter().map(|a| a.datos.importe).sum::<Decimal>();
                Ok(CuentaConSaldo { cuenta, saldo, apuntes: apuntes.len() })
            })
            .collect()
    }

    pub fn obtener_cuenta(&self, id: i64) -> Result<Cuenta, ErrorApp> {
        self.bancos.obtener_cuenta(id)?.ok_or(ErrorApp::NoEncontrado { entidad: "cuenta bancaria", id })
    }

    pub fn crear_cuenta(&self, datos: DatosCuenta) -> Result<Cuenta, ErrorApp> {
        let datos = datos.validar()?;
        self.comprobar_nombre_libre(&datos.nombre, None)?;
        Ok(self.bancos.insertar_cuenta(&datos)?)
    }

    /// Cambia los datos (también renombra). El saldo inicial no puede quedar posterior a los apuntes.
    pub fn actualizar_cuenta(&self, id: i64, datos: DatosCuenta) -> Result<Cuenta, ErrorApp> {
        self.obtener_cuenta(id)?;
        let datos = datos.validar()?;
        self.comprobar_nombre_libre(&datos.nombre, Some(id))?;
        if let Some(inicio) = datos.fecha_saldo_inicial
            && let Some(primero) = self.bancos.apuntes(id, None, None)?.first()
            && primero.datos.fecha < inicio
        {
            return Err(validacion("fecha_saldo_inicial", "hay apuntes anteriores a esa fecha"));
        }
        let cuenta = Cuenta { id, datos };
        self.bancos.actualizar_cuenta(&cuenta)?;
        Ok(cuenta)
    }

    /// Solo se borran cuentas sin apuntes; las demás se desactivan para conservar el histórico.
    pub fn borrar_cuenta(&self, id: i64) -> Result<(), ErrorApp> {
        let cuenta = self.obtener_cuenta(id)?;
        let apuntes = self.bancos.apuntes(id, None, None)?.len();
        if apuntes > 0 {
            return Err(ErrorApp::NoPermitido {
                mensaje: format!("la cuenta «{}» tiene {apuntes} apuntes: desactívala o borra antes sus apuntes", cuenta.datos.nombre),
            });
        }
        self.bancos.borrar_cuenta(id)?;
        Ok(())
    }

    pub fn apuntes(&self, cuenta_id: i64, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Vec<Apunte>, ErrorApp> {
        self.obtener_cuenta(cuenta_id)?;
        Ok(self.bancos.apuntes(cuenta_id, desde, hasta)?)
    }

    pub fn obtener_apunte(&self, id: i64) -> Result<Apunte, ErrorApp> {
        self.bancos.obtener_apunte(id)?.ok_or(ErrorApp::NoEncontrado { entidad: "apunte", id })
    }

    pub fn crear_apunte(&self, cuenta_id: i64, datos: DatosApunte) -> Result<Apunte, ErrorApp> {
        let datos = self.validar_apunte(cuenta_id, datos)?;
        Ok(self.bancos.insertar_apunte(cuenta_id, &datos)?)
    }

    /// Modifica fecha, concepto, importe o documento; el apunte no cambia de cuenta.
    pub fn actualizar_apunte(&self, id: i64, datos: DatosApunte) -> Result<Apunte, ErrorApp> {
        let anterior = self.obtener_apunte(id)?;
        let datos = self.validar_apunte(anterior.cuenta_id, datos)?;
        let apunte = Apunte { id, cuenta_id: anterior.cuenta_id, datos };
        self.bancos.actualizar_apunte(&apunte)?;
        Ok(apunte)
    }

    pub fn borrar_apunte(&self, id: i64) -> Result<(), ErrorApp> {
        if self.bancos.borrar_apunte(id)? { Ok(()) } else { Err(ErrorApp::NoEncontrado { entidad: "apunte", id }) }
    }

    /// Saldo a una fecha (por omisión, hoy), incluidos los apuntes de ese día.
    pub fn saldo(&self, cuenta_id: i64, fecha: Option<NaiveDate>) -> Result<Saldo, ErrorApp> {
        let cuenta = self.obtener_cuenta(cuenta_id)?;
        let fecha = fecha.unwrap_or_else(|| self.reloj.hoy());
        let apuntes = self.bancos.apuntes(cuenta_id, None, Some(fecha))?;
        Ok(Saldo { cuenta_id, fecha, saldo: banco::saldo_a(&cuenta.datos, &apuntes, fecha) })
    }

    /// Extracto con solo los apuntes que contienen `texto` en el concepto, las notas o el importe
    /// (el saldo de cada línea y los totales siguen siendo los de la cuenta).
    pub fn extracto_buscando(
        &self,
        cuenta_id: i64,
        desde: Option<NaiveDate>,
        hasta: Option<NaiveDate>,
        texto: Option<&str>,
    ) -> Result<Extracto, ErrorApp> {
        let extracto = self.extracto(cuenta_id, desde, hasta)?;
        Ok(match texto {
            Some(t) => extracto.buscar(t),
            None => extracto,
        })
    }

    pub fn extracto(&self, cuenta_id: i64, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Extracto, ErrorApp> {
        if let (Some(d), Some(h)) = (desde, hasta)
            && d > h
        {
            return Err(validacion("hasta", "debe ser posterior a la fecha inicial"));
        }
        let cuenta = self.obtener_cuenta(cuenta_id)?;
        let apuntes = self.bancos.apuntes(cuenta_id, None, hasta)?;
        Ok(banco::extracto(&cuenta, &apuntes, desde, hasta))
    }

    /// Conceptos sugeridos para los apuntes (Configuración → Listas).
    pub fn conceptos(&self) -> Result<Vec<String>, ErrorApp> {
        Ok(self.configuracion.obtener_configuracion()?.unwrap_or_default().conceptos_bancarios)
    }

    fn validar_apunte(&self, cuenta_id: i64, datos: DatosApunte) -> Result<DatosApunte, ErrorApp> {
        let cuenta = self.obtener_cuenta(cuenta_id)?;
        let datos = datos.validar()?;
        if let Some(inicio) = cuenta.datos.fecha_saldo_inicial
            && datos.fecha < inicio
        {
            return Err(validacion(
                "fecha",
                &format!("es anterior al saldo inicial de la cuenta ({})", inicio.format("%d/%m/%Y")),
            ));
        }
        if let Some(id) = datos.documento_id
            && self.documentos.obtener_documento(id)?.is_none()
        {
            return Err(validacion("documento_id", "el documento no existe"));
        }
        Ok(datos)
    }

    fn comprobar_nombre_libre(&self, nombre: &str, propia: Option<i64>) -> Result<(), ErrorApp> {
        match self.bancos.cuenta_por_nombre(nombre)? {
            Some(otra) if Some(otra.id) != propia => {
                Err(ErrorApp::Duplicado { entidad: "cuenta bancaria", campo: "nombre", valor: nombre.to_string() })
            }
            _ => Ok(()),
        }
    }
}

fn validacion(campo: &'static str, mensaje: &str) -> ErrorApp {
    ErrorApp::Validacion { errores: vec![factora_core::validacion::ErrorCampo { campo, mensaje: mensaje.into() }] }
}

#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::{app_de_prueba, fecha, fecha_de};

    fn cuenta(nombre: &str) -> DatosCuenta {
        DatosCuenta { nombre: nombre.into(), saldo_inicial: dec!(100), fecha_saldo_inicial: Some(fecha(1, 1)), ..Default::default() }
    }

    fn apunte(dia: u32, mes: u32, concepto: &str, importe: Decimal) -> DatosApunte {
        DatosApunte { fecha: fecha(dia, mes), concepto: concepto.into(), importe, documento_id: None, notas: String::new() }
    }

    #[test]
    fn cuentas_con_nombre_unico_y_borrado_protegido() {
        let app = app_de_prueba();
        let c = app.bancos.crear_cuenta(cuenta("Caixa")).unwrap();
        assert!(matches!(app.bancos.crear_cuenta(cuenta("caixa")), Err(ErrorApp::Duplicado { .. })));
        let otra = app.bancos.crear_cuenta(cuenta("Caja")).unwrap();
        assert!(matches!(app.bancos.actualizar_cuenta(otra.id, cuenta("CAIXA")), Err(ErrorApp::Duplicado { .. })));
        assert_eq!(app.bancos.actualizar_cuenta(c.id, cuenta("Caixa nueva")).unwrap().datos.nombre, "Caixa nueva");

        app.bancos.crear_apunte(c.id, apunte(2, 1, "Recibo", dec!(-10))).unwrap();
        assert!(matches!(app.bancos.borrar_cuenta(c.id), Err(ErrorApp::NoPermitido { .. })));
        app.bancos.borrar_cuenta(otra.id).unwrap();
        let lista = app.bancos.listar_cuentas().unwrap();
        assert_eq!(lista.len(), 1);
        assert_eq!((lista[0].saldo, lista[0].apuntes), (dec!(90), 1));
    }

    #[test]
    fn apuntes_validados_saldo_y_extracto() {
        let app = app_de_prueba();
        let c = app.bancos.crear_cuenta(cuenta("Banco")).unwrap();
        assert!(matches!(
            app.bancos.crear_apunte(c.id, DatosApunte { fecha: fecha_de(2025, 12, 31), ..apunte(1, 1, "x", dec!(1)) }),
            Err(ErrorApp::Validacion { .. })
        ));
        let sin_doc = DatosApunte { documento_id: Some(99), ..apunte(5, 1, "Recibo", dec!(1)) };
        assert!(matches!(app.bancos.crear_apunte(c.id, sin_doc), Err(ErrorApp::Validacion { .. })));
        assert!(matches!(app.bancos.crear_apunte(99, apunte(5, 1, "x", dec!(1))), Err(ErrorApp::NoEncontrado { .. })));

        app.bancos.crear_apunte(c.id, apunte(5, 1, "Transferencia", dec!(250))).unwrap();
        let a = app.bancos.crear_apunte(c.id, apunte(10, 2, "Comisiones", dec!(-3.5))).unwrap();
        app.bancos.crear_apunte(c.id, apunte(1, 3, "Tarjeta", dec!(-40))).unwrap();
        assert_eq!(app.bancos.saldo(c.id, Some(fecha(28, 2))).unwrap().saldo, dec!(346.50));
        assert_eq!(app.bancos.saldo(c.id, None).unwrap().saldo, dec!(306.50), "hoy es 20/10/2026");

        let e = app.bancos.extracto(c.id, Some(fecha(1, 2)), None).unwrap();
        assert_eq!(e.saldo_anterior, dec!(350));
        assert_eq!(e.lineas.iter().map(|l| l.saldo).collect::<Vec<_>>(), [dec!(346.50), dec!(306.50)]);
        assert!(app.bancos.extracto(c.id, Some(fecha(2, 2)), Some(fecha(1, 2))).is_err());

        let cambiado = app.bancos.actualizar_apunte(a.id, apunte(11, 2, "Comisiones", dec!(-4))).unwrap();
        assert_eq!(cambiado.cuenta_id, c.id);
        assert!(matches!(app.bancos.actualizar_cuenta(c.id, DatosCuenta { fecha_saldo_inicial: Some(fecha(1, 2)), ..cuenta("Banco") }), Err(ErrorApp::Validacion { .. })));
        app.bancos.borrar_apunte(a.id).unwrap();
        assert!(matches!(app.bancos.borrar_apunte(a.id), Err(ErrorApp::NoEncontrado { .. })));
        assert_eq!(app.bancos.apuntes(c.id, None, None).unwrap().len(), 2);
        assert_eq!(app.bancos.conceptos().unwrap()[0], "Comisiones");
    }
}
