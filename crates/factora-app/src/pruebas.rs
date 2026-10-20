//! Dobles de prueba: implementación en memoria de todos los puertos de persistencia.
//! Cada módulo nuevo añade aquí su repositorio para que los casos de uso se prueben sin SQLite.

use std::sync::Mutex;

use factora_core::cliente::{Cliente, DatosCliente};
use factora_core::documento::{Documento, FiltroDocumentos, ResumenDocumento, TipoDocumento};
use factora_core::empresa::DatosEmpresa;

use factora_core::fiscal::bienes::{Bien, DatosBien};
use factora_core::fiscal::liquidacion::{Liquidacion, ModeloLiquidacion};
use factora_core::fiscal::periodo::PeriodoFiscal;

use crate::{ErrorRepositorio, RepositorioBienes, RepositorioClientes, RepositorioDocumentos, RepositorioEmpresa, RepositorioFiscal};

#[derive(Default)]
pub struct RepositoriosEnMemoria {
    empresa: Mutex<Option<DatosEmpresa>>,
    clientes: Mutex<Vec<Cliente>>,
    documentos: Mutex<Vec<Documento>>,
    bienes: Mutex<Vec<Bien>>,
    liquidaciones: Mutex<Vec<Liquidacion>>,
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
        Ok(self.documentos(filtro)?.iter().map(ResumenDocumento::from).collect())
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
    fn borrar_documento(&self, id: i64) -> Result<bool, ErrorRepositorio> {
        let mut documentos = self.documentos.lock().unwrap();
        let antes = documentos.len();
        documentos.retain(|d| d.id != id);
        documentos.iter_mut().filter(|d| d.destino == Some(id)).for_each(|d| d.destino = None);
        Ok(documentos.len() != antes)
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
