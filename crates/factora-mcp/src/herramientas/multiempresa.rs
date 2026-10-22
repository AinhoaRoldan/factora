//! Operaciones sobre varias empresas a la vez (gestoría): copias de todas, copias programadas,
//! alta de empresas desde un CSV, impuestos pendientes, cierre de ejercicio y copia de
//! configuración. Ninguna cambia la empresa abierta: cada una abre las suyas bajo demanda.

use factora_app::{
    InformeCierre, InformeCopiaConfiguracion, InformeCopiaMasiva, InformeEmpresasCsv, InformeImpuestos, OpcionesEmpresasCsv,
    SolicitudCierre, SolicitudCopiaConfiguracion, SolicitudImpuestos, VistaPreviaEmpresasCsv, sin_progreso,
};
use factora_core::copias_programadas::AjustesCopias;
use factora_core::importacion_csv::CampoCsv;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct EmpresasElegidas {
    /// Códigos de las empresas; vacío o ausente = todas.
    #[serde(default)]
    pub empresas: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EjecutarProgramada {
    /// Hacer la copia aunque todavía no toque según la programación (y aunque esté desactivada).
    #[serde(default)]
    pub forzar: bool,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct EjecucionProgramada {
    /// `false` si no tocaba hacerla.
    pub ejecutada: bool,
    pub informe: Option<InformeCopiaMasiva>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FicheroCsvEmpresas {
    /// Ruta del fichero CSV (la primera fila es la cabecera con los nombres de las columnas).
    #[serde(default)]
    pub ruta: Option<String>,
    /// O el contenido del CSV como texto, en lugar de la ruta.
    #[serde(default)]
    pub contenido: Option<String>,
    #[serde(flatten)]
    pub opciones: OpcionesEmpresasCsv,
}

impl FicheroCsvEmpresas {
    fn bytes(&self) -> Result<Vec<u8>, String> {
        let falta = |mensaje: String| {
            error(factora_app::ErrorApp::Validacion { errores: vec![factora_core::validacion::ErrorCampo { campo: "ruta", mensaje }] })
        };
        match (&self.ruta, &self.contenido) {
            (_, Some(texto)) => Ok(texto.as_bytes().to_vec()),
            (Some(ruta), None) => std::fs::read(ruta.trim()).map_err(|e| falta(format!("no se puede leer {ruta}: {e}"))),
            (None, None) => Err(falta("indica la ruta del fichero CSV o su contenido".into())),
        }
    }
}

#[tool_router(router = r_multiempresa, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Hace una copia de seguridad de TODAS las empresas (o de las indicadas) en la carpeta de \
        copias, una a una y en caliente, sin pisar ninguna copia existente. Devuelve el resultado de cada empresa: \
        un fallo en una no detiene a las demás.")]
    fn copias_todas_hacer(&self, Parameters(p): Parameters<EmpresasElegidas>) -> Resultado<InformeCopiaMasiva> {
        self.empresas.copiar_todas(p.empresas.as_deref(), &sin_progreso).map(Json).map_err(error)
    }

    #[tool(description = "Ajustes de las copias automáticas programadas (globales, no de una empresa): activadas, \
        frecuencia (diaria o semanal), hora mínima, cuántas copias programadas se conservan de cada empresa y cómo \
        salió la última vez.")]
    fn copias_programadas_obtener(&self) -> Resultado<AjustesCopias> {
        self.empresas.ajustes_copias().map(Json).map_err(error)
    }

    #[tool(description = "Guarda los ajustes de las copias programadas: activadas, frecuencia (diaria|semanal), \
        hora (0-23, no se hace antes), conservar (1-365 copias programadas por empresa; solo se poda de entre las \
        programadas, nunca las manuales ni las de archivar un ejercicio).")]
    fn copias_programadas_guardar(&self, Parameters(p): Parameters<AjustesCopias>) -> Resultado<AjustesCopias> {
        self.empresas.guardar_ajustes_copias(p).map(Json).map_err(error)
    }

    #[tool(description = "Hace ahora la copia programada de todas las empresas si toca según los ajustes (o siempre \
        con forzar: true), anota cuándo y poda las programadas antiguas. Es lo que hace sola la aplicación de \
        escritorio cada pocos minutos.")]
    fn copias_programadas_ejecutar(&self, Parameters(p): Parameters<EjecutarProgramada>) -> Resultado<EjecucionProgramada> {
        let ahora = chrono::Local::now().naive_local();
        let informe = self.empresas.ejecutar_copia_programada(ahora, p.forzar, &sin_progreso).map_err(error)?;
        Ok(Json(EjecucionProgramada { ejecutada: informe.is_some(), informe }))
    }

    #[tool(description = "Campos de empresa a los que puede ir una columna de un CSV de empresas.")]
    fn empresas_csv_campos(&self) -> Resultado<Vec<CampoCsv>> {
        Ok(Json(self.empresas.campos_csv_empresas()))
    }

    #[tool(description = "Analiza un CSV de empresas SIN crear nada: columnas reconocidas (nombre y NIF obligatorios; \
        código, nombre fiscal, dirección, CP, población, provincia, teléfono, correo, IBAN, ejercicio…), y qué se \
        haría con cada fila: nueva, duplicada (el NIF ya existe o se repite en el fichero) o rechazada con el motivo. \
        Opciones: separador, codificacion (utf8|windows1252), columnas (campo de cada columna en orden) y ejercicio \
        (el de las empresas sin columna de ejercicio; por omisión el año actual).")]
    fn empresas_csv_analizar(&self, Parameters(p): Parameters<FicheroCsvEmpresas>) -> Resultado<VistaPreviaEmpresasCsv> {
        let bytes = p.bytes()?;
        self.empresas.analizar_csv_empresas(&bytes, &p.opciones).map(Json).map_err(error)
    }

    #[tool(description = "Crea las empresas nuevas de un CSV (mismas opciones que empresas_csv_analizar). Las \
        duplicadas y rechazadas no se crean y salen en el informe. Ninguna queda abierta.")]
    fn empresas_csv_importar(&self, Parameters(p): Parameters<FicheroCsvEmpresas>) -> Resultado<InformeEmpresasCsv> {
        let bytes = p.bytes()?;
        self.empresas.importar_csv_empresas(&bytes, &p.opciones, &sin_progreso).map(Json).map_err(error)
    }

    #[tool(description = "Impuestos pendientes de todas las empresas (o de las indicadas) en un trimestre: IVA (303: \
        a ingresar, a compensar, a devolver), pago fraccionado del IRPF (130) y retenciones (111 y 115), y si el 303 y \
        el 130 ya están guardados. Solo consulta: no guarda nada. Parámetros: ejercicio, periodo (1T|2T|3T|4T) y empresas.")]
    fn impuestos_pendientes(&self, Parameters(p): Parameters<SolicitudImpuestos>) -> Resultado<InformeImpuestos> {
        self.empresas.impuestos_pendientes(&p, &sin_progreso).map(Json).map_err(error)
    }

    #[tool(description = "Archiva (cierra) un ejercicio en las empresas indicadas: hace antes una copia de seguridad de \
        cada una y no borra nada. SIN confirmar: true solo simula y no cambia nada. Con avanzar_en_curso: true, si el \
        ejercicio es el que está en curso, pasa antes el ejercicio en curso al siguiente. Devuelve un informe por empresa.")]
    fn ejercicios_cerrar_empresas(&self, Parameters(p): Parameters<SolicitudCierre>) -> Resultado<InformeCierre> {
        self.empresas.cerrar_ejercicio_en(&p, &sin_progreso).map(Json).map_err(error)
    }

    #[tool(description = "Copia la configuración de una empresa (origen) a otras (destinos): tipos_iva, epigrafes, \
        formas_pago, familias, rutas, conceptos_bancarios (solo se añade lo que falta; lo existente no se pisa), \
        funcionamiento y textos (se igualan). actualizar_formas_pago cambia también las formas de pago que ya existen \
        con el mismo nombre. SIN confirmar: true solo simula. Devuelve los cambios por empresa.")]
    fn configuracion_copiar(&self, Parameters(p): Parameters<SolicitudCopiaConfiguracion>) -> Resultado<InformeCopiaConfiguracion> {
        self.empresas.copiar_configuracion(&p, &sin_progreso).map(Json).map_err(error)
    }
}
