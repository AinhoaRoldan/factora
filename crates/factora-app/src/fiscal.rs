//! Casos de uso de Contabilidad: libros registro, modelos 303/130/111/115/347/390/180/190,
//! liquidaciones guardadas, exportación CSV, ficheros de presentación de los modelos anuales,
//! versiones imprimibles (PDF) de libros y modelos y reordenación de gastos.

use std::collections::HashSet;
use std::sync::Arc;

use chrono::NaiveDate;
use factora_core::dinero::redondear;
use factora_core::documento::{Documento, Estado, FiltroDocumentos, TipoDocumento};
use factora_core::empresa::DatosEmpresa;
use factora_core::fiscal::bienes::{Bien, LibroBienes};
use factora_core::fiscal::autoliquidaciones::{fichero_111, fichero_115, fichero_130, fichero_303};
use factora_core::fiscal::epigrafes::ClasificadorEpigrafes;
use factora_core::fiscal::fichero390::fichero_390;
use factora_core::fiscal::impresos;
use factora_core::fiscal::presentacion::{FicheroAeat, OpcionesPresentacion, fichero_347, fichero_retenciones};
use factora_core::fiscal::irpf::{EntradaIrpf, Modelo130, OpcionesIrpf, calcular_130};
use factora_core::fiscal::iva::{EntradaIva, IvaBien, Modelo303, Modelo390, OpcionesIva, ResumenTrimestre, calcular_303};
use factora_core::fiscal::libros::{LibroRegistro, libro_contable};
use factora_core::fiscal::liquidacion::{Liquidacion, ModeloLiquidacion};
use factora_core::fiscal::periodo::{Periodo, PeriodoFiscal};
use factora_core::fiscal::registro::{Apunte, Libro};
use factora_core::fiscal::reordenar::{CambioNumero, reordenar};
use factora_core::fiscal::retenciones::{Modelo111, Modelo115, ResumenAnualRetenciones};
use factora_core::fiscal::terceros::{CriterioTerceros, Modelo347, OperacionesTercero, terceros_que_superan};
use factora_core::informes::Informe;
use factora_core::nif::{self, TipoNif};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reloj::Reloj;
use crate::{RepositorioBienes, RepositorioDocumentos, RepositorioEmpresa};

/// Puerto de persistencia propio de la contabilidad fiscal.
pub trait RepositorioFiscal: Send + Sync {
    /// Liquidaciones guardadas de un ejercicio (todas si `None`).
    fn liquidaciones(&self, ejercicio: Option<i32>) -> Result<Vec<Liquidacion>, ErrorRepositorio>;
    /// Guarda (o sustituye) la liquidación de un modelo y periodo.
    fn guardar_liquidacion(&self, liquidacion: &Liquidacion) -> Result<(), ErrorRepositorio>;
    fn borrar_liquidacion(&self, modelo: ModeloLiquidacion, periodo: PeriodoFiscal) -> Result<bool, ErrorRepositorio>;
    /// Cambia el número de varios documentos en una transacción (sin chocar con la unicidad).
    fn renumerar_documentos(&self, cambios: &[(i64, u32)]) -> Result<(), ErrorRepositorio>;
}

/// Ficheros CSV exportables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Exportacion {
    /// Libro registro de facturas emitidas (una fila por tipo de IVA).
    LibroEmitidas,
    /// Libro registro de facturas recibidas.
    LibroRecibidas,
    /// Libro de bienes de inversión del ejercicio.
    LibroBienes,
    /// Libro para el contable de emitidas (una fila por documento, columnas por %).
    ContableEmitidas,
    /// Libro para el contable de recibidas.
    ContableRecibidas,
}

impl Exportacion {
    /// Nombre de fichero propuesto.
    pub fn nombre_fichero(self, periodo: PeriodoFiscal) -> String {
        let base = match self {
            Self::LibroEmitidas => "libro-emitidas",
            Self::LibroRecibidas => "libro-recibidas",
            Self::LibroBienes => "libro-bienes-inversion",
            Self::ContableEmitidas => "contable-emitidas",
            Self::ContableRecibidas => "contable-recibidas",
        };
        match (self, periodo.periodo) {
            (Self::LibroBienes, _) | (_, Periodo::Anual) => format!("{base}-{}.csv", periodo.ejercicio),
            (_, p) => format!("{base}-{}-{}.csv", periodo.ejercicio, p.codigo()),
        }
    }
}

/// Fichero generado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FicheroExportado {
    pub nombre: String,
    pub contenido: String,
    pub filas: usize,
}

/// Libros y modelos imprimibles (PDF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum Impreso {
    LibroEmitidas,
    LibroRecibidas,
    /// Libro de bienes de inversión (siempre del ejercicio entero).
    LibroBienes,
    #[serde(rename = "modelo_303")]
    Modelo303,
    /// Solo trimestral.
    #[serde(rename = "modelo_130")]
    Modelo130,
    #[serde(rename = "modelo_111")]
    Modelo111,
    #[serde(rename = "modelo_115")]
    Modelo115,
    /// Los modelos anuales usan el ejercicio del periodo.
    #[serde(rename = "modelo_390")]
    Modelo390,
    #[serde(rename = "modelo_180")]
    Modelo180,
    #[serde(rename = "modelo_190")]
    Modelo190,
    #[serde(rename = "modelo_347")]
    Modelo347,
}

impl Impreso {
    pub fn anual(self) -> bool {
        matches!(self, Self::LibroBienes | Self::Modelo390 | Self::Modelo180 | Self::Modelo190 | Self::Modelo347)
    }

    /// Nombre de fichero propuesto.
    pub fn nombre_fichero(self, periodo: PeriodoFiscal) -> String {
        let base = match self {
            Self::LibroEmitidas => "libro-emitidas",
            Self::LibroRecibidas => "libro-recibidas",
            Self::LibroBienes => "libro-bienes-inversion",
            Self::Modelo303 => "modelo-303",
            Self::Modelo130 => "modelo-130",
            Self::Modelo111 => "modelo-111",
            Self::Modelo115 => "modelo-115",
            Self::Modelo390 => "modelo-390",
            Self::Modelo180 => "modelo-180",
            Self::Modelo190 => "modelo-190",
            Self::Modelo347 => "modelo-347",
        };
        if self.anual() || periodo.periodo == Periodo::Anual {
            format!("{base}-{}.pdf", periodo.ejercicio)
        } else {
            format!("{base}-{}-{}.pdf", periodo.ejercicio, periodo.periodo.codigo())
        }
    }
}

/// Modelos con fichero de presentación de la AEAT: los trimestrales (303, 130, 111, 115) y los
/// resúmenes anuales (390, 347, 190, 180).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum ModeloFichero {
    #[serde(rename = "modelo_303")]
    Modelo303,
    #[serde(rename = "modelo_130")]
    Modelo130,
    #[serde(rename = "modelo_111")]
    Modelo111,
    #[serde(rename = "modelo_115")]
    Modelo115,
    #[serde(rename = "modelo_347")]
    Modelo347,
    #[serde(rename = "modelo_180")]
    Modelo180,
    #[serde(rename = "modelo_190")]
    Modelo190,
    #[serde(rename = "modelo_390")]
    Modelo390,
}

impl ModeloFichero {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Modelo303 => "303",
            Self::Modelo130 => "130",
            Self::Modelo111 => "111",
            Self::Modelo115 => "115",
            Self::Modelo347 => "347",
            Self::Modelo180 => "180",
            Self::Modelo190 => "190",
            Self::Modelo390 => "390",
        }
    }

    /// Resumen anual (usa el ejercicio del periodo); los demás son trimestrales.
    pub fn anual(self) -> bool {
        matches!(self, Self::Modelo347 | Self::Modelo180 | Self::Modelo190 | Self::Modelo390)
    }

    /// Nombre de fichero propuesto (el mismo que pone el generador).
    pub fn nombre_fichero(self, periodo: PeriodoFiscal) -> String {
        if self.anual() {
            format!("modelo-{}-{}.txt", self.codigo(), periodo.ejercicio)
        } else {
            format!("modelo-{}-{}-{}.txt", self.codigo(), periodo.ejercicio, periodo.periodo.codigo())
        }
    }
}

#[derive(Clone)]
pub struct ServicioFiscal {
    documentos: Arc<dyn RepositorioDocumentos>,
    empresa: Arc<dyn RepositorioEmpresa>,
    bienes: Arc<dyn RepositorioBienes>,
    fiscal: Arc<dyn RepositorioFiscal>,
    clasificador: Arc<dyn ClasificadorEpigrafes>,
    reloj: Arc<dyn Reloj>,
}

impl ServicioFiscal {
    pub fn new(
        documentos: Arc<dyn RepositorioDocumentos>,
        empresa: Arc<dyn RepositorioEmpresa>,
        bienes: Arc<dyn RepositorioBienes>,
        fiscal: Arc<dyn RepositorioFiscal>,
        clasificador: Arc<dyn ClasificadorEpigrafes>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { documentos, empresa, bienes, fiscal, clasificador, reloj }
    }

    // ----- Libros -----

    pub fn libro(&self, libro: Libro, periodo: PeriodoFiscal) -> Result<LibroRegistro, ErrorApp> {
        Ok(LibroRegistro::new(libro, periodo, self.apuntes(libro, periodo.desde(), periodo.hasta())?))
    }

    pub fn exportar(&self, exportacion: Exportacion, periodo: PeriodoFiscal) -> Result<FicheroExportado, ErrorApp> {
        let csv = match exportacion {
            Exportacion::LibroEmitidas => self.libro(Libro::Emitidas, periodo)?.csv(&[]),
            Exportacion::LibroRecibidas => self.libro(Libro::Recibidas, periodo)?.csv(&self.empresa()?.epigrafes_gasto),
            Exportacion::LibroBienes => LibroBienes::new(periodo.ejercicio, &self.bienes.listar_bienes()?, false).csv(),
            Exportacion::ContableEmitidas => libro_contable(&self.apuntes(Libro::Emitidas, periodo.desde(), periodo.hasta())?),
            Exportacion::ContableRecibidas => libro_contable(&self.apuntes(Libro::Recibidas, periodo.desde(), periodo.hasta())?),
        };
        Ok(FicheroExportado { nombre: exportacion.nombre_fichero(periodo), filas: csv.filas.len(), contenido: csv.a_texto() })
    }

    // ----- Modelo 303 y 390 -----

    pub fn modelo_303(&self, periodo: PeriodoFiscal, opciones: &OpcionesIva) -> Result<Modelo303, ErrorApp> {
        let pendiente = self.pendiente_303(periodo)?;
        let mut m = self.calcular_303(periodo, pendiente, opciones)?;
        if self.empresa()?.recargo_equivalencia {
            m.avisos.push("La empresa está en recargo de equivalencia: no presenta el modelo 303.".into());
        }
        Ok(m)
    }

    pub fn guardar_303(&self, periodo: PeriodoFiscal, opciones: &OpcionesIva) -> Result<Liquidacion, ErrorApp> {
        trimestral(periodo)?;
        let m = self.modelo_303(periodo, opciones)?;
        self.guardar(ModeloLiquidacion::Iva303, periodo, m.resultado, m.a_compensar)
    }

    pub fn modelo_390(&self, ejercicio: i32) -> Result<Modelo390, ErrorApp> {
        let anual = PeriodoFiscal::anual(ejercicio);
        let resumen = self.calcular_303(anual, self.pendiente_303(anual)?, &OpcionesIva::default())?;
        let guardadas = self.fiscal.liquidaciones(Some(ejercicio))?;
        let trimestres = Periodo::TRIMESTRES
            .into_iter()
            .map(|t| {
                let periodo = PeriodoFiscal::new(ejercicio, t);
                let m = self.modelo_303(periodo, &OpcionesIva::default())?;
                let guardada = guardadas.iter().find(|l| l.modelo == ModeloLiquidacion::Iva303 && l.periodo == periodo);
                Ok(ResumenTrimestre {
                    periodo,
                    total_devengado: m.total_devengado,
                    total_deducir: m.total_deducir,
                    resultado: guardada.map_or(m.resultado, |l| l.resultado),
                    guardado: guardada.is_some(),
                })
            })
            .collect::<Result<Vec<_>, ErrorApp>>()?;
        Ok(Modelo390::new(resumen, trimestres))
    }

    fn calcular_303(&self, periodo: PeriodoFiscal, pendiente: Decimal, opciones: &OpcionesIva) -> Result<Modelo303, ErrorApp> {
        let emitidas = self.apuntes(Libro::Emitidas, periodo.desde(), periodo.hasta())?;
        let recibidas = self.apuntes(Libro::Recibidas, periodo.desde(), periodo.hasta())?;
        let bienes = self.bienes.listar_bienes()?;
        let iva_bienes: Vec<IvaBien> = bienes
            .iter()
            .filter(|b| b.datos.gasto_id.is_none() && periodo.contiene(b.datos.fecha_adquisicion))
            .map(|b| IvaBien { tipo: b.datos.iva, base: redondear(b.datos.valor_adquisicion), cuota: b.datos.cuota_iva() })
            .collect();
        let entrada = EntradaIva {
            periodo,
            emitidas: &emitidas,
            recibidas: &recibidas,
            gastos_de_bienes: &gastos_de_bienes(&bienes),
            bienes: &iva_bienes,
            pendiente_anterior: pendiente,
        };
        Ok(calcular_303(&entrada, opciones))
    }

    /// Cuotas a compensar que llegan a un periodo: las guardadas del trimestre anterior o, si no
    /// se guardó y es del mismo ejercicio, las que resultan de recalcularlo. Entre ejercicios
    /// solo se arrastra lo guardado (como la memoria de FactuCont).
    fn pendiente_303(&self, periodo: PeriodoFiscal) -> Result<Decimal, ErrorApp> {
        let anterior = match periodo.periodo {
            Periodo::Anual => PeriodoFiscal::new(periodo.ejercicio - 1, Periodo::T4),
            _ => match periodo.trimestre_anterior() {
                Some(p) => p,
                None => return Ok(Decimal::ZERO),
            },
        };
        if let Some(l) = self.guardada(ModeloLiquidacion::Iva303, anterior)? {
            return Ok(l.a_compensar);
        }
        if anterior.ejercicio == periodo.ejercicio {
            let pendiente = self.pendiente_303(anterior)?;
            return Ok(self.calcular_303(anterior, pendiente, &OpcionesIva::default())?.a_compensar);
        }
        Ok(Decimal::ZERO)
    }

    // ----- Modelo 130 -----

    pub fn modelo_130(&self, periodo: PeriodoFiscal, opciones: &OpcionesIrpf) -> Result<Modelo130, ErrorApp> {
        trimestral(periodo)?;
        let pagos = match opciones.pagos_anteriores {
            Some(p) => p,
            None => self.pagos_anteriores_130(periodo)?,
        };
        let mut m = self.calcular_130(periodo, pagos, opciones)?;
        m.opciones = opciones.clone();
        let empresa = self.empresa()?;
        if matches!(nif::validar(&empresa.nif), Ok((_, t)) if t != TipoNif::PersonaFisica) {
            m.avisos.push("El modelo 130 solo lo presentan las personas físicas (el NIF de la empresa es de una sociedad).".into());
        }
        Ok(m)
    }

    pub fn guardar_130(&self, periodo: PeriodoFiscal, opciones: &OpcionesIrpf) -> Result<Liquidacion, ErrorApp> {
        let m = self.modelo_130(periodo, opciones)?;
        self.guardar(ModeloLiquidacion::Irpf130, periodo, m.resultado, Decimal::ZERO)
    }

    fn calcular_130(&self, periodo: PeriodoFiscal, pagos_anteriores: Decimal, opciones: &OpcionesIrpf) -> Result<Modelo130, ErrorApp> {
        let desde = periodo.inicio_ejercicio();
        let hasta = periodo.hasta();
        let emitidas = self.apuntes(Libro::Emitidas, desde, hasta)?;
        let recibidas = self.apuntes(Libro::Recibidas, desde, hasta)?;
        let bienes = self.bienes.listar_bienes()?;
        let amortizaciones = bienes.iter().map(|b| b.datos.amortizacion_entre(desde, hasta)).sum();
        let entrada = EntradaIrpf {
            periodo,
            emitidas: &emitidas,
            recibidas: &recibidas,
            gastos_de_bienes: &gastos_de_bienes(&bienes),
            amortizaciones,
            pagos_anteriores,
            iva_es_gasto: self.empresa()?.recargo_equivalencia,
        };
        Ok(calcular_130(&entrada, &OpcionesIrpf { pagos_anteriores: Some(pagos_anteriores), ..opciones.clone() }))
    }

    /// Suma de los pagos positivos de los trimestres anteriores del año: los guardados o, si no
    /// se guardaron, los recalculados.
    fn pagos_anteriores_130(&self, periodo: PeriodoFiscal) -> Result<Decimal, ErrorApp> {
        let mut suma = Decimal::ZERO;
        for anterior in periodo.trimestres_anteriores() {
            let pago = match self.guardada(ModeloLiquidacion::Irpf130, anterior)? {
                Some(l) => l.resultado,
                None => self.calcular_130(anterior, suma, &OpcionesIrpf::default())?.resultado,
            };
            suma += pago.max(Decimal::ZERO);
        }
        Ok(suma)
    }

    // ----- Retenciones -----

    pub fn modelo_111(&self, periodo: PeriodoFiscal) -> Result<Modelo111, ErrorApp> {
        let recibidas = self.apuntes(Libro::Recibidas, periodo.desde(), periodo.hasta())?;
        Ok(Modelo111::new(periodo, &recibidas, &self.empresa()?.epigrafes_gasto, self.clasificador.as_ref()))
    }

    pub fn modelo_115(&self, periodo: PeriodoFiscal) -> Result<Modelo115, ErrorApp> {
        let recibidas = self.apuntes(Libro::Recibidas, periodo.desde(), periodo.hasta())?;
        Ok(Modelo115::new(periodo, &recibidas, &self.empresa()?.epigrafes_gasto, self.clasificador.as_ref()))
    }

    pub fn modelo_180(&self, ejercicio: i32) -> Result<ResumenAnualRetenciones, ErrorApp> {
        self.resumen_retenciones(ejercicio, true)
    }

    pub fn modelo_190(&self, ejercicio: i32) -> Result<ResumenAnualRetenciones, ErrorApp> {
        self.resumen_retenciones(ejercicio, false)
    }

    fn resumen_retenciones(&self, ejercicio: i32, arrendamientos: bool) -> Result<ResumenAnualRetenciones, ErrorApp> {
        let anual = self.apuntes(Libro::Recibidas, PeriodoFiscal::anual(ejercicio).desde(), PeriodoFiscal::anual(ejercicio).hasta())?;
        let por_trimestre: [Vec<Apunte>; 4] = Periodo::TRIMESTRES.map(|t| {
            let p = PeriodoFiscal::new(ejercicio, t);
            anual.iter().filter(|a| p.contiene(a.fecha)).cloned().collect()
        });
        Ok(ResumenAnualRetenciones::new(ejercicio, arrendamientos, &por_trimestre, &self.empresa()?.epigrafes_gasto, self.clasificador.as_ref()))
    }

    // ----- Terceros -----

    pub fn modelo_347(&self, ejercicio: i32) -> Result<Modelo347, ErrorApp> {
        let anual = PeriodoFiscal::anual(ejercicio);
        let apuntes = self.todos(anual.desde(), anual.hasta())?;
        Ok(Modelo347::new(ejercicio, &apuntes, &self.empresa()?.epigrafes_gasto, self.clasificador.as_ref()))
    }

    /// Clientes y proveedores con operaciones por encima de `umbral` entre dos fechas.
    pub fn terceros_superan(&self, desde: NaiveDate, hasta: NaiveDate, umbral: Decimal) -> Result<Vec<OperacionesTercero>, ErrorApp> {
        if hasta < desde {
            return Err(ErrorApp::Validacion {
                errores: vec![factora_core::validacion::ErrorCampo { campo: "hasta", mensaje: "es anterior a la fecha inicial".into() }],
            });
        }
        let empresa = self.empresa()?;
        let criterio =
            CriterioTerceros { umbral, excluir_retenciones: false, epigrafes: &empresa.epigrafes_gasto, clasificador: self.clasificador.as_ref() };
        Ok(terceros_que_superan(&self.todos(desde, hasta)?, &criterio))
    }

    // ----- Ficheros de presentación e impresos -----

    /// Fichero de presentación de un modelo con el diseño de registro de la AEAT (ver
    /// `factora_core::fiscal::presentacion`, `fichero390` y `autoliquidaciones`). Los
    /// trimestrales piden un trimestre y se calculan con las opciones por defecto; los anuales
    /// usan el ejercicio del periodo.
    pub fn fichero_modelo(&self, modelo: ModeloFichero, periodo: PeriodoFiscal, opciones: &OpcionesPresentacion) -> Result<FicheroAeat, ErrorApp> {
        let empresa = self.empresa()?;
        let ejercicio = periodo.ejercicio;
        if !modelo.anual() {
            trimestral(periodo)?;
        }
        let mut fichero = match modelo {
            ModeloFichero::Modelo303 => fichero_303(&self.modelo_303(periodo, &opciones.iva.clone().unwrap_or_default())?, &empresa),
            ModeloFichero::Modelo130 => fichero_130(&self.modelo_130(periodo, &opciones.irpf.clone().unwrap_or_default())?, &empresa),
            ModeloFichero::Modelo111 => fichero_111(&self.modelo_111(periodo)?, &empresa),
            ModeloFichero::Modelo115 => fichero_115(&self.modelo_115(periodo)?, &empresa),
            ModeloFichero::Modelo347 => fichero_347(&self.modelo_347(ejercicio)?, &empresa, opciones),
            ModeloFichero::Modelo180 => fichero_retenciones(&self.modelo_180(ejercicio)?, &empresa, opciones),
            ModeloFichero::Modelo190 => fichero_retenciones(&self.modelo_190(ejercicio)?, &empresa, opciones),
            ModeloFichero::Modelo390 => {
                let presenta_347 = !self.modelo_347(ejercicio)?.declarados.is_empty();
                fichero_390(&self.modelo_390(ejercicio)?, &empresa, presenta_347)
            }
        };
        if fichero.registros <= 1 && matches!(modelo, ModeloFichero::Modelo347 | ModeloFichero::Modelo180 | ModeloFichero::Modelo190) {
            let aviso = format!("No hay nada que declarar en el {} de {ejercicio}: el fichero solo lleva el declarante.", modelo.codigo());
            fichero.avisos.insert(0, aviso);
        }
        Ok(fichero)
    }

    /// Versión imprimible de un libro o modelo (tabla que el maquetador pasa a PDF).
    pub fn impreso(&self, impreso: Impreso, periodo: PeriodoFiscal) -> Result<Informe, ErrorApp> {
        let ejercicio = periodo.ejercicio;
        Ok(match impreso {
            Impreso::LibroEmitidas => impresos::libro_registro(&self.libro(Libro::Emitidas, periodo)?, &[]),
            Impreso::LibroRecibidas => impresos::libro_registro(&self.libro(Libro::Recibidas, periodo)?, &self.empresa()?.epigrafes_gasto),
            Impreso::LibroBienes => impresos::libro_bienes(&LibroBienes::new(ejercicio, &self.bienes.listar_bienes()?, false)),
            Impreso::Modelo303 => impresos::modelo_303(&self.modelo_303(periodo, &OpcionesIva::default())?),
            Impreso::Modelo130 => impresos::modelo_130(&self.modelo_130(periodo, &OpcionesIrpf::default())?),
            Impreso::Modelo111 => impresos::modelo_111(&self.modelo_111(periodo)?),
            Impreso::Modelo115 => impresos::modelo_115(&self.modelo_115(periodo)?),
            Impreso::Modelo390 => impresos::modelo_390(&self.modelo_390(ejercicio)?),
            Impreso::Modelo180 => impresos::resumen_retenciones(&self.modelo_180(ejercicio)?),
            Impreso::Modelo190 => impresos::resumen_retenciones(&self.modelo_190(ejercicio)?),
            Impreso::Modelo347 => impresos::modelo_347(&self.modelo_347(ejercicio)?),
        })
    }

    // ----- Liquidaciones guardadas -----

    pub fn liquidaciones(&self, ejercicio: Option<i32>) -> Result<Vec<Liquidacion>, ErrorApp> {
        Ok(self.fiscal.liquidaciones(ejercicio)?)
    }

    pub fn borrar_liquidacion(&self, modelo: ModeloLiquidacion, periodo: PeriodoFiscal) -> Result<(), ErrorApp> {
        if self.fiscal.borrar_liquidacion(modelo, periodo)? {
            Ok(())
        } else {
            Err(ErrorApp::NoPermitido { mensaje: format!("no hay ningún {} guardado de {}", modelo.codigo(), periodo.nombre()) })
        }
    }

    // ----- Reordenar gastos -----

    /// Renumera por fecha los gastos de una serie y ejercicio. Con `simular` solo devuelve los cambios.
    pub fn reordenar_gastos(&self, ejercicio: i32, serie: &str, numero_inicial: u32, simular: bool) -> Result<Vec<CambioNumero>, ErrorApp> {
        let filtro = FiltroDocumentos {
            serie: Some(serie.trim().to_uppercase()),
            ejercicio: Some(ejercicio),
            ..FiltroDocumentos::de(TipoDocumento::Gasto)
        };
        let gastos: Vec<Documento> = self.documentos.documentos(&filtro)?.into_iter().filter(|d| d.numero.is_some()).collect();
        let cambios = reordenar(&gastos, numero_inicial);
        if !simular && !cambios.is_empty() {
            self.fiscal.renumerar_documentos(&cambios.iter().map(|c| (c.id, c.numero)).collect::<Vec<_>>())?;
        }
        Ok(cambios)
    }

    // ----- Auxiliares -----

    fn empresa(&self) -> Result<DatosEmpresa, ErrorApp> {
        self.empresa.obtener_empresa()?.ok_or(ErrorApp::SinEmpresa)
    }

    /// Apuntes computables de un libro entre dos fechas.
    fn apuntes(&self, libro: Libro, desde: NaiveDate, hasta: NaiveDate) -> Result<Vec<Apunte>, ErrorApp> {
        let mut documentos = Vec::new();
        for tipo in libro.tipos() {
            let filtro = FiltroDocumentos { desde: Some(desde), hasta: Some(hasta), estado: Some(Estado::Emitido), ..FiltroDocumentos::de(*tipo) };
            documentos.extend(self.documentos.documentos(&filtro)?);
        }
        Ok(factora_core::fiscal::registro::apuntes(&documentos))
    }

    fn todos(&self, desde: NaiveDate, hasta: NaiveDate) -> Result<Vec<Apunte>, ErrorApp> {
        let mut apuntes = self.apuntes(Libro::Emitidas, desde, hasta)?;
        apuntes.extend(self.apuntes(Libro::Recibidas, desde, hasta)?);
        Ok(apuntes)
    }

    fn guardada(&self, modelo: ModeloLiquidacion, periodo: PeriodoFiscal) -> Result<Option<Liquidacion>, ErrorApp> {
        Ok(self.fiscal.liquidaciones(Some(periodo.ejercicio))?.into_iter().find(|l| l.modelo == modelo && l.periodo == periodo))
    }

    fn guardar(&self, modelo: ModeloLiquidacion, periodo: PeriodoFiscal, resultado: Decimal, a_compensar: Decimal) -> Result<Liquidacion, ErrorApp> {
        let liquidacion = Liquidacion { modelo, periodo, resultado, a_compensar, fecha: self.reloj.hoy() };
        self.fiscal.guardar_liquidacion(&liquidacion)?;
        Ok(liquidacion)
    }
}

fn gastos_de_bienes(bienes: &[Bien]) -> HashSet<i64> {
    bienes.iter().filter_map(|b| b.datos.gasto_id).collect()
}

fn trimestral(periodo: PeriodoFiscal) -> Result<(), ErrorApp> {
    if periodo.periodo == Periodo::Anual {
        Err(ErrorApp::NoPermitido { mensaje: "este modelo es trimestral: elige un trimestre (1T a 4T)".into() })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use factora_core::calculo::Condiciones;
    use factora_core::documento::{DatosDocumento, Linea, Tercero};
    use factora_core::fiscal::bienes::DatosBien;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, RelojFijo};

    fn fecha(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn t(n: usize) -> PeriodoFiscal {
        PeriodoFiscal::new(2026, Periodo::TRIMESTRES[n - 1])
    }

    /// Empresa de un autónomo (NIF de persona física) con reloj a 20/10/2026.
    fn app() -> Aplicacion {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos
            .guardar_empresa(&DatosEmpresa { codigo: "00001".into(), nombre: "Ana".into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() })
            .unwrap();
        Aplicacion::con_reloj(repos, Arc::new(RelojFijo(fecha(10, 20))))
    }

    fn documento(app: &Aplicacion, tipo: TipoDocumento, f: NaiveDate, nif: &str, base: Decimal, condiciones: Condiciones) -> Documento {
        let mut d = DatosDocumento::nuevo(tipo, f);
        d.tercero = Tercero { nombre: format!("Tercero {nif}"), nif: nif.into(), ..Default::default() };
        d.condiciones = condiciones;
        d.referencia_externa = "F-1".into();
        d.lineas = vec![Linea { descripcion: "x".into(), precio: base, iva: dec!(21), ..Default::default() }];
        app.documentos.crear(d, true).unwrap()
    }

    fn venta(app: &Aplicacion, f: NaiveDate, base: Decimal) -> Documento {
        documento(app, TipoDocumento::Factura, f, "75546719E", base, Condiciones::default())
    }

    fn gasto(app: &Aplicacion, f: NaiveDate, base: Decimal) -> Documento {
        documento(app, TipoDocumento::Gasto, f, "B12345674", base, Condiciones::default())
    }

    #[test]
    fn anulados_fuera_y_rectificativas_restan_en_el_libro() {
        let app = app();
        let f1 = venta(&app, fecha(1, 10), dec!(1000));
        let f2 = venta(&app, fecha(2, 10), dec!(500));
        app.documentos.anular(f2.id, "Error").unwrap();
        // La rectificativa toma la fecha del reloj (4T): no entra en el 1T.
        app.documentos.rectificar(f1.id, "Devolución", None).unwrap();
        let libro = app.fiscal.libro(Libro::Emitidas, t(1)).unwrap();
        assert_eq!((libro.sumas.documentos, libro.sumas.base_imponible), (1, dec!(1000.00)));
        let anual = app.fiscal.libro(Libro::Emitidas, PeriodoFiscal::anual(2026)).unwrap();
        assert_eq!((anual.sumas.documentos, anual.sumas.base_imponible, anual.sumas.cuota_iva), (2, dec!(0.00), dec!(0.00)));
    }

    #[test]
    fn compensaciones_del_303_entre_trimestres_y_ejercicios() {
        let app = app();
        gasto(&app, fecha(1, 10), dec!(1000)); // 1T: −210
        venta(&app, fecha(4, 10), dec!(600)); //  2T: +126 − 210 → 0, quedan 84
        venta(&app, fecha(7, 10), dec!(1000)); // 3T: +210 − 84 = 126
        let m1 = app.fiscal.modelo_303(t(1), &OpcionesIva::default()).unwrap();
        assert_eq!((m1.resultado, m1.a_compensar), (dec!(-210.00), dec!(210.00)));
        let m2 = app.fiscal.modelo_303(t(2), &OpcionesIva::default()).unwrap();
        assert_eq!((m2.compensar_pendiente, m2.resultado, m2.a_compensar), (dec!(210.00), dec!(0.00), dec!(84.00)));
        let m3 = app.fiscal.modelo_303(t(3), &OpcionesIva::default()).unwrap();
        assert_eq!((m3.compensar_aplicado, m3.resultado), (dec!(84.00), dec!(126.00)));

        // Lo guardado prevalece: si en el 1T se guardó otra cantidad, se arrastra esa.
        app.fiscal.guardar_303(t(1), &OpcionesIva { cuotas_a_compensar: Some(dec!(50)), ..Default::default() }).unwrap();
        assert_eq!(app.fiscal.modelo_303(t(2), &OpcionesIva::default()).unwrap().compensar_pendiente, dec!(260.00));

        // 4T guardado con cuotas pendientes → pasan al 1T del año siguiente.
        gasto(&app, fecha(11, 10), dec!(2000));
        let l4 = app.fiscal.guardar_303(t(4), &OpcionesIva::default()).unwrap();
        assert_eq!(l4.a_compensar, dec!(420.00));
        let siguiente = app.fiscal.modelo_303(PeriodoFiscal::new(2027, Periodo::T1), &OpcionesIva::default()).unwrap();
        assert_eq!(siguiente.compensar_pendiente, dec!(420.00));
        assert_eq!(app.fiscal.liquidaciones(Some(2026)).unwrap().len(), 2);
        app.fiscal.borrar_liquidacion(ModeloLiquidacion::Iva303, t(4)).unwrap();
        assert!(app.fiscal.borrar_liquidacion(ModeloLiquidacion::Iva303, t(4)).is_err());
        assert!(app.fiscal.guardar_303(PeriodoFiscal::anual(2026), &OpcionesIva::default()).is_err());
    }

    #[test]
    fn bien_de_inversion_vinculado_a_un_gasto_en_303_y_130() {
        let app = app();
        venta(&app, fecha(2, 1), dec!(10000));
        let g = gasto(&app, fecha(1, 1), dec!(3650));
        app.bienes.crear(DatosBien { gasto_id: Some(g.id), iva: dec!(21), ..DatosBien::nuevo("Máquina", fecha(1, 1), dec!(3650), dec!(10)) }).unwrap();
        let m = app.fiscal.modelo_303(t(1), &OpcionesIva::default()).unwrap();
        assert_eq!(m.deducible_corrientes.cuota, dec!(0));
        assert_eq!((m.deducible_bienes_inversion.base, m.deducible_bienes_inversion.cuota), (dec!(3650.00), dec!(766.50)));
        // 130: el gasto del bien no es gasto corriente; amortización de 90 días: 365 × 90 / 365 = 90.
        let r = app.fiscal.modelo_130(t(1), &OpcionesIrpf::default()).unwrap();
        assert_eq!((r.gastos_facturas, r.amortizaciones, r.rendimiento, r.cuota), (dec!(0), dec!(90.00), dec!(9910.00), dec!(1982.00)));
        assert!(r.avisos.is_empty());
    }

    #[test]
    fn pagos_fraccionados_anteriores_del_130() {
        let app = app();
        let retiene = Condiciones { retencion: dec!(15), ..Default::default() };
        venta(&app, fecha(1, 10), dec!(5000)); // 1T: 20 % de 5000 = 1000
        documento(&app, TipoDocumento::Factura, fecha(4, 10), "75546719E", dec!(1000), retiene); // 2T: retención 150
        gasto(&app, fecha(5, 10), dec!(1000));
        let t1 = app.fiscal.modelo_130(t(1), &OpcionesIrpf::default()).unwrap();
        assert_eq!(t1.resultado, dec!(1000.00));
        // 2T acumulado: (6000 − 1000) × 20 % = 1000 − 1000 pagado − 150 retenciones = −150.
        let t2 = app.fiscal.modelo_130(t(2), &OpcionesIrpf::default()).unwrap();
        assert_eq!(
            (t2.cuota, t2.pagos_anteriores, t2.retenciones, t2.resultado, t2.a_ingresar),
            (dec!(1000.00), dec!(1000.00), dec!(150.00), dec!(-150.00), dec!(0))
        );
        // 3T sin movimientos: los resultados negativos no cuentan como pagos.
        assert_eq!(app.fiscal.modelo_130(t(3), &OpcionesIrpf::default()).unwrap().pagos_anteriores, dec!(1000.00));
        // Si el 1T se guardó con otro resultado (aquí 800), se usa ese.
        app.fiscal.guardar_130(t(1), &OpcionesIrpf { pagos_anteriores: Some(dec!(200)), ..Default::default() }).unwrap();
        assert_eq!(app.fiscal.modelo_130(t(2), &OpcionesIrpf::default()).unwrap().pagos_anteriores, dec!(800.00));
        assert!(app.fiscal.modelo_130(PeriodoFiscal::anual(2026), &OpcionesIrpf::default()).is_err());
    }

    #[test]
    fn modelo_390_suma_los_trimestres() {
        let app = app();
        venta(&app, fecha(1, 10), dec!(1000));
        venta(&app, fecha(5, 10), dec!(2000));
        gasto(&app, fecha(8, 10), dec!(500));
        let m = app.fiscal.modelo_390(2026).unwrap();
        assert_eq!(m.volumen_operaciones, dec!(3000.00));
        assert_eq!((m.anual.total_devengado, m.anual.total_deducir, m.anual.resultado), (dec!(630.00), dec!(105.00), dec!(525.00)));
        let resultados: Vec<_> = m.trimestres.iter().map(|t| t.resultado).collect();
        // El 4T no tiene operaciones: los 105 € del 3T siguen pendientes y no cambian el resultado.
        assert_eq!(resultados, [dec!(210.00), dec!(420.00), dec!(-105.00), dec!(0)]);
        assert_eq!(m.suma_resultados, dec!(525.00));
    }

    #[test]
    fn reordenar_gastos_solo_toca_los_gastos_de_la_serie() {
        let app = app();
        let g1 = gasto(&app, fecha(3, 1), dec!(10));
        let g2 = gasto(&app, fecha(1, 1), dec!(10));
        let f = venta(&app, fecha(1, 1), dec!(10));
        let simulados = app.fiscal.reordenar_gastos(2026, "", 1, true).unwrap();
        assert_eq!(simulados.len(), 2);
        assert_eq!(app.documentos.obtener(g1.id).unwrap().numero, Some(1), "simular no cambia nada");
        app.fiscal.reordenar_gastos(2026, "", 1, false).unwrap();
        assert_eq!(app.documentos.obtener(g2.id).unwrap().numero, Some(1));
        assert_eq!(app.documentos.obtener(g1.id).unwrap().numero, Some(2));
        assert_eq!(app.documentos.obtener(g1.id).unwrap().datos.referencia_externa, "F-1");
        assert_eq!(app.documentos.obtener(f.id).unwrap().numero, Some(1));
        assert!(app.fiscal.reordenar_gastos(2026, "", 1, false).unwrap().is_empty());
    }

    #[test]
    fn exportaciones_csv() {
        let app = app();
        venta(&app, fecha(1, 10), dec!(100));
        let csv = app.fiscal.exportar(Exportacion::LibroEmitidas, t(1)).unwrap();
        assert_eq!((csv.nombre.as_str(), csv.filas), ("libro-emitidas-2026-1T.csv", 1));
        assert!(csv.contenido.contains("10/01/2026;;;2600001;Factura;75546719E;Tercero 75546719E;100,00;21;21,00"));
        let contable = app.fiscal.exportar(Exportacion::ContableEmitidas, PeriodoFiscal::anual(2026)).unwrap();
        assert_eq!((contable.nombre.as_str(), contable.filas), ("contable-emitidas-2026.csv", 2));
        assert_eq!(app.fiscal.exportar(Exportacion::LibroBienes, t(1)).unwrap().nombre, "libro-bienes-inversion-2026.csv");
    }

    /// Registros de un fichero de 347/180/190.
    fn registros(f: &FicheroAeat) -> Vec<&str> {
        f.contenido.split_terminator("\r\n").collect()
    }

    #[test]
    fn ficheros_de_presentacion_de_los_modelos_anuales() {
        let app = app();
        let mut d = DatosDocumento::nuevo(TipoDocumento::Factura, fecha(3, 1));
        d.tercero = Tercero { nombre: "Cliente Grande".into(), nif: "75546719E".into(), codigo_postal: "46001".into(), ..Default::default() };
        d.lineas = vec![Linea { descripcion: "x".into(), precio: dec!(5000), iva: dec!(21), ..Default::default() }];
        app.documentos.crear(d, true).unwrap();
        let profesional = Condiciones { retencion: dec!(15), ..Default::default() };
        documento(&app, TipoDocumento::Gasto, fecha(4, 1), "22222222J", dec!(1000), profesional);

        let f347 = app.fiscal.fichero_modelo(ModeloFichero::Modelo347, PeriodoFiscal::anual(2026), &OpcionesPresentacion::default()).unwrap();
        assert_eq!((f347.nombre.as_str(), f347.registros), ("modelo-347-2026.txt", 2));
        let declarado = registros(&f347)[1];
        assert_eq!(&declarado[17..26], "75546719E");
        assert_eq!(&declarado[76..78], "46", "provincia del código postal del documento");
        assert_eq!(&declarado[82..98], " 000000000605000");

        let f190 = app.fiscal.fichero_modelo(ModeloFichero::Modelo190, PeriodoFiscal::anual(2026), &OpcionesPresentacion::default()).unwrap();
        assert_eq!(f190.registros, 2);
        assert_eq!(&registros(&f190)[1][77..80], "G01");
        let f180 = app.fiscal.fichero_modelo(ModeloFichero::Modelo180, t(2), &OpcionesPresentacion::default()).unwrap();
        assert_eq!(f180.registros, 1);
        assert!(f180.avisos[0].starts_with("No hay nada que declarar"));

        let f390 = app.fiscal.fichero_modelo(ModeloFichero::Modelo390, PeriodoFiscal::anual(2026), &OpcionesPresentacion::default()).unwrap();
        assert!(f390.contenido.starts_with("<T390020260A0000>"));
        let p1 = &f390.contenido[f390.contenido.find("<T39001000>").unwrap()..];
        assert_eq!(&p1[429..430], "1", "marca de que se presenta el 347");
        assert_eq!(ModeloFichero::Modelo390.nombre_fichero(t(3)), f390.nombre);

        // Trimestrales: piden trimestre y nombran el fichero con él.
        let f303 = app.fiscal.fichero_modelo(ModeloFichero::Modelo303, t(1), &OpcionesPresentacion::default()).unwrap();
        assert_eq!((f303.nombre.as_str(), f303.registros), ("modelo-303-2026-1T.txt", 2));
        assert_eq!(f303.nombre, ModeloFichero::Modelo303.nombre_fichero(t(1)));
        // Posición 12: indicador de página complementaria (en blanco); 13: tipo de declaración.
        assert!(f303.contenido.contains("<T30301000> I"), "sale a ingresar");
        let f111 = app.fiscal.fichero_modelo(ModeloFichero::Modelo111, t(2), &OpcionesPresentacion::default()).unwrap();
        assert!(f111.contenido.starts_with("<T111020262T0000>"));
        let f130 = app.fiscal.fichero_modelo(ModeloFichero::Modelo130, t(1), &OpcionesPresentacion::default()).unwrap();
        assert!(f130.contenido.contains("<T13001000> I12345671F"));
        let anual = PeriodoFiscal::anual(2026);
        assert!(app.fiscal.fichero_modelo(ModeloFichero::Modelo115, anual, &OpcionesPresentacion::default()).is_err());
    }

    #[test]
    fn impresos_de_libros_y_modelos() {
        let app = app();
        venta(&app, fecha(1, 10), dec!(100));
        let libro = app.fiscal.impreso(Impreso::LibroEmitidas, t(1)).unwrap();
        assert_eq!((libro.titulo.as_str(), libro.filas.len()), ("Libro registro de facturas emitidas", 1));
        for impreso in [
            Impreso::LibroRecibidas,
            Impreso::LibroBienes,
            Impreso::Modelo303,
            Impreso::Modelo130,
            Impreso::Modelo111,
            Impreso::Modelo115,
            Impreso::Modelo390,
            Impreso::Modelo180,
            Impreso::Modelo190,
            Impreso::Modelo347,
        ] {
            let informe = app.fiscal.impreso(impreso, t(1)).unwrap();
            assert!(!informe.titulo.is_empty(), "{impreso:?}");
        }
        assert!(app.fiscal.impreso(Impreso::Modelo130, PeriodoFiscal::anual(2026)).is_err());
        assert_eq!(Impreso::Modelo303.nombre_fichero(t(2)), "modelo-303-2026-2T.pdf");
        assert_eq!(Impreso::Modelo347.nombre_fichero(t(2)), "modelo-347-2026.pdf");
        assert_eq!(Impreso::LibroEmitidas.nombre_fichero(PeriodoFiscal::anual(2026)), "libro-emitidas-2026.pdf");
    }

    #[test]
    fn terceros_que_superan_y_347() {
        let app = app();
        venta(&app, fecha(1, 10), dec!(3000));
        gasto(&app, fecha(6, 10), dec!(2000));
        let m = app.fiscal.modelo_347(2026).unwrap();
        assert_eq!(m.declarados.len(), 1);
        assert_eq!(m.total_clientes, dec!(3630.00));
        let superan = app.fiscal.terceros_superan(fecha(1, 1), fecha(12, 31), dec!(1000)).unwrap();
        assert_eq!(superan.len(), 2);
        assert!(app.fiscal.terceros_superan(fecha(2, 1), fecha(1, 1), dec!(0)).is_err());
    }
}

