//! Configuración de funcionamiento de la empresa y la regla de límite de tiques.

use std::sync::Arc;

use factora_core::configuracion::Configuracion;
use factora_core::documento::{Documento, Estado, TipoDocumento};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reglas::ReglaDocumentos;
use crate::{GestorCertificados, ServicioEmpresa};

/// Puerto: configuración de la empresa abierta (una por base de datos).
pub trait RepositorioConfiguracion: Send + Sync {
    /// `None` si nunca se ha guardado (se usan los valores por omisión).
    fn obtener_configuracion(&self) -> Result<Option<Configuracion>, ErrorRepositorio>;
    fn guardar_configuracion(&self, configuracion: &Configuracion) -> Result<(), ErrorRepositorio>;
}

#[derive(Clone)]
pub struct ServicioConfiguracion {
    repositorio: Arc<dyn RepositorioConfiguracion>,
    /// Almacén de certificados al que avisar cuando la empresa cambia de certificado (índice de uso).
    uso_certificados: Option<(GestorCertificados, ServicioEmpresa)>,
}

impl ServicioConfiguracion {
    pub fn new(repositorio: Arc<dyn RepositorioConfiguracion>) -> Self {
        Self { repositorio, uso_certificados: None }
    }

    /// Cada vez que se guarde la configuración, anota en el almacén qué certificado usa la empresa.
    pub fn con_uso_certificados(self, certificados: GestorCertificados, empresa: ServicioEmpresa) -> Self {
        Self { uso_certificados: Some((certificados, empresa)), ..self }
    }

    pub fn obtener(&self) -> Result<Configuracion, ErrorApp> {
        Ok(self.repositorio.obtener_configuracion()?.unwrap_or_default())
    }

    pub fn actualizar(&self, configuracion: Configuracion) -> Result<Configuracion, ErrorApp> {
        let configuracion = configuracion.validar()?;
        self.repositorio.guardar_configuracion(&configuracion)?;
        // El índice es una ayuda que se puede reconstruir: si falla, no estropea el guardado.
        if let Some((certificados, empresa)) = &self.uso_certificados {
            if let Ok(datos) = empresa.obtener() {
                let _ = certificados.anotar_uso(&datos.codigo, configuracion.certificado.as_deref());
            }
        }
        Ok(configuracion)
    }

    /// Vuelve a los valores por omisión.
    pub fn restablecer(&self) -> Result<Configuracion, ErrorApp> {
        self.actualizar(Configuracion::default())
    }
}

/// Impide guardar tiques por encima del límite de factura simplificada configurado.
pub struct ReglaLimiteTiques {
    repositorio: Arc<dyn RepositorioConfiguracion>,
}

impl ReglaLimiteTiques {
    pub fn new(repositorio: Arc<dyn RepositorioConfiguracion>) -> Self {
        Self { repositorio }
    }
}

impl ReglaDocumentos for ReglaLimiteTiques {
    fn comprobar(&self, _anterior: Option<&Documento>, nuevo: Option<&Documento>) -> Result<(), ErrorApp> {
        let Some(doc) = nuevo.filter(|d| d.datos.tipo == TipoDocumento::Tique && d.estado != Estado::Anulado) else {
            return Ok(());
        };
        let configuracion = self.repositorio.obtener_configuracion()?.unwrap_or_default();
        configuracion.comprobar_tique(doc.totales.total).map_err(|mensaje| ErrorApp::NoPermitido { mensaje })
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_core::articulo::{DatosArticulo, Tarifa};
    use factora_core::banco::DatosCuenta;
    use factora_core::documento::{DatosDocumento, FiltroDocumentos, Linea, Situacion};
    use factora_core::plazos::FormaPago;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::CobroPlazo;
    use crate::pruebas::app_de_prueba;

    #[test]
    fn obtiene_valores_por_omision_y_guarda_validando() {
        let app = app_de_prueba();
        assert_eq!(app.configuracion.obtener().unwrap(), Configuracion::default());
        let c = Configuracion { texto_copia: " Copia ".into(), ..Default::default() };
        assert_eq!(app.configuracion.actualizar(c).unwrap().texto_copia, "Copia");
        assert_eq!(app.configuracion.obtener().unwrap().texto_copia, "Copia");
        let mal = Configuracion { sufijo_recibos: "x".into(), ..Default::default() };
        assert!(matches!(app.configuracion.actualizar(mal), Err(ErrorApp::Validacion { .. })));
        assert_eq!(app.configuracion.restablecer().unwrap().texto_copia, "COPIA");
    }

    fn tique(precio: rust_decimal::Decimal) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(TipoDocumento::Tique, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        d.lineas = vec![Linea { descripcion: "Venta".into(), precio, iva: dec!(21), ..Default::default() }];
        d
    }

    #[test]
    fn los_tiques_no_superan_el_limite_configurado() {
        let app = app_de_prueba();
        assert!(app.documentos.crear(tique(dec!(330)), true).is_ok(), "399,30 € con IVA");
        let error = app.documentos.crear(tique(dec!(331)), true).unwrap_err();
        assert!(matches!(&error, ErrorApp::NoPermitido { mensaje } if mensaje.contains("400")), "{error:?}");

        let borrador = app.documentos.crear(tique(dec!(10)), false).unwrap();
        assert!(app.documentos.actualizar(borrador.id, tique(dec!(1000))).is_err());

        let sin_limite = Configuracion { limite_tique: dec!(3000), ..Default::default() };
        app.configuracion.actualizar(sin_limite).unwrap();
        assert!(app.documentos.crear(tique(dec!(1000)), true).is_ok());
        let mut factura = tique(dec!(5000));
        factura.tipo = TipoDocumento::Factura;
        factura.tercero.nombre = "Cliente".into();
        factura.tercero.nif = "75546719E".into();
        assert!(app.documentos.crear(factura, true).is_ok(), "el límite solo afecta a los tiques");
    }

    fn activar(app: &crate::Aplicacion, cambio: impl FnOnce(&mut Configuracion)) {
        let mut c = Configuracion::default();
        cambio(&mut c);
        app.configuracion.actualizar(c).unwrap();
    }

    fn factura_a_plazos(app: &crate::Aplicacion) -> Documento {
        let mut d = tique(dec!(100));
        d.tipo = TipoDocumento::Factura;
        d.tercero.nombre = "Cliente".into();
        d.tercero.nif = "75546719E".into();
        d.forma_pago = Some(FormaPago::a_meses("30/60", &[1, 2]));
        app.documentos.crear(d, true).unwrap()
    }

    #[test]
    fn borra_los_plazos_al_cobrar_el_ultimo() {
        let app = app_de_prueba();
        let conserva = factura_a_plazos(&app);
        app.documentos.marcar_plazo(conserva.id, 1, true).unwrap();
        assert_eq!(app.documentos.marcar_plazo(conserva.id, 2, true).unwrap().datos.plazos.len(), 2, "desactivado por omisión");

        activar(&app, |c| c.borrar_plazos_pagados = true);
        let f = factura_a_plazos(&app);
        let f = app.documentos.marcar_plazo(f.id, 1, true).unwrap();
        assert_eq!((f.datos.plazos.len(), f.pendiente), (2, dec!(60.50)), "aún queda uno");
        let f = app.documentos.marcar_plazo(f.id, 2, true).unwrap();
        assert!(f.datos.plazos.is_empty() && f.pendiente.is_zero());
        let guardada = app.documentos.obtener(f.id).unwrap();
        assert!(guardada.datos.plazos.is_empty() && guardada.pendiente.is_zero());
        let resumen = app.documentos.listar(&FiltroDocumentos::de(TipoDocumento::Factura)).unwrap();
        assert_eq!(resumen.iter().find(|r| r.id == f.id).unwrap().situacion, Situacion::Cobrado);
        assert!(app.documentos.listar(&FiltroDocumentos { vencidos: true, ..Default::default() }).unwrap().is_empty());
        assert!(app.documentos.marcar_plazo(f.id, 1, false).is_err(), "el historial se ha perdido");

        // Cobro desde bancos: los plazos se borran cuando el apunte está hecho.
        let cuenta = app.bancos.crear_cuenta(DatosCuenta { nombre: "Banco".into(), ..Default::default() }).unwrap();
        let g = factura_a_plazos(&app);
        for numero in [1, 2] {
            app.cobros.cobrar_plazo(CobroPlazo { documento_id: g.id, numero, cuenta_id: cuenta.id, fecha: None, concepto: None }).unwrap();
        }
        let g = app.documentos.obtener(g.id).unwrap();
        assert!(g.datos.plazos.is_empty() && g.pendiente.is_zero());
        assert_eq!(app.bancos.saldo(cuenta.id, None).unwrap().saldo, dec!(121.00));

        // Un tique al contado nace cobrado: sin plazos.
        assert!(app.documentos.crear(tique(dec!(10)), true).unwrap().datos.plazos.is_empty());
    }

    #[test]
    fn un_albaran_cobrado_y_sin_plazos_sigue_cobrado_al_modificarlo() {
        let app = app_de_prueba();
        activar(&app, |c| c.borrar_plazos_pagados = true);
        let mut d = tique(dec!(100));
        d.tipo = TipoDocumento::Albaran;
        d.tercero.nombre = "Cliente".into();
        let a = app.documentos.crear(d.clone(), true).unwrap();
        let a = app.documentos.marcar_plazo(a.id, 1, true).unwrap();
        assert!(a.datos.plazos.is_empty());

        let mismo = app.documentos.actualizar(a.id, d.clone()).unwrap();
        assert!(mismo.datos.plazos.is_empty() && mismo.pendiente.is_zero(), "mismo total: sigue cobrado");
        d.lineas.push(Linea { descripcion: "Portes".into(), precio: dec!(10), iva: dec!(21), ..Default::default() });
        let mas = app.documentos.actualizar(a.id, d).unwrap();
        let plazos: Vec<_> = mas.datos.plazos.iter().map(|p| (p.importe, p.pagado)).collect();
        assert_eq!(plazos, [(dec!(121.00), true), (dec!(12.10), false)], "lo cobrado se conserva; queda la diferencia");
        assert_eq!(mas.pendiente, dec!(12.10));
    }

    fn articulo(app: &crate::Aplicacion) -> i64 {
        let mut datos = DatosArticulo { codigo: "TOR".into(), descripcion: "Tornillo".into(), precio_compra: dec!(10.00), ..Default::default() };
        datos.tarifas[0] = Tarifa { margen: Some(dec!(25)), precio: Decimal::ZERO };
        datos.tarifas[1] = Tarifa { margen: None, precio: dec!(20) };
        app.articulos.crear(datos).unwrap().id
    }

    fn compra(tipo: TipoDocumento, articulo: i64, precio: Decimal) -> DatosDocumento {
        let mut d = DatosDocumento::nuevo(tipo, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        d.tercero.nombre = "Proveedor".into();
        d.tercero.nif = "12345671F".into();
        d.referencia_externa = "F-1".into();
        d.lineas = vec![Linea { articulo_id: Some(articulo), descripcion: "Tornillo".into(), cantidad: dec!(10), precio, iva: dec!(21), ..Default::default() }];
        d
    }

    #[test]
    fn gastos_y_pedidos_recibidos_actualizan_el_precio_de_compra() {
        let app = app_de_prueba();
        let id = articulo(&app);
        app.documentos.crear(compra(TipoDocumento::Gasto, id, dec!(11)), true).unwrap();
        assert_eq!(app.articulos.obtener(id).unwrap().datos.precio_compra, dec!(10.00), "desactivado por omisión");

        activar(&app, |c| c.actualizar_precio_compra = true);
        let mut gasto = compra(TipoDocumento::Gasto, id, dec!(15.125));
        gasto.condiciones.iva_incluido = true;
        gasto.lineas[0].descuento = dec!(20);
        app.documentos.crear(gasto, true).unwrap();
        let a = app.articulos.obtener(id).unwrap();
        // 15,125 − 20 % = 12,100 con IVA ⇒ 10,00 sin IVA; la tarifa con margen la sigue.
        assert_eq!((a.datos.precio_compra, a.datos.tarifas[0].precio, a.datos.tarifas[1].precio), (dec!(10.00), dec!(12.50), dec!(20)));

        let pedido = app.documentos.crear(compra(TipoDocumento::PedidoProveedor, id, dec!(8)), true).unwrap();
        assert_eq!(app.articulos.obtener(id).unwrap().datos.precio_compra, dec!(10.00), "el pedido aún no se ha recibido");
        app.documentos.recibir_pedido(pedido.id, true).unwrap();
        let a = app.articulos.obtener(id).unwrap();
        assert_eq!((a.datos.precio_compra, a.datos.tarifas[0].precio), (dec!(8), dec!(10.00)));

        let venta = Linea { articulo_id: Some(id), descripcion: "Tornillo".into(), precio: dec!(1), iva: dec!(21), ..Default::default() };
        let mut factura = tique(dec!(1));
        factura.lineas = vec![venta];
        app.documentos.crear(factura, true).unwrap();
        assert_eq!(app.articulos.obtener(id).unwrap().datos.precio_compra, dec!(8), "las ventas no tocan la compra");
    }

    #[test]
    fn ajuste_del_iva_de_los_tiques_con_iva_incluido() {
        let app = app_de_prueba();
        let mut d = tique(dec!(10));
        d.condiciones.iva_incluido = true;
        let ajustado = app.documentos.crear(d.clone(), true).unwrap();
        assert_eq!((ajustado.totales.cuota_iva, ajustado.totales.total), (dec!(1.74), dec!(10.00)), "por omisión cuadra el total");

        activar(&app, |c| c.ajustar_iva_tiques = false);
        let sin_ajuste = app.documentos.crear(d.clone(), true).unwrap();
        assert_eq!((sin_ajuste.totales.base_imponible, sin_ajuste.totales.cuota_iva, sin_ajuste.totales.total), (dec!(8.26), dec!(1.73), dec!(9.99)));
        assert!(sin_ajuste.datos.condiciones.cuota_sobre_base);
        assert_eq!(sin_ajuste.datos.plazos[0].importe, dec!(9.99), "los plazos siguen al total guardado");

        let mut factura = d;
        factura.tipo = TipoDocumento::Factura;
        factura.tercero.nombre = "Cliente".into();
        factura.tercero.nif = "75546719E".into();
        factura.condiciones.cuota_sobre_base = true;
        assert_eq!(app.documentos.crear(factura, true).unwrap().totales.total, dec!(10.00), "solo afecta a los tiques");
    }
}
