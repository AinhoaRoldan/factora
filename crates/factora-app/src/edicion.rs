//! Operaciones masivas del menú Editar de FactuCont.

use std::sync::Arc;

use factora_core::articulo::Articulo;
use factora_core::cliente;
use factora_core::edicion::{self, CambioPrecio, ModificacionPrecios, SeleccionArticulos};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::articulos::validacion;
use crate::error::ErrorApp;
use crate::{RepositorioAgentes, RepositorioArticulos, RepositorioClientes};

/// Resultado de una operación masiva.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoEdicion {
    /// Registros modificados.
    pub afectados: usize,
}

#[derive(Clone)]
pub struct ServicioEdicion {
    articulos: Arc<dyn RepositorioArticulos>,
    clientes: Arc<dyn RepositorioClientes>,
    agentes: Arc<dyn RepositorioAgentes>,
}

impl ServicioEdicion {
    pub fn new(
        articulos: Arc<dyn RepositorioArticulos>,
        clientes: Arc<dyn RepositorioClientes>,
        agentes: Arc<dyn RepositorioAgentes>,
    ) -> Self {
        Self { articulos, clientes, agentes }
    }

    /// Modificación automática de precios. Con `aplicar = false` solo simula (como «Visualizar»
    /// de FactuCont); con `true` guarda todos los cambios en una transacción («Fijar»).
    pub fn modificar_precios(&self, m: &ModificacionPrecios, aplicar: bool) -> Result<Vec<CambioPrecio>, ErrorApp> {
        let mut seleccionados = self.seleccion(&m.seleccion)?;
        let mut cambios = Vec::with_capacity(seleccionados.len());
        for a in &mut seleccionados {
            let margen_antes = edicion::margen_afectado(&a.datos, m.precio);
            let (antes, despues) = edicion::modificar_precio(&mut a.datos, m).map_err(|e| validacion("variacion", &e))?;
            cambios.push(CambioPrecio {
                articulo_id: a.id,
                codigo: a.datos.codigo.clone(),
                descripcion: a.datos.descripcion.clone(),
                antes,
                despues,
                margen_antes,
                margen_despues: edicion::margen_afectado(&a.datos, m.precio),
            });
        }
        if aplicar {
            self.articulos.actualizar_articulos(&seleccionados)?;
        }
        Ok(cambios)
    }

    /// Asignar comisiones a artículos: sobrescribe la comisión de los seleccionados.
    pub fn asignar_comisiones(&self, seleccion: &SeleccionArticulos, comision: Decimal) -> Result<ResultadoEdicion, ErrorApp> {
        if !(Decimal::ZERO..=Decimal::ONE_HUNDRED).contains(&comision) {
            return Err(validacion("comision", "debe estar entre 0 y 100"));
        }
        let mut seleccionados = self.seleccion(seleccion)?;
        seleccionados.iter_mut().for_each(|a| a.datos.comision = comision);
        self.articulos.actualizar_articulos(&seleccionados)?;
        Ok(ResultadoEdicion { afectados: seleccionados.len() })
    }

    /// Asignar agentes a clientes por rutas. Con `copiar_comision`, la comisión del agente pasa
    /// a cada cliente; si no, la comisión de los clientes no cambia.
    pub fn asignar_agente_por_ruta(&self, ruta: &str, agente_id: i64, copiar_comision: bool) -> Result<ResultadoEdicion, ErrorApp> {
        if ruta.trim().is_empty() {
            return Err(validacion("ruta", "indica la ruta"));
        }
        let agente = self.agentes.obtener_agente(agente_id)?.ok_or(ErrorApp::NoEncontrado { entidad: "agente", id: agente_id })?;
        let mut afectados = 0;
        for mut c in self.clientes.listar("")?.into_iter().filter(|c| cliente::misma_ruta(&c.datos.ruta, ruta)) {
            c.datos.agente_id = Some(agente.id);
            if copiar_comision {
                c.datos.comision = agente.datos.comision;
            }
            self.clientes.actualizar(&c)?;
            afectados += 1;
        }
        Ok(ResultadoEdicion { afectados })
    }

    /// Poner las existencias a cero. **Decisión**: no hay tabla de movimientos, así que se
    /// ajustan las existencias iniciales de cada artículo para que la existencia actual sea 0;
    /// los documentos posteriores vuelven a mover existencias desde cero. Sin selección afecta a
    /// todos los artículos, como en FactuCont.
    pub fn existencias_a_cero(&self, seleccion: &SeleccionArticulos) -> Result<ResultadoEdicion, ErrorApp> {
        let mut seleccionados: Vec<Articulo> = self.seleccion(seleccion)?.into_iter().filter(|a| !a.existencias.is_zero()).collect();
        for a in &mut seleccionados {
            a.datos.existencias_iniciales -= a.existencias;
            a.existencias = Decimal::ZERO;
        }
        self.articulos.actualizar_articulos(&seleccionados)?;
        Ok(ResultadoEdicion { afectados: seleccionados.len() })
    }

    fn seleccion(&self, seleccion: &SeleccionArticulos) -> Result<Vec<Articulo>, ErrorApp> {
        Ok(self.articulos.listar_articulos("")?.into_iter().filter(|a| seleccion.admite(&a.datos)).collect())
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use factora_core::agente::DatosAgente;
    use factora_core::articulo::{DatosArticulo, Tarifa};
    use factora_core::cliente::DatosCliente;
    use factora_core::documento::{DatosDocumento, Linea, TipoDocumento};
    use factora_core::edicion::{PrecioAfectado, Variacion};
    use factora_core::empresa::DatosEmpresa;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, RepositorioEmpresa};

    fn app() -> Aplicacion {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        let empresa = DatosEmpresa { codigo: "00001".into(), nombre: "ACME".into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() };
        repos.guardar_empresa(&empresa).unwrap();
        let app = Aplicacion::new(repos);
        for (codigo, familia) in [("A1", "Tornillería"), ("A2", "Tornillería"), ("B1", "Pinturas")] {
            let mut d = DatosArticulo {
                codigo: codigo.into(),
                descripcion: codigo.into(),
                familia: familia.into(),
                precio_compra: dec!(10.00),
                existencias_iniciales: dec!(8),
                ..Default::default()
            };
            d.tarifas[0] = Tarifa { margen: Some(dec!(50)), precio: Decimal::ZERO };
            d.tarifas[1] = Tarifa { margen: None, precio: dec!(20.00) };
            app.articulos.crear(d).unwrap();
        }
        app
    }

    fn por_familia(familia: &str) -> SeleccionArticulos {
        SeleccionArticulos { familia: Some(familia.into()), ..Default::default() }
    }

    #[test]
    fn simular_y_fijar_precios() {
        let app = app();
        let m = ModificacionPrecios { seleccion: por_familia("tornillería"), precio: PrecioAfectado::Compra, variacion: Variacion::Porcentaje(dec!(10)) };
        let simulados = app.edicion.modificar_precios(&m, false).unwrap();
        assert_eq!(simulados.iter().map(|c| (c.codigo.as_str(), c.despues)).collect::<Vec<_>>(), [("A1", dec!(11.00)), ("A2", dec!(11.00))]);
        assert_eq!(app.articulos.obtener(1).unwrap().datos.precio_compra, dec!(10.00), "la simulación no guarda");

        app.edicion.modificar_precios(&m, true).unwrap();
        let a1 = app.articulos.obtener(1).unwrap();
        assert_eq!((a1.datos.precio_compra, a1.datos.tarifas[0].precio, a1.datos.tarifas[1].precio), (dec!(11.00), dec!(16.50), dec!(20.00)));
        assert_eq!(app.articulos.obtener(3).unwrap().datos.precio_compra, dec!(10.00));

        let t1 = ModificacionPrecios { seleccion: SeleccionArticulos::default(), precio: PrecioAfectado::Tarifa1, variacion: Variacion::Importe(dec!(1)) };
        let cambios = app.edicion.modificar_precios(&t1, true).unwrap();
        assert_eq!((cambios[2].antes, cambios[2].despues, cambios[2].margen_antes, cambios[2].margen_despues), (dec!(15.00), dec!(16.00), Some(dec!(50)), Some(dec!(60))));

        let negativo = ModificacionPrecios { variacion: Variacion::Importe(dec!(-100)), ..t1 };
        assert!(matches!(app.edicion.modificar_precios(&negativo, true), Err(ErrorApp::Validacion { .. })));
    }

    #[test]
    fn comisiones_por_familia() {
        let app = app();
        assert_eq!(app.edicion.asignar_comisiones(&por_familia("Pinturas"), dec!(3)).unwrap().afectados, 1);
        assert_eq!(app.articulos.obtener(3).unwrap().datos.comision, dec!(3));
        assert_eq!(app.articulos.obtener(1).unwrap().datos.comision, dec!(0));
        assert!(app.edicion.asignar_comisiones(&SeleccionArticulos::default(), dec!(101)).is_err());
    }

    #[test]
    fn agentes_por_ruta() {
        let app = app();
        let agente = app.agentes.crear(DatosAgente { nombre: "Ana".into(), comision: dec!(4), ..Default::default() }).unwrap();
        for (nombre, ruta) in [("C1", "Norte"), ("C2", "norte "), ("C3", "Sur")] {
            app.clientes.crear(DatosCliente { nombre: nombre.into(), ruta: ruta.into(), comision: dec!(1), ..Default::default() }).unwrap();
        }
        assert_eq!(app.edicion.asignar_agente_por_ruta("NORTE", agente.id, false).unwrap().afectados, 2);
        let c1 = app.clientes.obtener(1).unwrap();
        assert_eq!((c1.datos.agente_id, c1.datos.comision), (Some(agente.id), dec!(1)));
        app.edicion.asignar_agente_por_ruta("Sur", agente.id, true).unwrap();
        assert_eq!(app.clientes.obtener(3).unwrap().datos.comision, dec!(4));
        assert!(matches!(app.edicion.asignar_agente_por_ruta("Sur", 99, true), Err(ErrorApp::NoEncontrado { .. })));
        assert!(matches!(app.edicion.asignar_agente_por_ruta(" ", agente.id, true), Err(ErrorApp::Validacion { .. })));
    }

    #[test]
    fn existencias_a_cero_ajusta_las_iniciales() {
        let app = app();
        let mut d = DatosDocumento::nuevo(TipoDocumento::Albaran, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        d.tercero.nombre = "Cliente".into();
        d.lineas = vec![Linea { articulo_id: Some(1), descripcion: "x".into(), cantidad: dec!(3), precio: dec!(1), iva: dec!(21), ..Default::default() }];
        app.documentos.crear(d.clone(), true).unwrap();
        assert_eq!(app.articulos.obtener(1).unwrap().existencias, dec!(5));

        assert_eq!(app.edicion.existencias_a_cero(&por_familia("Tornillería")).unwrap().afectados, 2);
        let a1 = app.articulos.obtener(1).unwrap();
        assert_eq!((a1.existencias, a1.datos.existencias_iniciales), (dec!(0), dec!(3)));
        assert_eq!(app.articulos.obtener(3).unwrap().existencias, dec!(8));

        app.documentos.crear(d, true).unwrap();
        assert_eq!(app.articulos.obtener(1).unwrap().existencias, dec!(-3), "los documentos siguientes mueven desde cero");
        assert_eq!(app.edicion.existencias_a_cero(&SeleccionArticulos::default()).unwrap().afectados, 2, "A2 ya estaba a cero");
        assert!(app.articulos.listar(&Default::default()).unwrap().iter().all(|a| a.existencias.is_zero()));
    }
}
