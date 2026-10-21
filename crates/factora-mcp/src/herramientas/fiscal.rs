use chrono::NaiveDate;
use factora_app::{Exportacion, FicheroExportado, Impreso, ModeloFichero};
use factora_core::fiscal::bienes::{Bien, CuadroAmortizacion, DatosBien, LibroBienes};
use factora_core::fiscal::irpf::{Modelo130, OpcionesIrpf};
use factora_core::fiscal::iva::{Modelo303, Modelo390, OpcionesIva};
use factora_core::fiscal::libros::LibroRegistro;
use factora_core::fiscal::liquidacion::{Liquidacion, ModeloLiquidacion};
use factora_core::fiscal::periodo::{Periodo, PeriodoFiscal};
use factora_core::fiscal::presentacion::{FicheroAeat, OpcionesPresentacion};
use factora_core::fiscal::registro::Libro;
use factora_core::fiscal::reordenar::CambioNumero;
use factora_core::fiscal::retenciones::{Modelo111, Modelo115, ResumenAnualRetenciones};
use factora_core::fiscal::terceros::{Modelo347, OperacionesTercero, UMBRAL_347};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{schemars, tool, tool_router};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::{Listado, PorId};
use crate::servidor::{Resultado, ServidorFactora, error};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorPeriodo {
    pub ejercicio: i32,
    /// "1T", "2T", "3T", "4T" o "0A" (año completo).
    pub periodo: Periodo,
}

impl PorPeriodo {
    fn periodo(&self) -> PeriodoFiscal {
        PeriodoFiscal::new(self.ejercicio, self.periodo)
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PorEjercicio {
    pub ejercicio: i32,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Peticion303 {
    pub ejercicio: i32,
    pub periodo: Periodo,
    #[serde(default)]
    pub opciones: OpcionesIva,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Peticion130 {
    pub ejercicio: i32,
    pub periodo: Periodo,
    #[serde(default)]
    pub opciones: OpcionesIrpf,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BorradoLiquidacion {
    /// "303" o "130".
    pub modelo: ModeloLiquidacion,
    pub ejercicio: i32,
    pub periodo: Periodo,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Superan {
    pub desde: NaiveDate,
    pub hasta: NaiveDate,
    /// Importe a superar (por defecto 3005.06, el del 347).
    #[serde(default)]
    pub umbral: Option<Decimal>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Reordenacion {
    pub ejercicio: i32,
    /// Serie de gastos ("" = general).
    #[serde(default)]
    pub serie: String,
    /// Primer número (por defecto 1).
    #[serde(default)]
    pub numero_inicial: Option<u32>,
    /// Solo mostrar los cambios, sin aplicarlos.
    #[serde(default)]
    pub simular: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PeticionExportacion {
    /// libro_emitidas, libro_recibidas, libro_bienes, contable_emitidas o contable_recibidas.
    pub tipo: Exportacion,
    pub ejercicio: i32,
    /// Periodo ("0A" = año; el libro de bienes es siempre anual).
    #[serde(default = "anual")]
    pub periodo: Periodo,
    /// Ruta donde escribir el fichero CSV; sin ruta solo se devuelve el contenido.
    #[serde(default)]
    pub ruta: Option<String>,
}

fn anual() -> Periodo {
    Periodo::Anual
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Exportado {
    #[serde(flatten)]
    pub fichero: FicheroExportado,
    /// Ruta en la que se ha escrito, si se pidió.
    pub ruta: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PeticionFicheroModelo {
    /// modelo_303, modelo_130, modelo_111, modelo_115 (trimestrales) o modelo_347, modelo_180,
    /// modelo_190, modelo_390 (anuales).
    pub modelo: ModeloFichero,
    pub ejercicio: i32,
    /// Trimestre ("1T".."4T") de los modelos trimestrales; los anuales lo ignoran.
    #[serde(default = "anual")]
    pub periodo: Periodo,
    /// Teléfono y persona de contacto, número de justificante y referencia catastral (180).
    #[serde(default)]
    pub opciones: OpcionesPresentacion,
    /// Ruta donde escribir el fichero (ISO-8859-1); sin ruta solo se devuelve el contenido.
    #[serde(default)]
    pub ruta: Option<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct FicheroModelo {
    #[serde(flatten)]
    pub fichero: FicheroAeat,
    /// Ruta en la que se ha escrito, si se pidió.
    pub ruta: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PeticionImpreso {
    /// libro_emitidas, libro_recibidas, libro_bienes, modelo_303, modelo_130, modelo_111,
    /// modelo_115, modelo_390, modelo_180, modelo_190 o modelo_347.
    pub impreso: Impreso,
    pub ejercicio: i32,
    /// Periodo ("1T".."4T" o "0A"); los libros de bienes y los modelos anuales usan el ejercicio.
    #[serde(default = "anual")]
    pub periodo: Periodo,
    /// Fichero PDF de salida.
    pub ruta: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct PdfEscrito {
    pub ruta: String,
    pub bytes: usize,
    pub titulo: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NuevoBien {
    pub datos: DatosBien,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CambioBien {
    pub id: i64,
    pub datos: DatosBien,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PeticionLibroBienes {
    pub ejercicio: i32,
    /// Omitir los bienes sin amortización en el ejercicio (no es el libro oficial).
    #[serde(default)]
    pub solo_amortizaciones: bool,
}

#[tool_router(router = r_fiscal, vis = "pub(crate)")]
impl ServidorFactora {
    #[tool(description = "Libro registro de facturas emitidas (facturas y tiques emitidos; anulados fuera; rectificativas \
        restan) de un periodo, con desglose por tipo de IVA, recargo y retención.")]
    fn fiscal_libro_emitidas(&self, Parameters(p): Parameters<PorPeriodo>) -> Resultado<LibroRegistro> {
        self.app()?.fiscal.libro(Libro::Emitidas, p.periodo()).map(Json).map_err(error)
    }

    #[tool(description = "Libro registro de facturas recibidas (gastos) de un periodo, con desglose por tipo de IVA.")]
    fn fiscal_libro_recibidas(&self, Parameters(p): Parameters<PorPeriodo>) -> Resultado<LibroRegistro> {
        self.app()?.fiscal.libro(Libro::Recibidas, p.periodo()).map(Json).map_err(error)
    }

    #[tool(description = "Modelo 303 (IVA) de un trimestre o del año: devengado por tipo, recargo de equivalencia, \
        deducible (corrientes y bienes de inversión), cuotas a compensar de periodos anteriores y resultado.")]
    fn fiscal_modelo_303(&self, Parameters(p): Parameters<Peticion303>) -> Resultado<Modelo303> {
        self.app()?.fiscal.modelo_303(PeriodoFiscal::new(p.ejercicio, p.periodo), &p.opciones).map(Json).map_err(error)
    }

    #[tool(description = "Guarda el resultado del 303 de un trimestre (arrastra las cuotas a compensar al siguiente).")]
    fn fiscal_guardar_303(&self, Parameters(p): Parameters<Peticion303>) -> Resultado<Liquidacion> {
        self.app()?.fiscal.guardar_303(PeriodoFiscal::new(p.ejercicio, p.periodo), &p.opciones).map(Json).map_err(error)
    }

    #[tool(description = "Modelo 130 (pago fraccionado IRPF, estimación directa) de un trimestre: rendimiento acumulado \
        desde enero, 20 %, menos pagos fraccionados anteriores y retenciones de las facturas emitidas.")]
    fn fiscal_modelo_130(&self, Parameters(p): Parameters<Peticion130>) -> Resultado<Modelo130> {
        self.app()?.fiscal.modelo_130(PeriodoFiscal::new(p.ejercicio, p.periodo), &p.opciones).map(Json).map_err(error)
    }

    #[tool(description = "Guarda el resultado del 130 de un trimestre (cuenta como pago fraccionado anterior).")]
    fn fiscal_guardar_130(&self, Parameters(p): Parameters<Peticion130>) -> Resultado<Liquidacion> {
        self.app()?.fiscal.guardar_130(PeriodoFiscal::new(p.ejercicio, p.periodo), &p.opciones).map(Json).map_err(error)
    }

    #[tool(description = "Liquidaciones (303 y 130) guardadas de un ejercicio.")]
    fn fiscal_liquidaciones(&self, Parameters(p): Parameters<PorEjercicio>) -> Resultado<Listado<Liquidacion>> {
        self.app()?.fiscal.liquidaciones(Some(p.ejercicio)).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Borra una liquidación guardada (deja de arrastrar su compensación o su pago).")]
    fn fiscal_borrar_liquidacion(&self, Parameters(p): Parameters<BorradoLiquidacion>) -> Result<String, String> {
        let periodo = PeriodoFiscal::new(p.ejercicio, p.periodo);
        self.app()?.fiscal.borrar_liquidacion(p.modelo, periodo).map_err(error)?;
        Ok(format!("liquidación {} de {} borrada", p.modelo.codigo(), periodo.nombre()))
    }

    #[tool(description = "Modelo 111: retenciones practicadas en gastos de trabajo (epígrafes de nóminas) y de \
        actividades económicas (resto salvo alquileres): perceptores, percepciones y retenciones.")]
    fn fiscal_modelo_111(&self, Parameters(p): Parameters<PorPeriodo>) -> Resultado<Modelo111> {
        self.app()?.fiscal.modelo_111(p.periodo()).map(Json).map_err(error)
    }

    #[tool(description = "Modelo 115: retenciones practicadas en gastos de alquileres (epígrafe de arrendamientos).")]
    fn fiscal_modelo_115(&self, Parameters(p): Parameters<PorPeriodo>) -> Resultado<Modelo115> {
        self.app()?.fiscal.modelo_115(p.periodo()).map(Json).map_err(error)
    }

    #[tool(description = "Modelo 347: clientes (clave B) y proveedores (clave A) con operaciones > 3.005,06 € en el año, \
        con desglose trimestral; excluye tiques, operaciones con retención, nóminas y Seguridad Social.")]
    fn fiscal_modelo_347(&self, Parameters(p): Parameters<PorEjercicio>) -> Resultado<Modelo347> {
        self.app()?.fiscal.modelo_347(p.ejercicio).map(Json).map_err(error)
    }

    #[tool(description = "Clientes y proveedores cuyas operaciones (total con IVA) entre dos fechas superan un importe.")]
    fn fiscal_terceros_superan(&self, Parameters(p): Parameters<Superan>) -> Resultado<Listado<OperacionesTercero>> {
        let umbral = p.umbral.unwrap_or(UMBRAL_347);
        self.app()?.fiscal.terceros_superan(p.desde, p.hasta, umbral).map(|l| Json(l.into())).map_err(error)
    }

    #[tool(description = "Modelo 390: resumen anual del IVA (agregado del año y resultado de cada trimestre).")]
    fn fiscal_modelo_390(&self, Parameters(p): Parameters<PorEjercicio>) -> Resultado<Modelo390> {
        self.app()?.fiscal.modelo_390(p.ejercicio).map(Json).map_err(error)
    }

    #[tool(description = "Modelo 180: resumen anual de retenciones por arrendamientos (por arrendador).")]
    fn fiscal_modelo_180(&self, Parameters(p): Parameters<PorEjercicio>) -> Resultado<ResumenAnualRetenciones> {
        self.app()?.fiscal.modelo_180(p.ejercicio).map(Json).map_err(error)
    }

    #[tool(description = "Modelo 190: resumen anual de retenciones del trabajo (clave A) y profesionales (clave G).")]
    fn fiscal_modelo_190(&self, Parameters(p): Parameters<PorEjercicio>) -> Resultado<ResumenAnualRetenciones> {
        self.app()?.fiscal.modelo_190(p.ejercicio).map(Json).map_err(error)
    }

    #[tool(description = "Reordenar gastos: renumera por fecha los gastos de una serie y ejercicio (no toca el número \
        de factura del proveedor ni los documentos de venta). Con simular=true solo devuelve los cambios.")]
    fn fiscal_reordenar_gastos(&self, Parameters(p): Parameters<Reordenacion>) -> Resultado<Listado<CambioNumero>> {
        self.app()?
            .fiscal
            .reordenar_gastos(p.ejercicio, &p.serie, p.numero_inicial.unwrap_or(1), p.simular)
            .map(|c| Json(c.into()))
            .map_err(error)
    }

    #[tool(description = "Exporta a CSV (separador ;, coma decimal) un libro: libro_emitidas, libro_recibidas, \
        libro_bienes, contable_emitidas o contable_recibidas (libros para el contable, columnas por %). \
        Devuelve el contenido y, si se indica `ruta`, escribe el fichero.")]
    fn fiscal_exportar_libro(&self, Parameters(p): Parameters<PeticionExportacion>) -> Resultado<Exportado> {
        let fichero = self.app()?.fiscal.exportar(p.tipo, PeriodoFiscal::new(p.ejercicio, p.periodo)).map_err(error)?;
        if let Some(ruta) = &p.ruta {
            std::fs::write(ruta, &fichero.contenido).map_err(|e| format!("no se puede escribir {ruta}: {e}"))?;
        }
        Ok(Json(Exportado { fichero, ruta: p.ruta }))
    }

    #[tool(description = "Fichero de presentación de un modelo con el diseño de registro de la AEAT: trimestrales 303, \
        130, 111 y 115 (para importar en su formulario; indicar `periodo`) o anuales 347, 180 y 190 (registros de 500 \
        posiciones) y 390 (para su formulario). Devuelve el contenido, el número de registros o páginas y los avisos de \
        datos que faltan; si se indica `ruta`, lo escribe en ISO-8859-1.")]
    fn fiscal_fichero_modelo(&self, Parameters(p): Parameters<PeticionFicheroModelo>) -> Resultado<FicheroModelo> {
        let fichero = self.app()?.fiscal.fichero_modelo(p.modelo, PeriodoFiscal::new(p.ejercicio, p.periodo), &p.opciones).map_err(error)?;
        if let Some(ruta) = &p.ruta {
            std::fs::write(ruta, fichero.bytes()).map_err(|e| format!("no se puede escribir {ruta}: {e}"))?;
        }
        Ok(Json(FicheroModelo { fichero, ruta: p.ruta }))
    }

    #[tool(description = "PDF de un libro (emitidas, recibidas, bienes de inversión) o del resumen de un modelo \
        (303, 130, 111, 115, 390, 180, 190, 347) de un periodo, escrito en `ruta`.")]
    fn fiscal_imprimir(&self, Parameters(p): Parameters<PeticionImpreso>) -> Resultado<PdfEscrito> {
        let app = self.app()?;
        let informe = app.fiscal.impreso(p.impreso, PeriodoFiscal::new(p.ejercicio, p.periodo)).map_err(error)?;
        let pdf = app.impresion.informe_pdf(&informe).map_err(error)?;
        std::fs::write(&p.ruta, &pdf).map_err(|e| format!("no se puede escribir {}: {e}", p.ruta))?;
        Ok(Json(PdfEscrito { ruta: p.ruta, bytes: pdf.len(), titulo: informe.titulo }))
    }

    #[tool(description = "Lista los bienes de inversión.")]
    fn fiscal_bienes_listar(&self) -> Resultado<Listado<Bien>> {
        self.app()?.bienes.listar().map(|b| Json(b.into())).map_err(error)
    }

    #[tool(description = "Ficha de un bien de inversión.")]
    fn fiscal_bienes_obtener(&self, Parameters(p): Parameters<PorId>) -> Resultado<Bien> {
        self.app()?.bienes.obtener(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Da de alta un bien de inversión: descripcion, fecha_adquisicion, valor_adquisicion, iva (%), \
        porcentaje_anual o anios de vida útil, y opcionalmente fecha_inicio_uso, gasto_id de origen, proveedor, baja.")]
    fn fiscal_bienes_crear(&self, Parameters(p): Parameters<NuevoBien>) -> Resultado<Bien> {
        self.app()?.bienes.crear(p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Modifica un bien de inversión (también para darlo de baja con fecha_baja e importe_venta).")]
    fn fiscal_bienes_actualizar(&self, Parameters(p): Parameters<CambioBien>) -> Resultado<Bien> {
        self.app()?.bienes.actualizar(p.id, p.datos).map(Json).map_err(error)
    }

    #[tool(description = "Borra un bien de inversión.")]
    fn fiscal_bienes_borrar(&self, Parameters(p): Parameters<PorId>) -> Result<String, String> {
        self.app()?.bienes.borrar(p.id).map_err(error)?;
        Ok(format!("bien {} borrado", p.id))
    }

    #[tool(description = "Cuadro de amortización de un bien (primer y último año prorrateados por días).")]
    fn fiscal_bienes_cuadro(&self, Parameters(p): Parameters<PorId>) -> Resultado<CuadroAmortizacion> {
        self.app()?.bienes.cuadro(p.id).map(Json).map_err(error)
    }

    #[tool(description = "Libro de bienes de inversión de un ejercicio: amortización anterior, del ejercicio, acumulada y pendiente.")]
    fn fiscal_libro_bienes(&self, Parameters(p): Parameters<PeticionLibroBienes>) -> Resultado<LibroBienes> {
        self.app()?.bienes.libro(p.ejercicio, p.solo_amortizaciones).map(Json).map_err(error)
    }
}
