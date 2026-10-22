//! Piezas comunes de las operaciones que recorren varias empresas (gestoría): progreso y elección
//! de las empresas a las que se aplican.
//!
//! Cada operación abre cada empresa **bajo demanda** (`GestorEmpresas::abrir`, unos milisegundos)
//! y la suelta al terminar: no hay 200 bases abiertas a la vez. Un fallo en una empresa no detiene
//! a las demás; queda anotado en el resultado de esa empresa.

use factora_core::empresa::ResumenEmpresa;
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::{Aplicacion, GestorEmpresas};

/// Cuánto va una operación: se notifica antes de empezar cada empresa y al terminar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct Avance {
    /// Empresas ya procesadas.
    pub hecho: usize,
    pub total: usize,
    /// «00001 · Nombre» de la empresa que se va a procesar; vacío al terminar.
    pub empresa: String,
}

/// Quien quiera enterarse del avance (la interfaz emite un evento, el MCP no lo usa).
pub type Progreso<'a> = &'a dyn Fn(&Avance);

/// Progreso que no avisa a nadie.
pub fn sin_progreso(_: &Avance) {}

impl GestorEmpresas {
    /// Las empresas indicadas (en el orden del almacén) o todas si `codigos` es `None`. Un código
    /// que no existe es un error: es mejor avisar que aplicar la operación a medias.
    pub fn elegir(&self, codigos: Option<&[String]>) -> Result<Vec<ResumenEmpresa>, ErrorApp> {
        let todas = self.listar()?;
        let Some(codigos) = codigos else { return Ok(todas) };
        if let Some(falta) = codigos.iter().find(|c| !todas.iter().any(|e| &e.codigo == *c)) {
            return Err(ErrorApp::NoEncontrado { entidad: "empresa", id: falta.parse().unwrap_or_default() });
        }
        Ok(todas.into_iter().filter(|e| codigos.contains(&e.codigo)).collect())
    }

    /// Recorre las empresas con progreso, abriendo cada una; el resultado de `trabajo` (o el error
    /// de abrirla) se devuelve junto a la empresa, en el mismo orden.
    pub(crate) fn recorrer<T>(
        &self,
        empresas: Vec<ResumenEmpresa>,
        progreso: Progreso<'_>,
        mut trabajo: impl FnMut(&ResumenEmpresa, &Aplicacion) -> Result<T, ErrorApp>,
    ) -> Vec<(ResumenEmpresa, Result<T, ErrorApp>)> {
        let total = empresas.len();
        let mut resultados = Vec::with_capacity(total);
        for (hecho, empresa) in empresas.into_iter().enumerate() {
            progreso(&Avance { hecho, total, empresa: format!("{} · {}", empresa.codigo, empresa.nombre) });
            let resultado = self.abrir(&empresa.codigo).and_then(|app| trabajo(&empresa, &app));
            resultados.push((empresa, resultado));
        }
        progreso(&Avance { hecho: total, total, empresa: String::new() });
        resultados
    }
}

/// Mensaje legible de un error para los informes por empresa.
pub(crate) fn texto_error(e: &ErrorApp) -> String {
    match e {
        ErrorApp::Validacion { errores } => {
            errores.iter().map(|c| format!("{}: {}", c.campo, c.mensaje)).collect::<Vec<_>>().join("; ")
        }
        otro => otro.to_string(),
    }
}
