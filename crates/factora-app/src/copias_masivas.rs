//! Copia de seguridad de todas las empresas de una vez y copias automáticas programadas.
//!
//! La copia de cada empresa es la de siempre ([`crate::ServicioMantenimiento`]): en caliente, un
//! fichero nuevo en la carpeta de copias. **Nunca se pisa una copia existente** (el adaptador da
//! otro nombre si coincide) y solo se poda, según cuántas se quiera conservar, las copias hechas
//! por la programación: ni las manuales ni las de archivar un ejercicio.
//!
//! Los ajustes de la programación son globales: viven junto a las empresas (no dentro de una).

use std::path::Path;

use chrono::NaiveDateTime;
use factora_core::copias_programadas::{AjustesCopias, CopiaPodable, a_podar};
use factora_core::empresa::ResumenEmpresa;
use serde::{Deserialize, Serialize};

use crate::copias::InfoCopia;
use crate::error::{ErrorApp, ErrorRepositorio};
use crate::multiempresa::{Progreso, texto_error};
use crate::GestorEmpresas;

/// Puerto: ajustes globales de la aplicación (no pertenecen a ninguna empresa).
pub trait RepositorioAjustes: Send + Sync {
    /// Los guardados, o los de por omisión si nunca se guardaron.
    fn ajustes_copias(&self) -> Result<AjustesCopias, ErrorRepositorio>;
    fn guardar_ajustes_copias(&self, ajustes: &AjustesCopias) -> Result<(), ErrorRepositorio>;
}

/// Resultado de la copia de una empresa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoCopiaEmpresa {
    pub empresa: ResumenEmpresa,
    /// La copia hecha; vacío si falló.
    pub copia: Option<InfoCopia>,
    /// Por qué falló.
    pub error: Option<String>,
}

/// Resultado de copiar todas las empresas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeCopiaMasiva {
    /// La hizo la programación (y por tanto se poda) y no una persona.
    pub programada: bool,
    pub empresas: Vec<ResultadoCopiaEmpresa>,
    pub correctas: usize,
    pub fallidas: usize,
    /// Copias programadas antiguas borradas para no pasar de las que se conservan.
    pub podadas: Vec<String>,
    /// Copias antiguas que se quisieron borrar y no se pudo.
    pub errores_poda: Vec<String>,
}

impl GestorEmpresas {
    fn ajustes_globales(&self) -> Result<&dyn RepositorioAjustes, ErrorApp> {
        self.almacen
            .ajustes()
            .ok_or_else(|| ErrorApp::NoPermitido { mensaje: "este almacén de empresas no guarda ajustes globales".into() })
    }

    /// Hace una copia de seguridad de cada empresa (todas, o las indicadas) en la carpeta de
    /// copias, con progreso. Una empresa que falla no detiene a las demás.
    pub fn copiar_todas(&self, codigos: Option<&[String]>, progreso: Progreso<'_>) -> Result<InformeCopiaMasiva, ErrorApp> {
        self.copiar_empresas(self.elegir(codigos)?, false, progreso)
    }

    fn copiar_empresas(&self, empresas: Vec<ResumenEmpresa>, programada: bool, progreso: Progreso<'_>) -> Result<InformeCopiaMasiva, ErrorApp> {
        let resultados = self.recorrer(empresas, progreso, |_, app| {
            if programada { app.mantenimiento.hacer_copia_programada() } else { app.mantenimiento.hacer_copia(None) }
        });
        let empresas: Vec<ResultadoCopiaEmpresa> = resultados
            .into_iter()
            .map(|(empresa, r)| match r {
                Ok(copia) => ResultadoCopiaEmpresa { empresa, copia: Some(copia), error: None },
                Err(e) => ResultadoCopiaEmpresa { empresa, copia: None, error: Some(texto_error(&e)) },
            })
            .collect();
        let correctas = empresas.iter().filter(|e| e.copia.is_some()).count();
        Ok(InformeCopiaMasiva { programada, fallidas: empresas.len() - correctas, correctas, empresas, podadas: vec![], errores_poda: vec![] })
    }

    pub fn ajustes_copias(&self) -> Result<AjustesCopias, ErrorApp> {
        Ok(self.ajustes_globales()?.ajustes_copias()?)
    }

    /// Guarda la programación. La fecha y el resultado de la última vez no se tocan desde fuera.
    pub fn guardar_ajustes_copias(&self, nuevos: AjustesCopias) -> Result<AjustesCopias, ErrorApp> {
        let repositorio = self.ajustes_globales()?;
        let actuales = repositorio.ajustes_copias().unwrap_or_default();
        let guardados = AjustesCopias {
            ultima: actuales.ultima,
            ultima_correctas: actuales.ultima_correctas,
            ultima_fallidas: actuales.ultima_fallidas,
            ..nuevos
        }
        .validar()?;
        repositorio.guardar_ajustes_copias(&guardados)?;
        Ok(guardados)
    }

    /// Hace la copia programada si toca (o siempre, con `forzar`), anota cuándo y cómo salió y
    /// poda las programadas antiguas. `None` si no tocaba. Lo llama un hilo del escritorio cada
    /// pocos minutos: es barato cuando no toca (lee un fichero pequeño).
    pub fn ejecutar_copia_programada(
        &self,
        ahora: NaiveDateTime,
        forzar: bool,
        progreso: Progreso<'_>,
    ) -> Result<Option<InformeCopiaMasiva>, ErrorApp> {
        let repositorio = self.ajustes_globales()?;
        let ajustes = repositorio.ajustes_copias()?;
        if !forzar && !ajustes.toca(ahora) {
            return Ok(None);
        }
        let mut informe = self.copiar_empresas(self.listar()?, true, progreso)?;
        // Se anota aunque algo fallara: si no, se reintentaría cada pocos minutos sin parar.
        repositorio.guardar_ajustes_copias(&AjustesCopias {
            ultima: Some(ahora),
            ultima_correctas: u32::try_from(informe.correctas).unwrap_or(u32::MAX),
            ultima_fallidas: u32::try_from(informe.fallidas).unwrap_or(u32::MAX),
            ..ajustes.clone()
        })?;
        (informe.podadas, informe.errores_poda) = self.podar_programadas(ajustes.conservar)?;
        Ok(Some(informe))
    }

    /// Borra las copias programadas que sobran (de cada empresa se conservan las más recientes).
    /// Devuelve las borradas y los fallos.
    fn podar_programadas(&self, conservar: u32) -> Result<(Vec<String>, Vec<String>), ErrorApp> {
        let archivo = self.archivo_copias()?;
        let copias: Vec<CopiaPodable> = archivo
            .listar_copias(None)?
            .into_iter()
            .map(|c| CopiaPodable {
                ruta: c.ruta,
                empresa: c.manifiesto.empresa.codigo,
                creada: c.manifiesto.creada,
                programada: c.manifiesto.programada,
            })
            .collect();
        let (mut borradas, mut errores) = (Vec::new(), Vec::new());
        for ruta in a_podar(&copias, conservar) {
            match archivo.borrar_copia_programada(Path::new(&ruta)) {
                Ok(()) => borradas.push(ruta),
                Err(e) => errores.push(e.0),
            }
        }
        Ok((borradas, errores))
    }
}
