//! Dobles de prueba: implementación en memoria de todos los puertos de persistencia.
//! Cada módulo nuevo añade aquí su repositorio para que los casos de uso se prueben sin SQLite.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::NaiveDate;
use factora_core::banco::{Apunte, Cuenta, DatosApunte, DatosCuenta};
use factora_core::configuracion::Configuracion;
use factora_core::ejercicio::EjercicioCerrado;

use factora_core::cliente::{Cliente, DatosCliente};
use factora_core::correo::{ConfiguracionCorreo, EstadoMensaje, Mensaje, PlantillaCorreo};
use factora_core::documento::{Documento, Estado, FiltroDocumentos, ResumenDocumento, TipoDocumento};
use factora_core::empresa::DatosEmpresa;
use factora_core::recibos::{DatosReciboManual, ReciboManual};
use factora_core::verifactu::{RegistroFacturacion, TipoRegistro};

use factora_core::fiscal::bienes::{Bien, DatosBien};
use factora_core::fiscal::liquidacion::{Liquidacion, ModeloLiquidacion};
use factora_core::fiscal::periodo::PeriodoFiscal;

use crate::{
    ErrorRepositorio, RepositorioBienes, RepositorioClientes, RepositorioCorreo, RepositorioDocumentos,
    RepositorioEmpresa, RepositorioFiscal, RepositorioImpresion, RepositorioVerifactu,
    Aplicacion, DatosCopia, InfoCopia, InformeOptimizacion, MantenimientoBase, ManifiestoCopia, RelojFijo,
    RepositorioBancos, RepositorioConfiguracion, RepositorioEjercicios,
};

#[derive(Default)]
pub struct RepositoriosEnMemoria {
    empresa: Mutex<Option<DatosEmpresa>>,
    clientes: Mutex<Vec<Cliente>>,
    documentos: Mutex<Vec<Documento>>,
    plantillas: Mutex<Vec<(TipoDocumento, String)>>,
    impresiones: Mutex<Vec<i64>>,
    registros: Mutex<Vec<RegistroFacturacion>>,
    datos_envio: Mutex<Vec<(i64, factora_core::verifactu_xml::DatosEnvio)>>,
    envios_aeat: Mutex<Vec<factora_core::envio_aeat::EnvioAeat>>,
    situaciones_aeat: Mutex<Vec<factora_core::envio_aeat::SituacionRegistro>>,
    correo: Mutex<Option<ConfiguracionCorreo>>,
    plantillas_correo: Mutex<Vec<(TipoDocumento, PlantillaCorreo)>>,
    mensajes: Mutex<Vec<Mensaje>>,
    maestros: maestros::MaestrosEnMemoria,
    bienes: Mutex<Vec<Bien>>,
    liquidaciones: Mutex<Vec<Liquidacion>>,
    cuentas: Mutex<Vec<Cuenta>>,
    apuntes: Mutex<Vec<Apunte>>,
    configuracion: Mutex<Option<Configuracion>>,
    cerrados: Mutex<Vec<EjercicioCerrado>>,
    /// Copias pedidas a `MantenimientoBase` (destino y datos).
    pub copias: Mutex<Vec<(Option<PathBuf>, DatosCopia)>>,
    remesas: Mutex<Vec<crate::Remesa>>,
    recibos_manuales: Mutex<Vec<ReciboManual>>,
    devoluciones: Mutex<Vec<crate::Devolucion>>,
    variantes: variantes::VariantesEnMemoria,
}

pub fn fecha_de(anio: i32, mes: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(anio, mes, dia).unwrap()
}

/// Fecha de 2026.
pub fn fecha(dia: u32, mes: u32) -> NaiveDate {
    fecha_de(2026, mes, dia)
}

/// Empresa ACME (ejercicio 2026) en memoria con el reloj a 20/10/2026.
pub fn app_y_repositorios() -> (Aplicacion, Arc<RepositoriosEnMemoria>) {
    let repos = Arc::new(RepositoriosEnMemoria::default());
    repos
        .guardar_empresa(&DatosEmpresa {
            codigo: "00001".into(),
            nombre: "ACME".into(),
            nif: "12345671F".into(),
            ejercicio: 2026,
            ..Default::default()
        })
        .unwrap();
    (Aplicacion::con_reloj(repos.clone(), Arc::new(RelojFijo(fecha(20, 10)))), repos)
}

pub fn app_de_prueba() -> Aplicacion {
    app_y_repositorios().0
}

/// Repositorios en memoria de artículos, proveedores, agentes, formas de pago y listas.
mod maestros {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use factora_core::agente::{Agente, DatosAgente};
    use factora_core::articulo::{Articulo, DatosArticulo};
    use factora_core::listas::{FormaPagoGuardada, Lista};
    use factora_core::plazos::FormaPago;
    use factora_core::proveedor::{DatosProveedor, Proveedor};
    use rust_decimal::Decimal;

    use super::RepositoriosEnMemoria;
    use crate::{
        ErrorRepositorio, RepositorioAgentes, RepositorioArticulos, RepositorioFormasPago, RepositorioListas,
        RepositorioProveedores,
    };

    #[derive(Default)]
    pub struct MaestrosEnMemoria {
        articulos: Mutex<Vec<(i64, DatosArticulo)>>,
        proveedores: Mutex<Vec<Proveedor>>,
        agentes: Mutex<Vec<Agente>>,
        formas_pago: Mutex<Vec<FormaPagoGuardada>>,
        listas: Mutex<HashMap<Lista, Vec<String>>>,
    }

    fn siguiente_id(ids: impl Iterator<Item = i64>) -> i64 {
        ids.max().unwrap_or(0) + 1
    }

    fn contiene(campos: &[&str], filtro: &str) -> bool {
        let filtro = filtro.to_lowercase();
        campos.iter().any(|c| c.to_lowercase().contains(&filtro))
    }

    impl RepositoriosEnMemoria {
        fn articulo(&self, id: i64, datos: DatosArticulo) -> Articulo {
            let movimientos: Decimal = self
                .documentos
                .lock()
                .unwrap()
                .iter()
                .flat_map(|d| d.movimientos_stock())
                .filter(|(a, _)| *a == id)
                .map(|(_, cantidad)| cantidad)
                .sum();
            Articulo { id, existencias: datos.existencias_iniciales + movimientos, datos }
        }
    }

    impl RepositorioArticulos for RepositoriosEnMemoria {
        fn listar_articulos(&self, texto: &str) -> Result<Vec<Articulo>, ErrorRepositorio> {
            let mut lista: Vec<_> = self
                .maestros
                .articulos
                .lock()
                .unwrap()
                .iter()
                .filter(|(_, d)| contiene(&[&d.codigo, &d.descripcion, &d.referencia_proveedor, &d.codigo_barras], texto))
                .cloned()
                .collect();
            lista.sort_by(|a, b| a.1.codigo.cmp(&b.1.codigo));
            Ok(lista.into_iter().map(|(id, d)| self.articulo(id, d)).collect())
        }
        fn obtener_articulo(&self, id: i64) -> Result<Option<Articulo>, ErrorRepositorio> {
            let datos = self.maestros.articulos.lock().unwrap().iter().find(|(i, _)| *i == id).map(|(_, d)| d.clone());
            Ok(datos.map(|d| self.articulo(id, d)))
        }
        fn obtener_articulo_por_codigo(&self, codigo: &str) -> Result<Option<Articulo>, ErrorRepositorio> {
            let encontrado = self.maestros.articulos.lock().unwrap().iter().find(|(_, d)| d.codigo == codigo).cloned();
            Ok(encontrado.map(|(id, d)| self.articulo(id, d)))
        }
        fn insertar_articulo(&self, datos: &DatosArticulo) -> Result<Articulo, ErrorRepositorio> {
            let id = {
                let mut articulos = self.maestros.articulos.lock().unwrap();
                let id = siguiente_id(articulos.iter().map(|(i, _)| *i));
                articulos.push((id, datos.clone()));
                id
            };
            Ok(self.articulo(id, datos.clone()))
        }
        fn actualizar_articulos(&self, lote: &[Articulo]) -> Result<(), ErrorRepositorio> {
            let mut articulos = self.maestros.articulos.lock().unwrap();
            for a in lote {
                if let Some((_, d)) = articulos.iter_mut().find(|(i, _)| *i == a.id) {
                    *d = a.datos.clone();
                }
            }
            Ok(())
        }
        fn borrar_articulo(&self, id: i64) -> Result<bool, ErrorRepositorio> {
            let mut articulos = self.maestros.articulos.lock().unwrap();
            let antes = articulos.len();
            articulos.retain(|(i, _)| *i != id);
            Ok(articulos.len() != antes)
        }
    }

    impl RepositorioProveedores for RepositoriosEnMemoria {
        fn listar_proveedores(&self, filtro: &str) -> Result<Vec<Proveedor>, ErrorRepositorio> {
            let proveedores = self.maestros.proveedores.lock().unwrap();
            Ok(proveedores.iter().filter(|p| contiene(&[&p.datos.codigo, &p.datos.nombre, &p.datos.nif], filtro)).cloned().collect())
        }
        fn obtener_proveedor(&self, id: i64) -> Result<Option<Proveedor>, ErrorRepositorio> {
            Ok(self.maestros.proveedores.lock().unwrap().iter().find(|p| p.id == id).cloned())
        }
        fn obtener_proveedor_por_codigo(&self, codigo: &str) -> Result<Option<Proveedor>, ErrorRepositorio> {
            Ok(self.maestros.proveedores.lock().unwrap().iter().find(|p| p.datos.codigo == codigo).cloned())
        }
        fn codigos_proveedores(&self) -> Result<Vec<String>, ErrorRepositorio> {
            Ok(self.maestros.proveedores.lock().unwrap().iter().map(|p| p.datos.codigo.clone()).collect())
        }
        fn insertar_proveedor(&self, datos: &DatosProveedor) -> Result<Proveedor, ErrorRepositorio> {
            let mut proveedores = self.maestros.proveedores.lock().unwrap();
            let p = Proveedor { id: siguiente_id(proveedores.iter().map(|p| p.id)), datos: datos.clone() };
            proveedores.push(p.clone());
            Ok(p)
        }
        fn actualizar_proveedor(&self, proveedor: &Proveedor) -> Result<(), ErrorRepositorio> {
            if let Some(p) = self.maestros.proveedores.lock().unwrap().iter_mut().find(|p| p.id == proveedor.id) {
                *p = proveedor.clone();
            }
            Ok(())
        }
        fn borrar_proveedor(&self, id: i64) -> Result<bool, ErrorRepositorio> {
            let mut proveedores = self.maestros.proveedores.lock().unwrap();
            let antes = proveedores.len();
            proveedores.retain(|p| p.id != id);
            Ok(proveedores.len() != antes)
        }
    }

    impl RepositorioAgentes for RepositoriosEnMemoria {
        fn listar_agentes(&self, filtro: &str) -> Result<Vec<Agente>, ErrorRepositorio> {
            let agentes = self.maestros.agentes.lock().unwrap();
            Ok(agentes.iter().filter(|a| contiene(&[&a.datos.codigo, &a.datos.nombre], filtro)).cloned().collect())
        }
        fn obtener_agente(&self, id: i64) -> Result<Option<Agente>, ErrorRepositorio> {
            Ok(self.maestros.agentes.lock().unwrap().iter().find(|a| a.id == id).cloned())
        }
        fn obtener_agente_por_codigo(&self, codigo: &str) -> Result<Option<Agente>, ErrorRepositorio> {
            Ok(self.maestros.agentes.lock().unwrap().iter().find(|a| a.datos.codigo == codigo).cloned())
        }
        fn codigos_agentes(&self) -> Result<Vec<String>, ErrorRepositorio> {
            Ok(self.maestros.agentes.lock().unwrap().iter().map(|a| a.datos.codigo.clone()).collect())
        }
        fn insertar_agente(&self, datos: &DatosAgente) -> Result<Agente, ErrorRepositorio> {
            let mut agentes = self.maestros.agentes.lock().unwrap();
            let a = Agente { id: siguiente_id(agentes.iter().map(|a| a.id)), datos: datos.clone() };
            agentes.push(a.clone());
            Ok(a)
        }
        fn actualizar_agente(&self, agente: &Agente) -> Result<(), ErrorRepositorio> {
            if let Some(a) = self.maestros.agentes.lock().unwrap().iter_mut().find(|a| a.id == agente.id) {
                *a = agente.clone();
            }
            Ok(())
        }
        fn borrar_agente(&self, id: i64) -> Result<bool, ErrorRepositorio> {
            let mut agentes = self.maestros.agentes.lock().unwrap();
            let antes = agentes.len();
            agentes.retain(|a| a.id != id);
            Ok(agentes.len() != antes)
        }
    }

    impl RepositorioFormasPago for RepositoriosEnMemoria {
        fn listar_formas_pago(&self) -> Result<Vec<FormaPagoGuardada>, ErrorRepositorio> {
            Ok(self.maestros.formas_pago.lock().unwrap().clone())
        }
        fn obtener_forma_pago(&self, id: i64) -> Result<Option<FormaPagoGuardada>, ErrorRepositorio> {
            Ok(self.maestros.formas_pago.lock().unwrap().iter().find(|f| f.id == id).cloned())
        }
        fn obtener_forma_pago_por_nombre(&self, nombre: &str) -> Result<Option<FormaPagoGuardada>, ErrorRepositorio> {
            let formas = self.maestros.formas_pago.lock().unwrap();
            Ok(formas.iter().find(|f| f.forma.nombre.to_lowercase() == nombre.to_lowercase()).cloned())
        }
        fn insertar_forma_pago(&self, forma: &FormaPago) -> Result<FormaPagoGuardada, ErrorRepositorio> {
            let mut formas = self.maestros.formas_pago.lock().unwrap();
            let f = FormaPagoGuardada { id: siguiente_id(formas.iter().map(|f| f.id)), forma: forma.clone() };
            formas.push(f.clone());
            Ok(f)
        }
        fn actualizar_forma_pago(&self, forma: &FormaPagoGuardada) -> Result<(), ErrorRepositorio> {
            if let Some(f) = self.maestros.formas_pago.lock().unwrap().iter_mut().find(|f| f.id == forma.id) {
                *f = forma.clone();
            }
            Ok(())
        }
        fn borrar_forma_pago(&self, id: i64) -> Result<bool, ErrorRepositorio> {
            let mut formas = self.maestros.formas_pago.lock().unwrap();
            let antes = formas.len();
            formas.retain(|f| f.id != id);
            Ok(formas.len() != antes)
        }
    }

    impl RepositorioListas for RepositoriosEnMemoria {
        fn obtener_lista(&self, lista: Lista) -> Result<Vec<String>, ErrorRepositorio> {
            Ok(self.maestros.listas.lock().unwrap().get(&lista).cloned().unwrap_or_default())
        }
        fn guardar_lista(&self, lista: Lista, valores: &[String]) -> Result<(), ErrorRepositorio> {
            self.maestros.listas.lock().unwrap().insert(lista, valores.to_vec());
            Ok(())
        }
    }
}

impl RepositorioEmpresa for RepositoriosEnMemoria {
    fn obtener_empresa(&self) -> Result<Option<DatosEmpresa>, ErrorRepositorio> {
        Ok(self.empresa.lock().unwrap().clone())
    }
    fn guardar_empresa(&self, datos: &DatosEmpresa) -> Result<(), ErrorRepositorio> {
        *self.empresa.lock().unwrap() = Some(datos.clone());
        Ok(())
    }
}

impl RepositorioClientes for RepositoriosEnMemoria {
    fn listar(&self, filtro: &str) -> Result<Vec<Cliente>, ErrorRepositorio> {
        let filtro = filtro.to_lowercase();
        let clientes = self.clientes.lock().unwrap();
        Ok(clientes.iter().filter(|c| c.datos.nombre.to_lowercase().contains(&filtro)).cloned().collect())
    }
    fn obtener(&self, id: i64) -> Result<Option<Cliente>, ErrorRepositorio> {
        Ok(self.clientes.lock().unwrap().iter().find(|c| c.id == id).cloned())
    }
    fn obtener_por_codigo(&self, codigo: &str) -> Result<Option<Cliente>, ErrorRepositorio> {
        Ok(self.clientes.lock().unwrap().iter().find(|c| c.datos.codigo == codigo).cloned())
    }
    fn codigos(&self) -> Result<Vec<String>, ErrorRepositorio> {
        Ok(self.clientes.lock().unwrap().iter().map(|c| c.datos.codigo.clone()).collect())
    }
    fn insertar(&self, datos: &DatosCliente) -> Result<Cliente, ErrorRepositorio> {
        let mut clientes = self.clientes.lock().unwrap();
        let cliente = Cliente { id: clientes.iter().map(|c| c.id).max().unwrap_or(0) + 1, datos: datos.clone() };
        clientes.push(cliente.clone());
        Ok(cliente)
    }
    fn actualizar(&self, cliente: &Cliente) -> Result<(), ErrorRepositorio> {
        if let Some(c) = self.clientes.lock().unwrap().iter_mut().find(|c| c.id == cliente.id) {
            *c = cliente.clone();
        }
        Ok(())
    }
    fn borrar(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut clientes = self.clientes.lock().unwrap();
        let antes = clientes.len();
        clientes.retain(|c| c.id != id);
        Ok(clientes.len() != antes)
    }
}

impl RepositorioDocumentos for RepositoriosEnMemoria {
    fn listar_documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<ResumenDocumento>, ErrorRepositorio> {
        let todos = self.documentos.lock().unwrap().clone();
        let rectificada = |id: i64| todos.iter().any(|r| r.rectifica == Some(id) && r.estado != Estado::Anulado);
        Ok(self
            .documentos(filtro)?
            .iter()
            .map(|d| ResumenDocumento { rectificada: rectificada(d.id), ..ResumenDocumento::from(d) })
            .collect())
    }
    fn documentos(&self, filtro: &FiltroDocumentos) -> Result<Vec<Documento>, ErrorRepositorio> {
        Ok(self.documentos.lock().unwrap().iter().filter(|d| filtro.admite(d)).cloned().collect())
    }
    fn obtener_documento(&self, id: i64) -> Result<Option<Documento>, ErrorRepositorio> {
        Ok(self.documentos.lock().unwrap().iter().find(|d| d.id == id).cloned())
    }
    fn ultimo_numero(&self, tipo: TipoDocumento, serie: &str, ejercicio: i32) -> Result<Option<u32>, ErrorRepositorio> {
        let documentos = self.documentos.lock().unwrap();
        Ok(documentos
            .iter()
            .filter(|d| d.datos.tipo == tipo && d.datos.serie == serie && d.ejercicio == ejercicio)
            .filter_map(|d| d.numero)
            .max())
    }
    fn series(&self, tipo: TipoDocumento) -> Result<Vec<String>, ErrorRepositorio> {
        let mut series: Vec<_> =
            self.documentos.lock().unwrap().iter().filter(|d| d.datos.tipo == tipo).map(|d| d.datos.serie.clone()).collect();
        series.sort();
        series.dedup();
        Ok(series)
    }
    fn guardar_documentos(&self, lote: &mut [Documento]) -> Result<(), ErrorRepositorio> {
        let mut documentos = self.documentos.lock().unwrap();
        let mut insertado = None;
        for doc in lote.iter_mut() {
            if doc.destino == Some(0) {
                doc.destino = insertado;
            }
            if doc.id == 0 {
                doc.id = documentos.iter().map(|d| d.id).max().unwrap_or(0) + 1;
                insertado.get_or_insert(doc.id);
                documentos.push(doc.clone());
            } else if let Some(d) = documentos.iter_mut().find(|d| d.id == doc.id) {
                *d = doc.clone();
            }
        }
        Ok(())
    }
    fn guardar_documentos_con_registros(
        &self,
        lote: &mut [Documento],
        registros: Vec<Option<crate::GeneradorRegistro>>,
    ) -> Result<(), ErrorRepositorio> {
        if registros.len() != lote.len() {
            return Err(ErrorRepositorio("hace falta un generador de registro (o ninguno) por documento".into()));
        }
        // Todo o nada, como la transacción de la base de datos: si falla, se deshace.
        let antes = (self.documentos.lock().unwrap().clone(), self.registros.lock().unwrap().len(), self.datos_envio.lock().unwrap().len());
        self.guardar_documentos(lote)?;
        for (doc, generador) in lote.iter().zip(registros) {
            let Some(generador) = generador else { continue };
            let anterior = self.registros.lock().unwrap().last().cloned();
            let (mut registro, datos) = generador(doc, anterior.as_ref());
            if let Err(e) = RepositorioVerifactu::anadir_registro(self, &mut registro, &datos) {
                *self.documentos.lock().unwrap() = antes.0;
                self.registros.lock().unwrap().truncate(antes.1);
                self.datos_envio.lock().unwrap().truncate(antes.2);
                return Err(e);
            }
        }
        Ok(())
    }
    fn borrar_documento(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut documentos = self.documentos.lock().unwrap();
        let antes = documentos.len();
        documentos.retain(|d| d.id != id);
        documentos.iter_mut().filter(|d| d.destino == Some(id)).for_each(|d| d.destino = None);
        Ok(documentos.len() != antes)
    }
}

impl RepositorioImpresion for RepositoriosEnMemoria {
    fn plantilla(&self, tipo: TipoDocumento) -> Result<Option<String>, ErrorRepositorio> {
        Ok(self.plantillas.lock().unwrap().iter().find(|(t, _)| *t == tipo).map(|(_, c)| c.clone()))
    }
    fn guardar_plantilla(&self, tipo: TipoDocumento, contenido: &str) -> Result<(), ErrorRepositorio> {
        let mut plantillas = self.plantillas.lock().unwrap();
        plantillas.retain(|(t, _)| *t != tipo);
        plantillas.push((tipo, contenido.to_string()));
        Ok(())
    }
    fn borrar_plantilla(&self, tipo: TipoDocumento) -> Result<(), ErrorRepositorio> {
        self.plantillas.lock().unwrap().retain(|(t, _)| *t != tipo);
        Ok(())
    }
    fn impresiones(&self, documento_id: i64) -> Result<u32, ErrorRepositorio> {
        Ok(self.impresiones.lock().unwrap().iter().filter(|&&d| d == documento_id).count() as u32)
    }
    fn anotar_impresion(&self, documento_id: i64) -> Result<(), ErrorRepositorio> {
        self.impresiones.lock().unwrap().push(documento_id);
        Ok(())
    }
}

impl RepositorioVerifactu for RepositoriosEnMemoria {
    fn ultimo_registro(&self) -> Result<Option<RegistroFacturacion>, ErrorRepositorio> {
        Ok(self.registros.lock().unwrap().last().cloned())
    }
    fn anadir_registro(&self, registro: &mut RegistroFacturacion, datos: &factora_core::verifactu_xml::DatosEnvio) -> Result<(), ErrorRepositorio> {
        let mut registros = self.registros.lock().unwrap();
        registro.id = registros.len() as i64 + 1;
        registros.push(registro.clone());
        self.datos_envio.lock().unwrap().push((registro.id, datos.clone()));
        Ok(())
    }
    fn registros(
        &self,
        desde: Option<chrono::NaiveDate>,
        hasta: Option<chrono::NaiveDate>,
    ) -> Result<Vec<RegistroFacturacion>, ErrorRepositorio> {
        let registros = self.registros.lock().unwrap();
        Ok(registros
            .iter()
            .filter(|r| desde.is_none_or(|d| r.fecha_expedicion >= d) && hasta.is_none_or(|h| r.fecha_expedicion <= h))
            .cloned()
            .collect())
    }
    fn buscar_registros(&self, filtro: &factora_core::verifactu::FiltroRegistros) -> Result<factora_core::verifactu::PaginaRegistros, ErrorRepositorio> {
        let situaciones = self.situaciones_aeat.lock().unwrap();
        let mut todos: Vec<RegistroFacturacion> = self
            .registros
            .lock()
            .unwrap()
            .iter()
            .filter(|r| {
                let situacion = situaciones.iter().find(|s| s.registro_id == r.id && s.entorno == filtro.entorno).map(|s| s.estado);
                filtro.coincide(r, situacion)
            })
            .cloned()
            .collect();
        todos.reverse();
        let total = todos.len();
        let registros: Vec<RegistroFacturacion> = todos.into_iter().skip(filtro.desplazamiento).take(filtro.limite_efectivo()).collect();
        let situaciones = situaciones
            .iter()
            .filter(|s| s.entorno == filtro.entorno && registros.iter().any(|r| r.id == s.registro_id))
            .cloned()
            .collect();
        Ok(factora_core::verifactu::PaginaRegistros { total, registros, situaciones })
    }
    fn datos_envio(&self, registro_id: i64) -> Result<Option<factora_core::verifactu_xml::DatosEnvio>, ErrorRepositorio> {
        Ok(self.datos_envio.lock().unwrap().iter().find(|(id, _)| *id == registro_id).map(|(_, d)| d.clone()))
    }
    fn anadir_registro_encadenado(
        &self,
        generador: &dyn Fn(Option<&RegistroFacturacion>) -> (RegistroFacturacion, factora_core::verifactu_xml::DatosEnvio),
    ) -> Result<RegistroFacturacion, ErrorRepositorio> {
        let anterior = self.registros.lock().unwrap().last().cloned();
        let (mut registro, datos) = generador(anterior.as_ref());
        self.anadir_registro(&mut registro, &datos)?;
        Ok(registro)
    }
    fn registro_alta(&self, documento_id: i64) -> Result<Option<RegistroFacturacion>, ErrorRepositorio> {
        let registros = self.registros.lock().unwrap();
        Ok(registros.iter().find(|r| r.documento_id == documento_id && r.tipo == TipoRegistro::Alta).cloned())
    }
}

impl crate::RepositorioEnviosAeat for RepositoriosEnMemoria {
    fn pendientes(
        &self,
        entorno: factora_core::envio_aeat::EntornoAeat,
        limite: usize,
    ) -> Result<Vec<crate::RegistroParaEnviar>, ErrorRepositorio> {
        let situaciones = self.situaciones_aeat.lock().unwrap();
        let datos = self.datos_envio.lock().unwrap();
        Ok(self
            .registros
            .lock()
            .unwrap()
            .iter()
            .filter(|r| !situaciones.iter().any(|s| s.registro_id == r.id && s.entorno == entorno))
            .take(limite)
            .map(|r| crate::RegistroParaEnviar {
                registro: r.clone(),
                datos: datos.iter().find(|(id, _)| *id == r.id).map(|(_, d)| d.clone()),
            })
            .collect())
    }
    fn anotar_envio(
        &self,
        envio: &mut factora_core::envio_aeat::EnvioAeat,
        situaciones: &mut [factora_core::envio_aeat::SituacionRegistro],
    ) -> Result<(), ErrorRepositorio> {
        let mut envios = self.envios_aeat.lock().unwrap();
        envio.id = envios.len() as i64 + 1;
        envios.push(envio.clone());
        let mut guardadas = self.situaciones_aeat.lock().unwrap();
        for s in situaciones.iter_mut() {
            s.envio_id = envio.id;
            guardadas.retain(|g| !(g.registro_id == s.registro_id && g.entorno == s.entorno));
            guardadas.push(s.clone());
        }
        Ok(())
    }
    fn ultimo_envio(&self, entorno: factora_core::envio_aeat::EntornoAeat) -> Result<Option<factora_core::envio_aeat::EnvioAeat>, ErrorRepositorio> {
        Ok(self.envios_aeat.lock().unwrap().iter().rev().find(|e| e.entorno == entorno).cloned())
    }
    fn envios(&self, entorno: factora_core::envio_aeat::EntornoAeat, limite: usize) -> Result<Vec<factora_core::envio_aeat::EnvioAeat>, ErrorRepositorio> {
        Ok(self.envios_aeat.lock().unwrap().iter().rev().filter(|e| e.entorno == entorno).take(limite).cloned().collect())
    }
    fn buscar_envios(&self, filtro: &factora_core::envio_aeat::FiltroEnvios) -> Result<factora_core::envio_aeat::PaginaEnvios, ErrorRepositorio> {
        let todos: Vec<_> = self
            .envios_aeat
            .lock()
            .unwrap()
            .iter()
            .rev()
            .filter(|e| e.entorno == filtro.entorno && filtro.estado.is_none_or(|f| f.coincide(e.estado)))
            .cloned()
            .collect();
        let total = todos.len();
        Ok(factora_core::envio_aeat::PaginaEnvios {
            total,
            envios: todos.into_iter().skip(filtro.desplazamiento).take(filtro.limite_efectivo()).collect(),
        })
    }
    fn situaciones(&self, entorno: factora_core::envio_aeat::EntornoAeat) -> Result<Vec<factora_core::envio_aeat::SituacionRegistro>, ErrorRepositorio> {
        Ok(self.situaciones_aeat.lock().unwrap().iter().filter(|s| s.entorno == entorno).cloned().collect())
    }
}

impl RepositorioCorreo for RepositoriosEnMemoria {
    fn configuracion_correo(&self) -> Result<Option<ConfiguracionCorreo>, ErrorRepositorio> {
        Ok(self.correo.lock().unwrap().clone())
    }
    fn guardar_configuracion_correo(&self, configuracion: &ConfiguracionCorreo) -> Result<(), ErrorRepositorio> {
        *self.correo.lock().unwrap() = Some(configuracion.clone());
        Ok(())
    }
    fn plantilla_correo(&self, tipo: TipoDocumento) -> Result<Option<PlantillaCorreo>, ErrorRepositorio> {
        Ok(self.plantillas_correo.lock().unwrap().iter().find(|(t, _)| *t == tipo).map(|(_, p)| p.clone()))
    }
    fn guardar_plantilla_correo(&self, tipo: TipoDocumento, plantilla: Option<&PlantillaCorreo>) -> Result<(), ErrorRepositorio> {
        let mut plantillas = self.plantillas_correo.lock().unwrap();
        plantillas.retain(|(t, _)| *t != tipo);
        plantillas.extend(plantilla.map(|p| (tipo, p.clone())));
        Ok(())
    }
    fn mensajes(&self, estado: Option<&EstadoMensaje>, texto: Option<&str>) -> Result<Vec<Mensaje>, ErrorRepositorio> {
        let mensajes = self.mensajes.lock().unwrap();
        Ok(mensajes
            .iter()
            .rev()
            .filter(|m| estado.is_none_or(|e| *e == m.estado) && texto.is_none_or(|t| m.datos.coincide(t)))
            .cloned()
            .collect())
    }
    fn mensaje(&self, id: i64) -> Result<Option<Mensaje>, ErrorRepositorio> {
        Ok(self.mensajes.lock().unwrap().iter().find(|m| m.id == id).cloned())
    }
    fn guardar_mensaje(&self, mensaje: &mut Mensaje) -> Result<(), ErrorRepositorio> {
        let mut mensajes = self.mensajes.lock().unwrap();
        if mensaje.id == 0 {
            mensaje.id = mensajes.len() as i64 + 1;
            mensajes.push(mensaje.clone());
        } else if let Some(m) = mensajes.iter_mut().find(|m| m.id == mensaje.id) {
            *m = mensaje.clone();
        }
        Ok(())
    }
    fn borrar_mensaje(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut mensajes = self.mensajes.lock().unwrap();
        let antes = mensajes.len();
        mensajes.retain(|m| m.id != id);
        Ok(mensajes.len() != antes)
    }
}

impl RepositorioBienes for RepositoriosEnMemoria {
    fn listar_bienes(&self) -> Result<Vec<Bien>, ErrorRepositorio> {
        Ok(self.bienes.lock().unwrap().clone())
    }
    fn obtener_bien(&self, id: i64) -> Result<Option<Bien>, ErrorRepositorio> {
        Ok(self.bienes.lock().unwrap().iter().find(|b| b.id == id).cloned())
    }
    fn insertar_bien(&self, datos: &DatosBien) -> Result<Bien, ErrorRepositorio> {
        let mut bienes = self.bienes.lock().unwrap();
        let bien = Bien { id: bienes.iter().map(|b| b.id).max().unwrap_or(0) + 1, datos: datos.clone() };
        bienes.push(bien.clone());
        Ok(bien)
    }
    fn actualizar_bien(&self, bien: &Bien) -> Result<(), ErrorRepositorio> {
        if let Some(b) = self.bienes.lock().unwrap().iter_mut().find(|b| b.id == bien.id) {
            *b = bien.clone();
        }
        Ok(())
    }
    fn borrar_bien(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut bienes = self.bienes.lock().unwrap();
        let antes = bienes.len();
        bienes.retain(|b| b.id != id);
        Ok(bienes.len() != antes)
    }
}

impl RepositorioFiscal for RepositoriosEnMemoria {
    fn liquidaciones(&self, ejercicio: Option<i32>) -> Result<Vec<Liquidacion>, ErrorRepositorio> {
        let lista = self.liquidaciones.lock().unwrap();
        Ok(lista.iter().filter(|l| ejercicio.is_none_or(|e| e == l.periodo.ejercicio)).cloned().collect())
    }
    fn guardar_liquidacion(&self, liquidacion: &Liquidacion) -> Result<(), ErrorRepositorio> {
        let mut lista = self.liquidaciones.lock().unwrap();
        lista.retain(|l| (l.modelo, l.periodo) != (liquidacion.modelo, liquidacion.periodo));
        lista.push(liquidacion.clone());
        Ok(())
    }
    fn borrar_liquidacion(&self, modelo: ModeloLiquidacion, periodo: PeriodoFiscal) -> Result<bool, ErrorRepositorio> {
        let mut lista = self.liquidaciones.lock().unwrap();
        let antes = lista.len();
        lista.retain(|l| (l.modelo, l.periodo) != (modelo, periodo));
        Ok(lista.len() != antes)
    }
    fn renumerar_documentos(&self, cambios: &[(i64, u32)]) -> Result<(), ErrorRepositorio> {
        let mut documentos = self.documentos.lock().unwrap();
        for (id, numero) in cambios {
            if let Some(d) = documentos.iter_mut().find(|d| d.id == *id) {
                d.numero = Some(*numero);
            }
        }
        Ok(())
    }
}

impl RepositorioBancos for RepositoriosEnMemoria {
    fn listar_cuentas(&self) -> Result<Vec<Cuenta>, ErrorRepositorio> {
        let mut cuentas = self.cuentas.lock().unwrap().clone();
        cuentas.sort_by(|a, b| a.datos.nombre.cmp(&b.datos.nombre));
        Ok(cuentas)
    }
    fn obtener_cuenta(&self, id: i64) -> Result<Option<Cuenta>, ErrorRepositorio> {
        Ok(self.cuentas.lock().unwrap().iter().find(|c| c.id == id).cloned())
    }
    fn cuenta_por_nombre(&self, nombre: &str) -> Result<Option<Cuenta>, ErrorRepositorio> {
        Ok(self.cuentas.lock().unwrap().iter().find(|c| c.datos.nombre.eq_ignore_ascii_case(nombre)).cloned())
    }
    fn insertar_cuenta(&self, datos: &DatosCuenta) -> Result<Cuenta, ErrorRepositorio> {
        let mut cuentas = self.cuentas.lock().unwrap();
        let cuenta = Cuenta { id: cuentas.iter().map(|c| c.id).max().unwrap_or(0) + 1, datos: datos.clone() };
        cuentas.push(cuenta.clone());
        Ok(cuenta)
    }
    fn actualizar_cuenta(&self, cuenta: &Cuenta) -> Result<(), ErrorRepositorio> {
        self.cuentas.lock().unwrap().iter_mut().filter(|c| c.id == cuenta.id).for_each(|c| *c = cuenta.clone());
        Ok(())
    }
    fn borrar_cuenta(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut cuentas = self.cuentas.lock().unwrap();
        let antes = cuentas.len();
        cuentas.retain(|c| c.id != id);
        self.apuntes.lock().unwrap().retain(|a| a.cuenta_id != id);
        Ok(cuentas.len() != antes)
    }
    fn apuntes(&self, cuenta_id: i64, desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> Result<Vec<Apunte>, ErrorRepositorio> {
        let mut apuntes: Vec<Apunte> = self
            .apuntes
            .lock()
            .unwrap()
            .iter()
            .filter(|a| a.cuenta_id == cuenta_id)
            .filter(|a| desde.is_none_or(|d| a.datos.fecha >= d) && hasta.is_none_or(|h| a.datos.fecha <= h))
            .cloned()
            .collect();
        apuntes.sort_by_key(|a| (a.datos.fecha, a.id));
        Ok(apuntes)
    }
    fn obtener_apunte(&self, id: i64) -> Result<Option<Apunte>, ErrorRepositorio> {
        Ok(self.apuntes.lock().unwrap().iter().find(|a| a.id == id).cloned())
    }
    fn insertar_apunte(&self, cuenta_id: i64, datos: &DatosApunte) -> Result<Apunte, ErrorRepositorio> {
        let mut apuntes = self.apuntes.lock().unwrap();
        let apunte = Apunte { id: apuntes.iter().map(|a| a.id).max().unwrap_or(0) + 1, cuenta_id, datos: datos.clone() };
        apuntes.push(apunte.clone());
        Ok(apunte)
    }
    fn actualizar_apunte(&self, apunte: &Apunte) -> Result<(), ErrorRepositorio> {
        self.apuntes.lock().unwrap().iter_mut().filter(|a| a.id == apunte.id).for_each(|a| *a = apunte.clone());
        Ok(())
    }
    fn borrar_apunte(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut apuntes = self.apuntes.lock().unwrap();
        let antes = apuntes.len();
        apuntes.retain(|a| a.id != id);
        Ok(apuntes.len() != antes)
    }
}

impl RepositorioConfiguracion for RepositoriosEnMemoria {
    fn obtener_configuracion(&self) -> Result<Option<Configuracion>, ErrorRepositorio> {
        Ok(self.configuracion.lock().unwrap().clone())
    }
    fn guardar_configuracion(&self, configuracion: &Configuracion) -> Result<(), ErrorRepositorio> {
        *self.configuracion.lock().unwrap() = Some(configuracion.clone());
        Ok(())
    }
}

impl RepositorioEjercicios for RepositoriosEnMemoria {
    fn ejercicios_cerrados(&self) -> Result<Vec<EjercicioCerrado>, ErrorRepositorio> {
        Ok(self.cerrados.lock().unwrap().clone())
    }
    fn cerrar_ejercicio(&self, cierre: &EjercicioCerrado) -> Result<(), ErrorRepositorio> {
        self.cerrados.lock().unwrap().push(cierre.clone());
        Ok(())
    }
    fn ejercicios_con_documentos(&self) -> Result<Vec<i32>, ErrorRepositorio> {
        Ok(self.documentos.lock().unwrap().iter().map(|d| d.ejercicio).collect())
    }
}

impl MantenimientoBase for RepositoriosEnMemoria {
    fn exportar_copia(&self, destino: Option<&Path>, datos: &DatosCopia) -> Result<InfoCopia, ErrorRepositorio> {
        self.copias.lock().unwrap().push((destino.map(Path::to_path_buf), datos.clone()));
        Ok(InfoCopia {
            ruta: destino.map_or_else(|| "copias/copia.factora".into(), |d| d.display().to_string()),
            tamano: 0,
            manifiesto: ManifiestoCopia {
                formato: "factora-copia".into(),
                version_formato: 1,
                version_aplicacion: String::new(),
                version_esquema: 0,
                creada: datos.creada,
                empresa: datos.empresa.clone(),
                ejercicio: datos.ejercicio,
                programada: datos.programada,
            },
        })
    }
    fn optimizar(&self) -> Result<InformeOptimizacion, ErrorRepositorio> {
        Ok(InformeOptimizacion { integra: true, mensajes: vec!["ok".into()], tamano_antes: 0, tamano_despues: 0, paginas_libres: 0 })
    }
}

impl crate::RepositorioRemesas for RepositoriosEnMemoria {
    fn listar_remesas(&self) -> Result<Vec<crate::Remesa>, ErrorRepositorio> {
        Ok(self.remesas.lock().unwrap().iter().rev().cloned().collect())
    }
    fn obtener_remesa(&self, id: i64) -> Result<Option<crate::Remesa>, ErrorRepositorio> {
        Ok(self.remesas.lock().unwrap().iter().find(|r| r.id == id).cloned())
    }
    fn insertar_remesa(&self, datos: &crate::DatosRemesa) -> Result<crate::Remesa, ErrorRepositorio> {
        let mut remesas = self.remesas.lock().unwrap();
        let remesa = crate::Remesa { id: remesas.len() as i64 + 1, datos: datos.clone(), deshecha: false };
        remesas.push(remesa.clone());
        Ok(remesa)
    }
    fn marcar_remesa_deshecha(&self, id: i64) -> Result<(), ErrorRepositorio> {
        self.remesas.lock().unwrap().iter_mut().filter(|r| r.id == id).for_each(|r| r.deshecha = true);
        Ok(())
    }
}

impl crate::RepositorioRecibosManuales for RepositoriosEnMemoria {
    fn listar_recibos_manuales(&self) -> Result<Vec<ReciboManual>, ErrorRepositorio> {
        Ok(self.recibos_manuales.lock().unwrap().clone())
    }
    fn obtener_recibo_manual(&self, id: i64) -> Result<Option<ReciboManual>, ErrorRepositorio> {
        Ok(self.recibos_manuales.lock().unwrap().iter().find(|r| r.id == id).cloned())
    }
    fn insertar_recibo_manual(&self, datos: &DatosReciboManual) -> Result<ReciboManual, ErrorRepositorio> {
        let mut lista = self.recibos_manuales.lock().unwrap();
        let id = lista.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        let recibo = ReciboManual { id, datos: datos.clone(), cobrado: false };
        lista.push(recibo.clone());
        Ok(recibo)
    }
    fn actualizar_recibo_manual(&self, recibo: &ReciboManual) -> Result<(), ErrorRepositorio> {
        self.recibos_manuales.lock().unwrap().iter_mut().filter(|r| r.id == recibo.id).for_each(|r| *r = recibo.clone());
        Ok(())
    }
    fn borrar_recibo_manual(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut lista = self.recibos_manuales.lock().unwrap();
        let antes = lista.len();
        lista.retain(|r| r.id != id);
        Ok(lista.len() < antes)
    }
}

impl crate::RepositorioDevoluciones for RepositoriosEnMemoria {
    fn listar_devoluciones(&self) -> Result<Vec<crate::Devolucion>, ErrorRepositorio> {
        Ok(self.devoluciones.lock().unwrap().iter().rev().cloned().collect())
    }
    fn insertar_devolucion(&self, datos: &crate::DatosDevolucion) -> Result<crate::Devolucion, ErrorRepositorio> {
        let mut lista = self.devoluciones.lock().unwrap();
        let id = lista.iter().map(|d| d.id).max().unwrap_or(0) + 1;
        let devolucion = crate::Devolucion { id, datos: datos.clone() };
        lista.push(devolucion.clone());
        Ok(devolucion)
    }
    fn borrar_devolucion(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut lista = self.devoluciones.lock().unwrap();
        let antes = lista.len();
        lista.retain(|d| d.id != id);
        Ok(lista.len() < antes)
    }
}

/// Repositorios en memoria de tallas, colores y lotes.
mod variantes {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use factora_core::trazabilidad::LoteDefinido;
    use factora_core::variantes::{ConfiguracionVariantes, VariantesArticulo};

    use super::RepositoriosEnMemoria;
    use crate::{ErrorRepositorio, RepositorioLotes, RepositorioVariantes};

    #[derive(Default)]
    pub struct VariantesEnMemoria {
        configuracion: Mutex<Option<ConfiguracionVariantes>>,
        articulos: Mutex<BTreeMap<i64, VariantesArticulo>>,
        trazables: Mutex<Vec<i64>>,
        lotes: Mutex<Vec<LoteDefinido>>,
    }

    impl RepositorioVariantes for RepositoriosEnMemoria {
        fn obtener_configuracion_variantes(&self) -> Result<Option<ConfiguracionVariantes>, ErrorRepositorio> {
            Ok(self.variantes.configuracion.lock().unwrap().clone())
        }
        fn guardar_configuracion_variantes(&self, configuracion: &ConfiguracionVariantes) -> Result<(), ErrorRepositorio> {
            *self.variantes.configuracion.lock().unwrap() = Some(configuracion.clone());
            Ok(())
        }
        fn variantes_articulo(&self, articulo_id: i64) -> Result<Option<VariantesArticulo>, ErrorRepositorio> {
            Ok(self.variantes.articulos.lock().unwrap().get(&articulo_id).cloned())
        }
        fn todas_variantes_articulos(&self) -> Result<Vec<(i64, VariantesArticulo)>, ErrorRepositorio> {
            Ok(self.variantes.articulos.lock().unwrap().iter().map(|(id, v)| (*id, v.clone())).collect())
        }
        fn guardar_variantes_articulo(&self, articulo_id: i64, variantes: &VariantesArticulo) -> Result<(), ErrorRepositorio> {
            self.variantes.articulos.lock().unwrap().insert(articulo_id, variantes.clone());
            Ok(())
        }
        fn borrar_variantes_articulo(&self, articulo_id: i64) -> Result<(), ErrorRepositorio> {
            self.variantes.articulos.lock().unwrap().remove(&articulo_id);
            Ok(())
        }
    }

    impl RepositorioLotes for RepositoriosEnMemoria {
        fn articulos_con_trazabilidad(&self) -> Result<Vec<i64>, ErrorRepositorio> {
            Ok(self.variantes.trazables.lock().unwrap().clone())
        }
        fn fijar_trazabilidad_articulo(&self, articulo_id: i64, activa: bool) -> Result<(), ErrorRepositorio> {
            let mut trazables = self.variantes.trazables.lock().unwrap();
            trazables.retain(|id| *id != articulo_id);
            if activa {
                trazables.push(articulo_id);
            }
            Ok(())
        }
        fn lotes_definidos(&self, articulo_id: Option<i64>) -> Result<Vec<LoteDefinido>, ErrorRepositorio> {
            let lotes = self.variantes.lotes.lock().unwrap();
            Ok(lotes.iter().filter(|l| articulo_id.is_none_or(|a| l.articulo_id == a)).cloned().collect())
        }
        fn guardar_lote(&self, lote: &LoteDefinido) -> Result<(), ErrorRepositorio> {
            let mut lotes = self.variantes.lotes.lock().unwrap();
            lotes.retain(|l| !(l.articulo_id == lote.articulo_id && l.lote == lote.lote));
            lotes.push(lote.clone());
            Ok(())
        }
        fn borrar_lote(&self, articulo_id: i64, lote: &str) -> Result<bool, ErrorRepositorio> {
            let mut lotes = self.variantes.lotes.lock().unwrap();
            let antes = lotes.len();
            lotes.retain(|l| !(l.articulo_id == articulo_id && l.lote == lote));
            Ok(lotes.len() != antes)
        }
    }
}
