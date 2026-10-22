//! Impuestos pendientes de todas las empresas en un trimestre: IVA (303), pago fraccionado del
//! IRPF (130) y retenciones (111 y 115), con los servicios fiscales de cada empresa.
//!
//! Solo **consulta**: calcula sin guardar nada (no deja liquidaciones ni cambia datos). Cada
//! empresa se abre bajo demanda y se suelta. Lo que no aplica a una empresa (el 303 con recargo
//! de equivalencia, el 130 en una sociedad) se marca como «no aplica» con su motivo.

use factora_core::empresa::ResumenEmpresa;
use factora_core::fiscal::iva::OpcionesIva;
use factora_core::fiscal::irpf::OpcionesIrpf;
use factora_core::fiscal::liquidacion::ModeloLiquidacion;
use factora_core::fiscal::periodo::{Periodo, PeriodoFiscal};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::ErrorApp;
use crate::multiempresa::{Progreso, texto_error};
use crate::{Aplicacion, GestorEmpresas};

/// Situación de un modelo en el trimestre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ImpuestoTrimestre {
    /// «303», «130», «111» o «115».
    pub modelo: String,
    /// El modelo se presenta en esta empresa (si no, ver `nota`).
    pub aplica: bool,
    /// Importe a ingresar (0 si no hay nada).
    pub a_ingresar: Decimal,
    /// 303: cuotas a compensar en periodos siguientes (0 en el resto de modelos).
    pub a_compensar: Decimal,
    /// 303: importe a devolver en el último trimestre del año (0 en el resto).
    pub a_devolver: Decimal,
    /// Hay movimiento en el trimestre que justifique presentarlo (algo que ingresar, devolver o compensar).
    pub con_importe: bool,
    /// 303 y 130: el resultado ya se guardó como presentado en Factora.
    pub guardado: bool,
    /// Motivo de «no aplica» o avisos del cálculo.
    pub nota: String,
}

/// Impuestos de una empresa en el trimestre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ImpuestosEmpresa {
    pub empresa: ResumenEmpresa,
    pub impuestos: Vec<ImpuestoTrimestre>,
    /// Suma de lo que hay que ingresar entre todos los modelos que aplican.
    pub total_a_ingresar: Decimal,
    /// Por qué no se pudo calcular (la empresa no se abre, error en los datos…).
    pub error: Option<String>,
}

/// Qué trimestre mirar y en qué empresas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SolicitudImpuestos {
    pub ejercicio: i32,
    /// «1T», «2T», «3T» o «4T».
    pub periodo: Periodo,
    /// Códigos de las empresas; sin indicar, todas.
    #[serde(default)]
    pub empresas: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformeImpuestos {
    pub periodo: PeriodoFiscal,
    pub empresas: Vec<ImpuestosEmpresa>,
    /// Empresas con algo que ingresar en alguno de los modelos.
    pub con_importe: usize,
    pub con_error: usize,
}

fn no_aplica(modelo: &str, nota: String) -> ImpuestoTrimestre {
    ImpuestoTrimestre {
        modelo: modelo.into(),
        aplica: false,
        a_ingresar: Decimal::ZERO,
        a_compensar: Decimal::ZERO,
        a_devolver: Decimal::ZERO,
        con_importe: false,
        guardado: false,
        nota,
    }
}

fn impuestos_de(app: &Aplicacion, periodo: PeriodoFiscal) -> Result<Vec<ImpuestoTrimestre>, ErrorApp> {
    let fiscal = &app.fiscal;
    let guardadas = fiscal.liquidaciones(Some(periodo.ejercicio))?;
    let guardada = |modelo| guardadas.iter().any(|l| l.modelo == modelo && l.periodo == periodo);
    let mut impuestos = Vec::with_capacity(4);

    let m303 = fiscal.modelo_303(periodo, &OpcionesIva::default())?;
    // El aviso de recargo de equivalencia es el único que dice que no se presenta.
    impuestos.push(if app.empresa.obtener()?.recargo_equivalencia {
        no_aplica("303", "En recargo de equivalencia: no presenta el 303.".into())
    } else {
        ImpuestoTrimestre {
            modelo: "303".into(),
            aplica: true,
            a_ingresar: m303.a_ingresar,
            a_compensar: m303.a_compensar,
            a_devolver: m303.a_devolver,
            con_importe: !(m303.a_ingresar.is_zero() && m303.a_compensar.is_zero() && m303.a_devolver.is_zero()),
            guardado: guardada(ModeloLiquidacion::Iva303),
            nota: m303.avisos.join(" "),
        }
    });

    let m130 = fiscal.modelo_130(periodo, &OpcionesIrpf::default())?;
    // El cálculo avisa cuando el NIF es de una sociedad: solo lo presentan las personas físicas.
    impuestos.push(if m130.avisos.iter().any(|a| a.contains("personas físicas")) {
        no_aplica("130", "Solo lo presentan las personas físicas.".into())
    } else {
        ImpuestoTrimestre {
            modelo: "130".into(),
            aplica: true,
            a_ingresar: m130.a_ingresar,
            a_compensar: Decimal::ZERO,
            a_devolver: Decimal::ZERO,
            con_importe: !m130.a_ingresar.is_zero(),
            guardado: guardada(ModeloLiquidacion::Irpf130),
            nota: m130.avisos.join(" "),
        }
    });

    for (modelo, importe) in [
        ("111", fiscal.modelo_111(periodo)?.a_ingresar),
        ("115", fiscal.modelo_115(periodo)?.a_ingresar),
    ] {
        impuestos.push(ImpuestoTrimestre {
            modelo: modelo.into(),
            aplica: true,
            a_ingresar: importe,
            a_compensar: Decimal::ZERO,
            a_devolver: Decimal::ZERO,
            con_importe: !importe.is_zero(),
            guardado: false,
            nota: String::new(),
        });
    }
    Ok(impuestos)
}

impl GestorEmpresas {
    /// Impuestos del trimestre de cada empresa, sin guardar nada.
    pub fn impuestos_pendientes(&self, solicitud: &SolicitudImpuestos, progreso: Progreso<'_>) -> Result<InformeImpuestos, ErrorApp> {
        if solicitud.periodo == Periodo::Anual {
            return Err(ErrorApp::NoPermitido { mensaje: "elige un trimestre (1T a 4T)".into() });
        }
        let periodo = PeriodoFiscal::new(solicitud.ejercicio, solicitud.periodo);
        let resultados = self.recorrer(self.elegir(solicitud.empresas.as_deref())?, progreso, |_, app| impuestos_de(app, periodo));
        let empresas: Vec<ImpuestosEmpresa> = resultados
            .into_iter()
            .map(|(empresa, r)| match r {
                Ok(impuestos) => ImpuestosEmpresa {
                    total_a_ingresar: impuestos.iter().filter(|i| i.aplica).map(|i| i.a_ingresar).sum(),
                    empresa,
                    impuestos,
                    error: None,
                },
                Err(e) => ImpuestosEmpresa { empresa, impuestos: vec![], total_a_ingresar: Decimal::ZERO, error: Some(texto_error(&e)) },
            })
            .collect();
        Ok(InformeImpuestos {
            periodo,
            con_importe: empresas.iter().filter(|e| e.impuestos.iter().any(|i| i.aplica && i.con_importe)).count(),
            con_error: empresas.iter().filter(|e| e.error.is_some()).count(),
            empresas,
        })
    }
}
