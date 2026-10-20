//! Copias de seguridad, optimizar, borrar un rango de documentos y ejercicios.

use factora_app::{InfoCopia, InformeBorrado, InformeOptimizacion, OpcionesRestauracion, RangoDocumentos};
use factora_core::ejercicio::{EjercicioCerrado, EstadoEjercicios};
use factora_core::empresa::DatosEmpresa;
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use serde::{Deserialize, Serialize};

use super::Listado;
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DestinoCopia {
    /// Fichero `.factora` o directorio; vacío = carpeta `copias` junto a las empresas.
    #[serde(default)]
    pub destino: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DirectorioCopias {
    /// Vacío = carpeta `copias` junto a las empresas.
    #[serde(default)]
    pub directorio: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FicheroCopia {
    pub origen: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Restaurada {
    /// Empresa restaurada, que queda abierta.
    pub empresa: DatosEmpresa,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Archivado {
    /// Año a archivar (anterior al ejercicio en curso).
    pub ejercicio: i32,
    /// Dónde guardar la copia del ejercicio; vacío = carpeta `copias`.
    #[serde(default)]
    pub destino: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Ejercicio {
    pub ejercicio: i32,
}

#[tool_router(router = r_utilidades, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Hace una copia de seguridad (.factora) de la empresa abierta, en caliente.")]
    fn copias_hacer(&self, Parameters(p): Parameters<DestinoCopia>) -> Resultado<InfoCopia> {
        self.app()?.mantenimiento.hacer_copia(p.destino.as_deref()).map(Json).map_err(error)
    }

    #[tool(description = "Lista las copias de seguridad de un directorio, de la más reciente a la más antigua.")]
    fn copias_listar(&self, Parameters(p): Parameters<DirectorioCopias>) -> Resultado<Listado<InfoCopia>> {
        self.empresas.listar_copias(p.directorio.as_deref()).map(|c| Json(c.into())).map_err(error)
    }

    #[tool(description = "Lee el manifiesto de un fichero de copia (empresa, fecha, versión).")]
    fn copias_inspeccionar(&self, Parameters(p): Parameters<FicheroCopia>) -> Resultado<InfoCopia> {
        self.empresas.leer_copia(&p.origen).map(Json).map_err(error)
    }

    #[tool(description = "Restaura una copia como empresa nueva (codigo vacío) o sobre una existente \
        (codigo + sobrescribir: true, sus datos actuales se pierden). La empresa restaurada queda abierta.")]
    fn copias_restaurar(&self, Parameters(p): Parameters<OpcionesRestauracion>) -> Resultado<Restaurada> {
        let app = self.empresas.restaurar_copia(&p).map_err(error)?;
        let empresa = app.empresa.obtener().map_err(error)?;
        self.cambiar_empresa(app);
        Ok(Json(Restaurada { empresa }))
    }

    #[tool(description = "Optimiza la base de datos de la empresa abierta: comprueba la integridad, compacta \
        (VACUUM) y actualiza estadísticas (ANALYZE). Devuelve un informe.")]
    fn optimizar(&self) -> Resultado<InformeOptimizacion> {
        self.app()?.mantenimiento.optimizar().map(Json).map_err(error)
    }

    #[tool(description = "Borra un rango de documentos de un tipo y serie (por ejercicio, números y/o fechas). \
        Omite, informando del motivo, facturas o tiques emitidos, documentos convertidos y de ejercicios archivados. \
        Con simular: true solo informa.")]
    fn documentos_borrar_rango(&self, Parameters(p): Parameters<RangoDocumentos>) -> Resultado<InformeBorrado> {
        self.app()?.borrado.borrar(&p).map(Json).map_err(error)
    }

    #[tool(description = "Ejercicio en curso, años con documentos y ejercicios archivados.")]
    fn ejercicios_listar(&self) -> Resultado<EstadoEjercicios> {
        self.app()?.ejercicios.estado().map(Json).map_err(error)
    }

    #[tool(description = "Archiva un ejercicio anterior al en curso: hace una copia de seguridad y lo cierra \
        (no se podrán crear, modificar ni borrar documentos con fecha de ese año; nada se borra).")]
    fn ejercicios_archivar(&self, Parameters(p): Parameters<Archivado>) -> Resultado<EjercicioCerrado> {
        self.app()?.ejercicios.archivar(p.ejercicio, p.destino.as_deref()).map(Json).map_err(error)
    }

    #[tool(description = "Cambia el ejercicio en curso de la empresa abierta.")]
    fn ejercicios_cambiar_en_curso(&self, Parameters(p): Parameters<Ejercicio>) -> Resultado<DatosEmpresa> {
        self.app()?.ejercicios.cambiar_en_curso(p.ejercicio).map(Json).map_err(error)
    }
}
