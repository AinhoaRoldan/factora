//! Ejercicios archivados.
//!
//! **Diferencia intencionada** con «Suprimir un ejercicio» de FactuCont: las facturas emitidas
//! deben conservarse (4 años por la normativa tributaria, 6 por la mercantil) y Veri*factu exige
//! la integridad de los registros, así que Factora no borra nada: guarda una copia de seguridad
//! del ejercicio y lo **cierra**, de modo que ya no se pueden crear, modificar ni borrar
//! documentos con fecha de ese año.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EjercicioCerrado {
    pub ejercicio: i32,
    /// Día en que se archivó.
    pub fecha: NaiveDate,
    /// Fichero de la copia de seguridad hecha al archivarlo.
    pub copia: String,
}

/// Situación de los ejercicios de la empresa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EstadoEjercicios {
    /// Ejercicio en curso de la empresa (el que proponen los documentos nuevos).
    pub en_curso: i32,
    /// Años con algún documento, de más reciente a más antiguo.
    pub con_documentos: Vec<i32>,
    pub cerrados: Vec<EjercicioCerrado>,
}

impl EstadoEjercicios {
    pub fn cerrado(&self, ejercicio: i32) -> bool {
        self.cerrados.iter().any(|c| c.ejercicio == ejercicio)
    }
}
