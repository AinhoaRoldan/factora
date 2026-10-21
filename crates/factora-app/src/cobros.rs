//! Cobrar (o pagar) un plazo de un documento registrando el movimiento en una cuenta bancaria.
//!
//! **Diferencia intencionada**: en FactuCont los bancos están aislados de los cobros; Factora
//! permite enlazarlos. Combina [`ServicioDocumentos::marcar_plazo`] y
//! [`ServicioBancos::crear_apunte`] sin cambiar sus reglas.

use chrono::NaiveDate;
use factora_core::banco::{Apunte, DatosApunte, LONGITUD_CONCEPTO};
use factora_core::documento::{Documento, Lado};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::error::ErrorApp;
use crate::reloj::Reloj;
use crate::{ServicioBancos, ServicioDocumentos};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CobroPlazo {
    pub documento_id: i64,
    /// Número del plazo (1, 2…).
    pub numero: u32,
    pub cuenta_id: i64,
    /// Fecha del apunte; por omisión, hoy.
    #[serde(default)]
    pub fecha: Option<NaiveDate>,
    /// Concepto del apunte; por omisión «Cobro factura 2600001 (1/3)».
    #[serde(default)]
    pub concepto: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoCobro {
    pub documento: Documento,
    pub apunte: Apunte,
}

#[derive(Clone)]
pub struct ServicioCobros {
    documentos: ServicioDocumentos,
    bancos: ServicioBancos,
    reloj: Arc<dyn Reloj>,
}

impl ServicioCobros {
    pub fn new(documentos: ServicioDocumentos, bancos: ServicioBancos, reloj: Arc<dyn Reloj>) -> Self {
        Self { documentos, bancos, reloj }
    }

    /// Marca el plazo como cobrado/pagado y crea el apunte: ingreso en ventas, cargo en compras.
    pub fn cobrar_plazo(&self, cobro: CobroPlazo) -> Result<ResultadoCobro, ErrorApp> {
        let doc = self.documentos.obtener(cobro.documento_id)?;
        let plazo = doc.datos.plazos.iter().find(|p| p.numero == cobro.numero).ok_or_else(|| ErrorApp::NoPermitido {
            mensaje: format!("el documento no tiene el plazo {}", cobro.numero),
        })?;
        if plazo.pagado {
            return Err(ErrorApp::NoPermitido { mensaje: format!("el plazo {} ya está pagado", cobro.numero) });
        }
        let cuenta = self.bancos.obtener_cuenta(cobro.cuenta_id)?;
        if !cuenta.datos.activa {
            return Err(ErrorApp::NoPermitido { mensaje: format!("la cuenta «{}» está desactivada", cuenta.datos.nombre) });
        }
        let venta = doc.datos.tipo.lado() == Lado::Venta;
        let concepto = cobro.concepto.filter(|c| !c.trim().is_empty()).unwrap_or_else(|| {
            let texto = format!(
                "{} {} {} ({}/{})",
                if venta { "Cobro" } else { "Pago" },
                doc.datos.tipo.nombre(),
                doc.numero_visible(),
                plazo.numero,
                doc.datos.plazos.len()
            );
            texto.chars().take(LONGITUD_CONCEPTO).collect()
        });
        let datos = DatosApunte {
            fecha: cobro.fecha.unwrap_or_else(|| self.reloj.hoy()),
            concepto,
            importe: if venta { plazo.importe } else { -plazo.importe },
            documento_id: Some(doc.id),
            notas: doc.datos.tercero.nombre.clone(),
        };
        // El apunte se valida (concepto, importe) antes de tocar el documento.
        let datos = datos.validar()?;
        // Los plazos no se borran (opción `borrar_plazos_pagados`) hasta que el apunte está hecho:
        // si falla, el plazo vuelve a quedar pendiente.
        let documento = self.documentos.marcar_plazo_conservando(doc.id, cobro.numero, true)?;
        match self.bancos.crear_apunte(cuenta.id, datos) {
            Ok(apunte) => Ok(ResultadoCobro { documento: self.documentos.borrar_plazos_pagados(documento)?, apunte }),
            Err(e) => {
                self.documentos.marcar_plazo_conservando(doc.id, cobro.numero, false)?;
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use factora_core::banco::DatosCuenta;
    use factora_core::documento::{DatosDocumento, Linea, TipoDocumento};
    use factora_core::plazos::FormaPago;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::{app_de_prueba, fecha};

    #[test]
    fn cobra_un_plazo_y_lo_apunta_en_la_cuenta() {
        let app = app_de_prueba();
        let cuenta = app.bancos.crear_cuenta(DatosCuenta { nombre: "Banco".into(), ..Default::default() }).unwrap();
        let mut d = DatosDocumento::nuevo(TipoDocumento::Factura, fecha(20, 10));
        d.tercero.nombre = "Cliente 1".into();
        d.tercero.nif = "75546719E".into();
        d.lineas = vec![Linea { descripcion: "Servicio".into(), precio: dec!(100), iva: dec!(21), ..Default::default() }];
        d.forma_pago = Some(FormaPago::a_meses("30/60", &[1, 2]));
        let f = app.documentos.crear(d, true).unwrap();

        let cobro = CobroPlazo { documento_id: f.id, numero: 1, cuenta_id: cuenta.id, fecha: None, concepto: None };
        let r = app.cobros.cobrar_plazo(cobro.clone()).unwrap();
        assert_eq!(r.documento.pendiente, dec!(60.50));
        assert_eq!(r.apunte.datos.importe, dec!(60.50));
        assert_eq!(r.apunte.datos.concepto, "Cobro factura 2600001 (1/2)");
        assert_eq!((r.apunte.datos.fecha, r.apunte.datos.documento_id), (fecha(20, 10), Some(f.id)));
        assert!(matches!(app.cobros.cobrar_plazo(cobro.clone()), Err(ErrorApp::NoPermitido { .. })), "ya cobrado");
        assert!(matches!(app.cobros.cobrar_plazo(CobroPlazo { numero: 9, ..cobro.clone() }), Err(ErrorApp::NoPermitido { .. })));

        let mal = CobroPlazo { numero: 2, concepto: Some("x".repeat(40)), ..cobro };
        assert!(app.cobros.cobrar_plazo(mal).is_err());
        assert!(!app.documentos.obtener(f.id).unwrap().datos.plazos[1].pagado, "si el apunte falla, el plazo no queda cobrado");
        assert_eq!(app.bancos.saldo(cuenta.id, None).unwrap().saldo, dec!(60.50));
    }

    #[test]
    fn el_pago_de_un_gasto_es_un_cargo() {
        let app = app_de_prueba();
        let cuenta = app.bancos.crear_cuenta(DatosCuenta { nombre: "Banco".into(), ..Default::default() }).unwrap();
        let mut d = DatosDocumento::nuevo(TipoDocumento::Gasto, fecha(1, 10));
        d.tercero.nombre = "Proveedor".into();
        d.referencia_externa = "F-1".into();
        d.lineas = vec![Linea { descripcion: "Material".into(), precio: dec!(50), iva: dec!(21), ..Default::default() }];
        let g = app.documentos.crear(d, true).unwrap();
        let cobro = CobroPlazo { documento_id: g.id, numero: 1, cuenta_id: cuenta.id, fecha: Some(fecha(2, 10)), concepto: Some("Recibo".into()) };
        let r = app.cobros.cobrar_plazo(cobro).unwrap();
        assert_eq!((r.apunte.datos.importe, r.apunte.datos.concepto.as_str()), (dec!(-60.50), "Recibo"));
    }
}
