//! Envío de los registros de facturación Veri*factu a la AEAT.
//!
//! Garantías de seguridad (el certificado es una firma legal):
//! - el entorno por omisión es **pruebas**; el envío a producción está bloqueado
//!   ([`PRODUCCION_HABILITADA`]) hasta que se habilite de forma expresa;
//! - solo se usa el certificado elegido por la empresa y solo si es de su titular (persona o
//!   entidad representada) y está vigente; si la empresa tiene un **representante** (gestoría), el
//!   certificado debe ser el del representante y el mensaje lo declara en la cabecera;
//! - se respeta el tiempo de espera entre envíos que indica la AEAT;
//! - nunca se reenvía lo que la AEAT ya tiene (aceptado, aunque sea con errores).

use std::sync::Arc;

use factora_core::envio_aeat::{
    DecisionEnvio, ESPERA_INICIAL, EntornoAeat, EntradaDecision, EnvioAeat, ErrorRespuesta, EstadoEnvio, EstadoRegistroAeat, FiltroEnvios, PaginaEnvios, RespuestaEnvio,
    SituacionRegistro, decidir, fallos_seguidos, interpretar_respuesta, segundos_de_espera,
};
use factora_core::verifactu::{RegistroFacturacion, TipoRegistro, registro_repetido};
use factora_core::verifactu_xml::{
    Cabecera, DatosAlta, DatosEnvio, IdFactura, IdPersona, MAXIMO_REGISTROS_POR_ENVIO, MarcasAnulacion, Persona, SistemaInformatico,
    SubsanacionAlta, envio_xml, sobre_soap,
};
use serde::{Deserialize, Serialize};

use factora_core::certificado::EstadoCertificado;
use factora_core::configuracion::{Configuracion, RepresentanteAeat};
use factora_core::validacion::ErrorCampo;

use crate::certificados::{GestorCertificados, Identidad};
use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reloj::Reloj;
use crate::{RepositorioConfiguracion, RepositorioEmpresa, RepositorioVerifactu};

/// Interruptor de seguridad: mientras sea `false`, ninguna orden envía a producción.
pub const PRODUCCION_HABILITADA: bool = false;

/// Quién figura como fabricante del programa en cada registro (y en la declaración responsable).
/// **Provisional**: son los datos de la persona que desarrolla Factora; hay que sustituirlos por
/// los de la entidad que lo comercialice.
pub const FABRICANTE_NOMBRE: &str = "FABRICANTE DE EJEMPLO";
pub const FABRICANTE_NIF: &str = "12345671F";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FabricanteSif {
    pub nombre: String,
    pub nif: String,
}

impl Default for FabricanteSif {
    fn default() -> Self {
        Self { nombre: FABRICANTE_NOMBRE.into(), nif: FABRICANTE_NIF.into() }
    }
}

/// Registro pendiente con los datos para enviarlo (`None` en los anteriores a este módulo).
#[derive(Debug, Clone, PartialEq)]
pub struct RegistroParaEnviar {
    pub registro: RegistroFacturacion,
    pub datos: Option<DatosEnvio>,
}

/// Puerto: envíos hechos a la AEAT y situación de cada registro.
pub trait RepositorioEnviosAeat: Send + Sync {
    /// Registros sin situación en el entorno, en el orden de la cadena.
    fn pendientes(&self, entorno: EntornoAeat, limite: usize) -> Result<Vec<RegistroParaEnviar>, ErrorRepositorio>;
    /// Guarda el envío (poniéndole el id) y la situación de los registros que contestó la AEAT,
    /// todo junto.
    fn anotar_envio(&self, envio: &mut EnvioAeat, situaciones: &mut [SituacionRegistro]) -> Result<(), ErrorRepositorio>;
    fn ultimo_envio(&self, entorno: EntornoAeat) -> Result<Option<EnvioAeat>, ErrorRepositorio>;
    /// Los más recientes primero.
    fn envios(&self, entorno: EntornoAeat, limite: usize) -> Result<Vec<EnvioAeat>, ErrorRepositorio>;
    fn situaciones(&self, entorno: EntornoAeat) -> Result<Vec<SituacionRegistro>, ErrorRepositorio>;
    /// Una página de envíos que cumplen el filtro, los más recientes primero.
    fn buscar_envios(&self, filtro: &FiltroEnvios) -> Result<PaginaEnvios, ErrorRepositorio>;
}

/// Puerto: transporte HTTPS con certificado de cliente.
pub trait ClienteAeat: Send + Sync {
    /// Envía el sobre SOAP a `url` autenticándose con la identidad; devuelve el cuerpo de la
    /// respuesta tal cual (también cuando es un `SOAPFault`). `Err` = no hubo respuesta.
    fn enviar(&self, url: &str, sobre: &str, identidad: &Identidad) -> Result<String, String>;
}

/// Resultado de un envío.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoEnvioAeat {
    pub envio: EnvioAeat,
    /// Lo que contestó la AEAT de cada registro.
    pub situaciones: Vec<SituacionRegistro>,
    /// Registros anteriores a Veri*factu, sin datos para enviar: no se envían.
    pub sin_datos: u32,
}

/// Lo que se enviaría, sin enviarlo.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct VistaPreviaEnvio {
    pub entorno: EntornoAeat,
    pub url: String,
    pub registros: u32,
    pub sin_datos: u32,
    /// Segundos que faltan para poder enviar (0 = ya se puede).
    pub espera: u32,
    /// Sobre SOAP completo (vacío si no hay nada que enviar).
    pub xml: String,
}

/// Un registro que la AEAT rechazó o aceptó con errores y que sigue sin corregir.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct RegistroConProblema {
    pub registro: RegistroFacturacion,
    pub situacion: SituacionRegistro,
    /// Se puede subsanar desde Factora (si no, hay que consultarlo con el asesor).
    pub subsanable: bool,
    /// Destinatario y descripción que lleva el registro, para corregirlos.
    pub destinatarios: Vec<Persona>,
    pub descripcion: Option<String>,
}

/// Qué se corrige del registro al subsanarlo (lo que no se indique se queda como estaba).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct CorreccionRegistro {
    pub descripcion: Option<String>,
    pub destinatario: Option<Persona>,
}

/// Cómo va el envío automático (para el aviso permanente de la interfaz).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EstadoEnvioAutomatico {
    pub entorno: EntornoAeat,
    pub activado: bool,
    /// Registros pendientes de remitir (con datos para enviar).
    pub pendientes: u32,
    pub decision: DecisionEnvio,
    /// Los últimos envíos han fallado: los siguientes irán marcados como incidencia técnica.
    pub incidencia: bool,
    pub ultimo_error: Option<String>,
    /// Registros que la AEAT rechazó o aceptó con errores y están por subsanar.
    pub por_subsanar: u32,
    /// Quien envía en nombre de la empresa, si tiene representante (el certificado es el suyo).
    pub representante: Option<RepresentanteAeat>,
}

/// Quién debe ser el titular del certificado con el que se envía.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Firmante {
    nombre: String,
    nif: String,
    /// Es el representante de la empresa, no la empresa.
    representante: bool,
}

impl Firmante {
    /// «de la empresa» o «del representante», para los mensajes.
    fn de_quien(&self) -> &'static str {
        if self.representante { "del representante" } else { "de la empresa" }
    }
}

/// Cómo está el certificado con el que enviaría una empresa (el suyo o el de su representante).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub enum SituacionCertificado {
    /// Este programa no puede enviar a la AEAT (sin almacén de certificados).
    NoDisponible,
    /// No hay certificado elegido.
    SinCertificado,
    /// El elegido ya no está en el almacén.
    NoEncontrado,
    Caducado,
    Futuro,
    /// No es del titular que hace falta (la empresa o su representante).
    Ajeno,
    /// Sirve, pero la contraseña no está en el llavero: no puede enviar solo.
    SinContrasena,
    /// Sirve y caduca pronto.
    CaducaPronto { dias: i64 },
    Vigente,
}

impl SituacionCertificado {
    /// El certificado, tal como está, impediría un envío o lo hará pronto.
    pub fn es_problema(self) -> bool {
        matches!(self, Self::NoEncontrado | Self::Caducado | Self::Futuro | Self::Ajeno | Self::CaducaPronto { .. })
    }
}

/// Todo lo que se sabe del envío de una empresa, sin enviar nada.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct SituacionEnvio {
    pub estado: EstadoEnvioAutomatico,
    pub certificado: SituacionCertificado,
    /// Titular del certificado elegido, si lo hay.
    pub titular_certificado: Option<String>,
    /// El envío más reciente en el entorno.
    pub ultimo_envio: Option<EnvioAeat>,
}

#[derive(Clone)]
pub struct ServicioEnvioAeat {
    repositorio: Arc<dyn RepositorioEnviosAeat>,
    registros: Arc<dyn RepositorioVerifactu>,
    empresa: Arc<dyn RepositorioEmpresa>,
    configuracion: Arc<dyn RepositorioConfiguracion>,
    reloj: Arc<dyn Reloj>,
    certificados: Option<GestorCertificados>,
    cliente: Option<Arc<dyn ClienteAeat>>,
    fabricante: FabricanteSif,
}

fn no_permitido(mensaje: impl Into<String>) -> ErrorApp {
    ErrorApp::NoPermitido { mensaje: mensaje.into() }
}

impl ServicioEnvioAeat {
    pub fn new(
        repositorio: Arc<dyn RepositorioEnviosAeat>,
        registros: Arc<dyn RepositorioVerifactu>,
        empresa: Arc<dyn RepositorioEmpresa>,
        configuracion: Arc<dyn RepositorioConfiguracion>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { repositorio, registros, empresa, configuracion, reloj, certificados: None, cliente: None, fabricante: FabricanteSif::default() }
    }

    pub fn con_certificados(self, certificados: GestorCertificados) -> Self {
        Self { certificados: Some(certificados), ..self }
    }

    pub fn con_cliente(self, cliente: Arc<dyn ClienteAeat>) -> Self {
        Self { cliente: Some(cliente), ..self }
    }

    pub fn con_fabricante(self, fabricante: FabricanteSif) -> Self {
        Self { fabricante, ..self }
    }

    pub fn envios(&self, entorno: EntornoAeat, limite: usize) -> Result<Vec<EnvioAeat>, ErrorApp> {
        Ok(self.repositorio.envios(entorno, limite)?)
    }

    /// «Envíos hechos»: página filtrada por estado, con el total que cumple el filtro.
    pub fn buscar_envios(&self, filtro: &FiltroEnvios) -> Result<PaginaEnvios, ErrorApp> {
        Ok(self.repositorio.buscar_envios(filtro)?)
    }

    pub fn situaciones(&self, entorno: EntornoAeat) -> Result<Vec<SituacionRegistro>, ErrorApp> {
        Ok(self.repositorio.situaciones(entorno)?)
    }

    fn fallos_seguidos(&self, entorno: EntornoAeat) -> Result<u32, ErrorApp> {
        Ok(fallos_seguidos(&self.repositorio.envios(entorno, 24)?))
    }

    /// Quién debe firmar: el representante de la empresa, si lo tiene, o la propia empresa.
    fn firmante(&self) -> Result<(Firmante, Configuracion), ErrorApp> {
        let empresa = self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })?;
        let configuracion = self.configuracion.obtener_configuracion()?.unwrap_or_default();
        let firmante = match &configuracion.representante_aeat {
            Some(r) => Firmante { nombre: r.nombre.clone(), nif: r.nif.clone(), representante: true },
            None => Firmante { nombre: empresa.nombre, nif: empresa.nif, representante: false },
        };
        Ok((firmante, configuracion))
    }

    /// Cómo está el certificado de la empresa (o de su representante) para enviar.
    pub fn situacion_certificado(&self) -> Result<SituacionCertificado, ErrorApp> {
        Ok(self.certificado_y_titular()?.0)
    }

    fn certificado_y_titular(&self) -> Result<(SituacionCertificado, Option<String>), ErrorApp> {
        let (firmante, configuracion) = self.firmante()?;
        let (Some(certificados), Some(_)) = (&self.certificados, &self.cliente) else { return Ok((SituacionCertificado::NoDisponible, None)) };
        let Some(huella) = configuracion.certificado else { return Ok((SituacionCertificado::SinCertificado, None)) };
        let Ok(certificado) = certificados.obtener(&huella) else { return Ok((SituacionCertificado::NoEncontrado, None)) };
        let titular = Some(certificado.datos.titular.clone());
        let situacion = match certificado.estado {
            EstadoCertificado::Caducado => SituacionCertificado::Caducado,
            EstadoCertificado::Futuro => SituacionCertificado::Futuro,
            _ if !certificado.datos.sirve_para(&firmante.nif) => SituacionCertificado::Ajeno,
            _ if !certificado.clave_guardada => SituacionCertificado::SinContrasena,
            EstadoCertificado::CaducaPronto { dias } => SituacionCertificado::CaducaPronto { dias },
            EstadoCertificado::Vigente => SituacionCertificado::Vigente,
        };
        Ok((situacion, titular))
    }

    /// Por qué no se puede enviar solo con el certificado (`None` = se puede).
    fn bloqueo_automatico(&self) -> Result<Option<String>, ErrorApp> {
        let (firmante, _) = self.firmante()?;
        let quien = firmante.de_quien();
        Ok(match self.situacion_certificado()? {
            SituacionCertificado::NoDisponible => Some("el envío a la AEAT no está disponible en este programa".into()),
            SituacionCertificado::SinCertificado => Some("la empresa no tiene certificado: elígelo en Utilidades → Certificados".into()),
            SituacionCertificado::NoEncontrado => Some(format!("el certificado {quien} ya no está en el almacén")),
            SituacionCertificado::Caducado => Some(format!("el certificado {quien} está caducado")),
            SituacionCertificado::Futuro => Some(format!("el certificado {quien} todavía no es válido")),
            SituacionCertificado::Ajeno if firmante.representante => {
                Some(format!("el certificado no es del representante {} ({}): elige el suyo", firmante.nombre, firmante.nif))
            }
            SituacionCertificado::Ajeno => Some(format!("el certificado no es de {} ({})", firmante.nombre, firmante.nif)),
            SituacionCertificado::SinContrasena => {
                Some("la contraseña del certificado no está recordada en el llavero: sin ella no se puede enviar solo".to_string())
            }
            SituacionCertificado::CaducaPronto { .. } | SituacionCertificado::Vigente => None,
        })
    }

    /// Todo lo que se sabe del envío de la empresa (estado, certificado, último envío) sin enviar nada.
    pub fn situacion(&self, entorno: EntornoAeat) -> Result<SituacionEnvio, ErrorApp> {
        let estado = self.estado_automatico(entorno)?;
        let (certificado, titular_certificado) = self.certificado_y_titular()?;
        Ok(SituacionEnvio { estado, certificado, titular_certificado, ultimo_envio: self.repositorio.ultimo_envio(entorno)? })
    }

    /// Estado del envío automático sin enviar nada.
    pub fn estado_automatico(&self, entorno: EntornoAeat) -> Result<EstadoEnvioAutomatico, ErrorApp> {
        let configuracion = self.configuracion.obtener_configuracion()?.unwrap_or_default();
        let activado = configuracion.envio_automatico_aeat;
        let (listos, _) = self.preparar(entorno, MAXIMO_REGISTROS_POR_ENVIO)?;
        let envios = self.repositorio.envios(entorno, 24)?;
        let fallos = fallos_seguidos(&envios);
        let decision = decidir(&EntradaDecision {
            activado,
            pendientes: listos.len(),
            bloqueo: if listos.is_empty() || !activado { None } else { self.bloqueo_automatico()? },
            ultimo: envios.first(),
            fallos_seguidos: fallos,
            ahora: self.reloj.ahora(),
        });
        Ok(EstadoEnvioAutomatico {
            entorno,
            activado,
            pendientes: listos.len() as u32,
            decision,
            incidencia: fallos > 0,
            ultimo_error: envios.first().and_then(|e| e.error.clone()),
            por_subsanar: self.registros_con_problemas(entorno)?.iter().filter(|p| p.subsanable).count() as u32,
            representante: configuracion.representante_aeat,
        })
    }

    /// Un paso del envío automático: si está activado y toca (control de flujo y reintentos),
    /// envía los pendientes con la contraseña recordada. Lo llama un temporizador del adaptador
    /// cada pocos segundos; es barato cuando no hay nada que hacer.
    pub fn automatico(&self, entorno: EntornoAeat) -> Result<EstadoEnvioAutomatico, ErrorApp> {
        Ok(self.automatico_con_envio(entorno)?.0)
    }

    /// Como [`Self::automatico`], pero devuelve también el envío que se haya hecho en este paso.
    pub fn automatico_con_envio(&self, entorno: EntornoAeat) -> Result<(EstadoEnvioAutomatico, Option<ResultadoEnvioAeat>), ErrorApp> {
        let estado = self.estado_automatico(entorno)?;
        if estado.decision == DecisionEnvio::Enviar {
            // Un fallo (sin red, rechazo…) queda anotado en el envío y se reflejará en el estado.
            let enviado = self.enviar_pendientes(entorno, MAXIMO_REGISTROS_POR_ENVIO, None).ok();
            return Ok((self.estado_automatico(entorno)?, enviado));
        }
        Ok((estado, None))
    }

    fn sistema(&self, codigo_empresa: &str) -> SistemaInformatico {
        SistemaInformatico {
            fabricante_nombre: self.fabricante.nombre.clone(),
            fabricante_nif: self.fabricante.nif.clone(),
            nombre: crate::declaracion::SISTEMA_NOMBRE.into(),
            id: crate::declaracion::SISTEMA_CODIGO.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            numero_instalacion: format!("FACTORA-{codigo_empresa}"),
            solo_verifactu: true,
            multi_ot: false,
            multiples_ot: false,
        }
    }

    /// Registros que se enviarían (los que tienen datos) y cuántos se omiten por no tenerlos.
    fn preparar(&self, entorno: EntornoAeat, limite: usize) -> Result<(Vec<(RegistroFacturacion, DatosEnvio)>, u32), ErrorApp> {
        let limite = limite.clamp(1, MAXIMO_REGISTROS_POR_ENVIO);
        let (mut listos, mut sin_datos) = (Vec::new(), 0);
        for p in self.repositorio.pendientes(entorno, MAXIMO_REGISTROS_POR_ENVIO)? {
            match p.datos {
                Some(datos) if listos.len() < limite => listos.push((p.registro, datos)),
                Some(_) => {}
                None => sin_datos += 1,
            }
        }
        self.marcar_anulaciones(entorno, &mut listos)?;
        Ok((listos, sin_datos))
    }

    /// Una anulación de una factura que no está registrada en la AEAT (su alta se rechazó o nunca se
    /// envió) se presenta como «anulación sin registro previo» (apartado 9.2.3 del documento técnico).
    fn marcar_anulaciones(&self, entorno: EntornoAeat, listos: &mut [(RegistroFacturacion, DatosEnvio)]) -> Result<(), ErrorApp> {
        if !listos.iter().any(|(r, d)| r.tipo == TipoRegistro::Anulacion && d.anulacion == MarcasAnulacion::default()) {
            return Ok(());
        }
        for i in 0..listos.len() {
            let (r, d) = &listos[i];
            if r.tipo != TipoRegistro::Anulacion || d.anulacion != MarcasAnulacion::default() {
                continue;
            }
            let clave = IdFactura::de_registro(r);
            let en_este_envio = listos[..i].iter().any(|(o, _)| o.tipo == TipoRegistro::Alta && IdFactura::de_registro(o) == clave);
            if !en_este_envio && !self.alta_registrada(entorno, &clave)? {
                listos[i].1.anulacion.sin_registro_previo = true;
            }
        }
        Ok(())
    }

    /// La AEAT tiene (aceptado, aunque con errores) el alta de esa factura en el entorno.
    fn alta_registrada(&self, entorno: EntornoAeat, clave: &IdFactura) -> Result<bool, ErrorApp> {
        let situaciones = self.repositorio.situaciones(entorno)?;
        let registros = self.registros.registros(None, None)?;
        Ok(registros.iter().any(|r| {
            r.tipo == TipoRegistro::Alta
                && IdFactura::de_registro(r) == *clave
                && situaciones.iter().any(|s| s.registro_id == r.id && s.estado.aceptado())
        }))
    }

    /// Registros que la AEAT rechazó o aceptó con errores y siguen sin corregir (no hay otro
    /// posterior de la misma factura que los sustituya).
    pub fn registros_con_problemas(&self, entorno: EntornoAeat) -> Result<Vec<RegistroConProblema>, ErrorApp> {
        let malas: Vec<SituacionRegistro> =
            self.repositorio.situaciones(entorno)?.into_iter().filter(|s| s.estado != EstadoRegistroAeat::Correcto).collect();
        if malas.is_empty() {
            return Ok(Vec::new());
        }
        let todos = self.registros.registros(None, None)?;
        let mut problemas = Vec::new();
        for situacion in malas {
            let Some(registro) = todos.iter().find(|r| r.id == situacion.registro_id) else { continue };
            let clave = IdFactura::de_registro(registro);
            let sustituido = todos.iter().any(|o| {
                o.id > registro.id
                    && IdFactura::de_registro(o) == clave
                    && (o.tipo == registro.tipo || (registro.tipo == TipoRegistro::Alta && o.tipo == TipoRegistro::Anulacion))
            });
            if sustituido {
                continue;
            }
            let datos = self.registros.datos_envio(registro.id)?;
            let subsanable = datos.is_some()
                && match registro.tipo {
                    TipoRegistro::Alta => true,
                    // Una anulación aceptada con errores no tiene un camino de subsanación definido.
                    TipoRegistro::Anulacion => situacion.estado == EstadoRegistroAeat::Incorrecto,
                };
            let alta = datos.and_then(|d| d.alta);
            problemas.push(RegistroConProblema {
                registro: registro.clone(),
                situacion,
                subsanable,
                destinatarios: alta.as_ref().map(|a| a.destinatarios.clone()).unwrap_or_default(),
                descripcion: alta.map(|a| a.descripcion),
            });
        }
        Ok(problemas)
    }

    /// Subsana un registro rechazado o aceptado con errores: genera un registro nuevo con la misma
    /// clave de factura, encadenado al último, con la corrección indicada, que queda pendiente de
    /// enviar (el original no se toca). Si el alta se rechazó va como «alta por rechazo»; si la
    /// AEAT lo tiene, como subsanación; una anulación rechazada se repite.
    pub fn subsanar(&self, entorno: EntornoAeat, registro_id: i64, correccion: CorreccionRegistro) -> Result<RegistroFacturacion, ErrorApp> {
        let problema = self
            .registros_con_problemas(entorno)?
            .into_iter()
            .find(|p| p.registro.id == registro_id)
            .ok_or_else(|| no_permitido("ese registro no tiene nada que subsanar: la AEAT lo aceptó o ya se subsanó"))?;
        if !problema.subsanable {
            return Err(no_permitido("este registro no se puede subsanar desde Factora: consúltalo con tu asesor"));
        }
        let original = problema.registro;
        let mut datos = self
            .registros
            .datos_envio(original.id)?
            .ok_or_else(|| no_permitido("el registro es anterior a Veri*factu y no tiene datos para reenviar"))?;
        match original.tipo {
            TipoRegistro::Alta => {
                let alta = datos.alta.as_mut().ok_or_else(|| no_permitido("el registro de alta no tiene datos para reenviar"))?;
                alta.subsanacion =
                    Some(if problema.situacion.estado == EstadoRegistroAeat::Incorrecto { SubsanacionAlta::PorRechazo } else { SubsanacionAlta::Existente });
                aplicar_correccion(alta, &correccion)?;
            }
            TipoRegistro::Anulacion => {
                if correccion != CorreccionRegistro::default() {
                    return Err(no_permitido("una anulación no tiene datos que corregir: se repite tal cual"));
                }
                let registrada = self.alta_registrada(entorno, &IdFactura::de_registro(&original))?;
                datos.anulacion = MarcasAnulacion { sin_registro_previo: !registrada, rechazo_previo: registrada };
            }
        }
        let reloj = self.reloj.clone();
        Ok(self.registros.anadir_registro_encadenado(&|anterior| {
            let nuevo = registro_repetido(&original, anterior, reloj.ahora());
            let mut d = datos.clone();
            d.anterior = anterior.map(IdFactura::de_registro);
            (nuevo, d)
        })?)
    }

    fn sobre(&self, listos: &[(RegistroFacturacion, DatosEnvio)], incidencia: bool) -> Result<String, ErrorApp> {
        let empresa = self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })?;
        let representante = self
            .configuracion
            .obtener_configuracion()?
            .unwrap_or_default()
            .representante_aeat
            .map(|r| Persona { nombre: r.nombre, id: IdPersona::Nif(r.nif) });
        let cabecera = Cabecera { nombre: empresa.nombre.clone(), nif: empresa.nif.clone(), incidencia, representante };
        let xml = envio_xml(&cabecera, listos, &self.sistema(&empresa.codigo)).map_err(|e| no_permitido(e.to_string()))?;
        Ok(sobre_soap(&xml))
    }

    /// Lo que se enviaría ahora, sin enviar nada ni tocar el certificado.
    pub fn vista_previa(&self, entorno: EntornoAeat, limite: usize) -> Result<VistaPreviaEnvio, ErrorApp> {
        let (listos, sin_datos) = self.preparar(entorno, limite)?;
        let espera = segundos_de_espera(self.repositorio.ultimo_envio(entorno)?.as_ref(), self.reloj.ahora());
        let xml = if listos.is_empty() { String::new() } else { self.sobre(&listos, false)? };
        Ok(VistaPreviaEnvio { entorno, url: entorno.url().into(), registros: listos.len() as u32, sin_datos, espera, xml })
    }

    /// Envía a la AEAT los registros pendientes (hasta `limite`, máximo 1.000). `clave` es la
    /// contraseña del certificado; sin ella se usa la recordada en el llavero.
    pub fn enviar_pendientes(&self, entorno: EntornoAeat, limite: usize, clave: Option<&str>) -> Result<ResultadoEnvioAeat, ErrorApp> {
        if entorno == EntornoAeat::Produccion && !PRODUCCION_HABILITADA {
            return Err(no_permitido(
                "el envío a producción está bloqueado en esta versión de Factora: solo se puede enviar al entorno de pruebas de la AEAT",
            ));
        }
        let certificados = self.certificados.as_ref().ok_or_else(|| no_permitido("no hay almacén de certificados disponible"))?;
        let cliente = self.cliente.as_ref().ok_or_else(|| no_permitido("el envío a la AEAT no está disponible en este programa"))?;
        let (firmante, configuracion) = self.firmante()?;
        let huella = configuracion
            .certificado
            .ok_or_else(|| no_permitido("la empresa no tiene certificado: elige uno en Utilidades → Certificados"))?;
        let espera = segundos_de_espera(self.repositorio.ultimo_envio(entorno)?.as_ref(), self.reloj.ahora());
        if espera > 0 {
            return Err(no_permitido(format!("la AEAT pide esperar entre envíos: faltan {espera} segundos")));
        }
        let (listos, sin_datos) = self.preparar(entorno, limite)?;
        if listos.is_empty() {
            return Err(no_permitido("no hay registros pendientes de enviar"));
        }
        let identidad = certificados.identidad(&huella, clave)?;
        if !identidad.datos.sirve_para(&firmante.nif) {
            let quien = if firmante.representante { "del representante " } else { "de " };
            return Err(no_permitido(format!(
                "el certificado de {} no es {quien}{} ({}): la AEAT no aceptaría el envío",
                identidad.datos.titular, firmante.nombre, firmante.nif
            )));
        }
        // Si el envío anterior falló, estos registros llegan retrasados por una incidencia técnica.
        let incidencia = self.fallos_seguidos(entorno)? > 0;
        let sobre = self.sobre(&listos, incidencia)?;
        let ahora = self.reloj.ahora();
        let mut envio = EnvioAeat {
            id: 0,
            entorno,
            fecha_hora: ahora,
            registros: listos.len() as u32,
            estado: None,
            csv: None,
            tiempo_espera: ESPERA_INICIAL,
            error: None,
        };
        let mut situaciones = Vec::new();
        match cliente.enviar(entorno.url(), &sobre, &identidad) {
            Err(e) => envio.error = Some(format!("no se pudo conectar con la AEAT: {e}")),
            Ok(cuerpo) => match interpretar_respuesta(&cuerpo) {
                Err(e @ ErrorRespuesta::Rechazo { .. }) => {
                    envio.estado = Some(EstadoEnvio::Incorrecto);
                    envio.error = Some(e.to_string());
                }
                Err(e) => envio.error = Some(e.to_string()),
                Ok(respuesta) => {
                    situaciones = situaciones_de(&listos, &respuesta, entorno);
                    envio.estado = Some(respuesta.estado);
                    envio.csv = respuesta.csv;
                    envio.tiempo_espera = respuesta.tiempo_espera;
                }
            },
        }
        self.repositorio.anotar_envio(&mut envio, &mut situaciones)?;
        Ok(ResultadoEnvioAeat { envio, situaciones, sin_datos })
    }
}

/// Aplica al alta lo que el usuario corrige (destinatario y descripción), validándolo.
fn aplicar_correccion(alta: &mut DatosAlta, c: &CorreccionRegistro) -> Result<(), ErrorApp> {
    let error = |campo: &'static str, mensaje: &str| ErrorApp::Validacion { errores: vec![ErrorCampo { campo, mensaje: mensaje.into() }] };
    if let Some(d) = &c.descripcion {
        let d = d.trim();
        if d.is_empty() || d.chars().count() > 500 {
            return Err(error("descripcion", "la descripción de la operación es obligatoria y admite hasta 500 caracteres"));
        }
        alta.descripcion = d.to_string();
    }
    if let Some(p) = &c.destinatario {
        let nombre = p.nombre.trim();
        if nombre.is_empty() || nombre.chars().count() > 120 {
            return Err(error("destinatario", "el nombre del destinatario es obligatorio y admite hasta 120 caracteres"));
        }
        let id = match &p.id {
            IdPersona::Nif(nif) => {
                let (nif, _) = factora_core::nif::validar(nif).map_err(|e| error("destinatario", &e.to_string()))?;
                IdPersona::Nif(nif)
            }
            otro @ IdPersona::Otro { id, .. } if !id.trim().is_empty() => otro.clone(),
            IdPersona::Otro { .. } => return Err(error("destinatario", "falta el identificador del destinatario")),
        };
        alta.destinatarios = vec![Persona { nombre: nombre.to_string(), id }];
    }
    Ok(())
}

/// Empareja cada línea de la respuesta con el registro enviado (factura y tipo de operación).
fn situaciones_de(listos: &[(RegistroFacturacion, DatosEnvio)], respuesta: &RespuestaEnvio, entorno: EntornoAeat) -> Vec<SituacionRegistro> {
    respuesta
        .lineas
        .iter()
        .filter_map(|l| {
            let (r, _) = listos.iter().find(|(r, _)| {
                IdFactura::de_registro(r) == l.id
                    && match r.tipo {
                        TipoRegistro::Alta => l.operacion.eq_ignore_ascii_case("Alta"),
                        TipoRegistro::Anulacion => l.operacion.eq_ignore_ascii_case("Anulacion"),
                    }
            })?;
            Some(SituacionRegistro {
                registro_id: r.id,
                entorno,
                envio_id: 0,
                estado: l.estado,
                codigo_error: l.codigo_error,
                descripcion_error: l.descripcion_error.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use chrono::{DateTime, Duration, FixedOffset, NaiveDate};
    use factora_core::cliente::DatosCliente;
    use factora_core::documento::{DatosDocumento, Linea, Tercero, TipoDocumento};
    use factora_core::empresa::DatosEmpresa;
    use factora_core::verifactu::TipoRegistro;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::certificados::falsos::{ArchivoEnMemoria, LectorFalso, LlaveroEnMemoria};
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, Reloj};

    /// Reloj que se mueve a mano.
    struct RelojManual(Mutex<DateTime<FixedOffset>>);

    impl Reloj for RelojManual {
        fn hoy(&self) -> NaiveDate {
            self.0.lock().unwrap().date_naive()
        }
        fn ahora(&self) -> DateTime<FixedOffset> {
            *self.0.lock().unwrap()
        }
    }

    /// Cliente falso: guarda lo que recibe y contesta lo que se le diga.
    #[derive(Default)]
    struct ClienteFalso {
        respuesta: Mutex<Option<Result<String, String>>>,
        recibido: Mutex<Vec<(String, String, String)>>,
    }

    impl ClienteAeat for ClienteFalso {
        fn enviar(&self, url: &str, sobre: &str, identidad: &Identidad) -> Result<String, String> {
            self.recibido.lock().unwrap().push((url.into(), sobre.into(), identidad.datos.titular.clone()));
            self.respuesta.lock().unwrap().clone().expect("respuesta preparada")
        }
    }

    struct Entorno {
        app: Aplicacion,
        cliente: Arc<ClienteFalso>,
        reloj: Arc<RelojManual>,
        certificados: GestorCertificados,
    }

    fn entorno() -> Entorno {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos
            .guardar_empresa(&DatosEmpresa { codigo: "00001".into(), nombre: "ACME SL".into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() })
            .unwrap();
        let reloj = Arc::new(RelojManual(Mutex::new(DateTime::parse_from_rfc3339("2026-10-22T12:00:00+02:00").unwrap())));
        let certificados =
            GestorCertificados::new(Arc::new(LectorFalso), Arc::new(ArchivoEnMemoria::default()), Arc::new(LlaveroEnMemoria::default()), reloj.clone());
        let cliente = Arc::new(ClienteFalso::default());
        let app = Aplicacion::con_reloj(repos, reloj.clone()).con_envio_aeat(certificados.clone(), cliente.clone());
        app.clientes.crear(DatosCliente { nombre: "Cliente 1".into(), nif: "75546719E".into(), ..Default::default() }).unwrap();
        Entorno { app, cliente, reloj, certificados }
    }

    fn emitir(app: &Aplicacion, precio: rust_decimal::Decimal) {
        let mut d = DatosDocumento::nuevo(TipoDocumento::Factura, NaiveDate::from_ymd_opt(2026, 10, 22).unwrap());
        d.tercero = Tercero { id: Some(1), ..Default::default() };
        d.lineas = vec![Linea { descripcion: "Servicio".into(), cantidad: dec!(1), precio, iva: dec!(21), ..Default::default() }];
        app.documentos.crear(d, true).unwrap();
    }

    /// Certificado «aa» (titular 12345671F, caduca en `fin`) elegido por la empresa.
    fn elegir_certificado(e: &Entorno, fin: i32) {
        e.certificados.importar(format!("aa:clave:{fin}").as_bytes(), "clave", true).unwrap();
        let mut c = e.app.configuracion.obtener().unwrap();
        c.certificado = Some("aa".into());
        e.app.configuracion.actualizar(c).unwrap();
    }

    fn respuesta_correcta(app: &Aplicacion, estado_registro: &str) -> String {
        let lineas: String = app
            .verifactu
            .registros(None, None)
            .unwrap()
            .iter()
            .map(|r| {
                format!(
                    "<R:RespuestaLinea><R:IDFactura><S:IDEmisorFactura>{}</S:IDEmisorFactura><S:NumSerieFactura>{}</S:NumSerieFactura><S:FechaExpedicionFactura>22-10-2026</S:FechaExpedicionFactura></R:IDFactura><R:Operacion><S:TipoOperacion>Alta</S:TipoOperacion></R:Operacion><R:EstadoRegistro>{estado_registro}</R:EstadoRegistro></R:RespuestaLinea>",
                    r.nif_emisor, r.num_serie
                )
            })
            .collect();
        format!(
            "<env:Envelope xmlns:env=\"http://schemas.xmlsoap.org/soap/envelope/\"><env:Body><R:RespuestaRegFactuSistemaFacturacion xmlns:R=\"r\" xmlns:S=\"s\"><R:CSV>CSV123</R:CSV><R:TiempoEsperaEnvio>90</R:TiempoEsperaEnvio><R:EstadoEnvio>Correcto</R:EstadoEnvio>{lineas}</R:RespuestaRegFactuSistemaFacturacion></env:Body></env:Envelope>"
        )
    }

    fn mensaje(e: ErrorApp) -> String {
        match e {
            ErrorApp::NoPermitido { mensaje } => mensaje,
            otro => panic!("se esperaba NoPermitido: {otro:?}"),
        }
    }

    #[test]
    fn envia_a_pruebas_guarda_la_situacion_y_respeta_la_espera() {
        let e = entorno();
        emitir(&e.app, dec!(100));
        emitir(&e.app, dec!(50));
        elegir_certificado(&e, 2028);

        let previa = e.app.envio_aeat.vista_previa(EntornoAeat::Pruebas, 1000).unwrap();
        assert_eq!((previa.registros, previa.sin_datos, previa.espera), (2, 0, 0));
        assert!(previa.url.starts_with("https://prewww1.aeat.es/") && previa.xml.contains("<sum1:PrimerRegistro>S</sum1:PrimerRegistro>"));
        assert!(e.cliente.recibido.lock().unwrap().is_empty(), "la vista previa no envía");

        *e.cliente.respuesta.lock().unwrap() = Some(Ok(respuesta_correcta(&e.app, "Correcto")));
        let r = e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1000, None).unwrap();
        assert_eq!((r.envio.registros, r.envio.csv.as_deref(), r.envio.tiempo_espera), (2, Some("CSV123"), 90));
        assert_eq!(r.situaciones.len(), 2);
        assert!(r.situaciones.iter().all(|s| s.estado == factora_core::envio_aeat::EstadoRegistroAeat::Correcto && s.envio_id == r.envio.id));
        {
            let recibido = e.cliente.recibido.lock().unwrap();
            assert_eq!(recibido.len(), 1);
            assert_eq!(recibido[0].0, EntornoAeat::Pruebas.url());
            assert!(recibido[0].1.starts_with("<?xml") && recibido[0].1.contains("<sum:RegFactuSistemaFacturacion") && recibido[0].1.contains("ACME SL"));
            assert_eq!(recibido[0].2, "TITULAR aa");
        }

        // Lo enviado ya no está pendiente; con una factura nueva hay que esperar los 90 s.
        assert_eq!(e.app.envio_aeat.vista_previa(EntornoAeat::Pruebas, 1000).unwrap().registros, 0);
        emitir(&e.app, dec!(10));
        let espera = mensaje(e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1000, None).unwrap_err());
        assert!(espera.contains("faltan 90 segundos"), "{espera}");
        *e.reloj.0.lock().unwrap() += Duration::seconds(91);
        *e.cliente.respuesta.lock().unwrap() = Some(Ok(respuesta_correcta(&e.app, "AceptadoConErrores")));
        let segundo = e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1000, None).unwrap();
        assert_eq!(segundo.envio.registros, 1);
        // Con el límite pedido solo se envía el primero.
        assert_eq!(e.app.envio_aeat.envios(EntornoAeat::Pruebas, 10).unwrap().len(), 2);
        assert_eq!(e.app.envio_aeat.situaciones(EntornoAeat::Pruebas).unwrap().len(), 3);
        // En producción no hay nada enviado.
        assert!(e.app.envio_aeat.situaciones(EntornoAeat::Produccion).unwrap().is_empty());
    }

    #[test]
    fn produccion_esta_bloqueada_y_se_exige_un_certificado_valido_de_la_empresa() {
        let e = entorno();
        emitir(&e.app, dec!(100));
        *e.cliente.respuesta.lock().unwrap() = Some(Ok(String::new()));
        let bloqueo = mensaje(e.app.envio_aeat.enviar_pendientes(EntornoAeat::Produccion, 1, Some("x")).unwrap_err());
        assert!(bloqueo.contains("producción está bloqueado"), "{bloqueo}");

        let sin_certificado = mensaje(e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1, None).unwrap_err());
        assert!(sin_certificado.contains("no tiene certificado"), "{sin_certificado}");

        // Caducado: no se usa.
        elegir_certificado(&e, 2023);
        let caducado = mensaje(e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1, Some("clave")).unwrap_err());
        assert!(caducado.contains("no es válido hoy"), "{caducado}");

        // De otra persona: tampoco.
        let mut empresa = e.app.empresa.obtener().unwrap();
        empresa.nif = "B12345674".into();
        e.app.empresa.actualizar(empresa).unwrap();
        e.certificados.importar(b"bb:clave:2030", "clave", false).unwrap();
        let mut c = e.app.configuracion.obtener().unwrap();
        c.certificado = Some("bb".into());
        e.app.configuracion.actualizar(c).unwrap();
        let ajeno = mensaje(e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1, Some("clave")).unwrap_err());
        assert!(ajeno.contains("no es de ACME SL"), "{ajeno}");
        assert!(e.cliente.recibido.lock().unwrap().is_empty(), "no se llegó a conectar");
    }

    #[test]
    fn fallos_de_conexion_y_rechazos_se_anotan_sin_dar_nada_por_enviado() {
        let e = entorno();
        emitir(&e.app, dec!(100));
        elegir_certificado(&e, 2028);

        *e.cliente.respuesta.lock().unwrap() = Some(Err("tiempo de espera agotado".into()));
        let r = e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1000, None).unwrap();
        assert_eq!(r.envio.estado, None);
        assert!(r.envio.error.as_deref().unwrap().contains("tiempo de espera agotado") && r.situaciones.is_empty());
        assert_eq!(e.app.envio_aeat.vista_previa(EntornoAeat::Pruebas, 1000).unwrap().registros, 1, "sigue pendiente");

        *e.reloj.0.lock().unwrap() += Duration::seconds(61);
        let fallo = "<env:Envelope xmlns:env=\"http://schemas.xmlsoap.org/soap/envelope/\"><env:Body><env:Fault><faultstring>Codigo[4104].El NIF del titular en la cabecera no está identificado.</faultstring></env:Fault></env:Body></env:Envelope>";
        *e.cliente.respuesta.lock().unwrap() = Some(Ok(fallo.into()));
        let r = e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1000, None).unwrap();
        assert_eq!(r.envio.estado, Some(EstadoEnvio::Incorrecto));
        assert!(r.envio.error.as_deref().unwrap().contains("4104"));
        assert_eq!(e.app.envio_aeat.vista_previa(EntornoAeat::Pruebas, 1000).unwrap().registros, 1, "el rechazo completo no da nada por enviado");
        assert_eq!(e.app.envio_aeat.envios(EntornoAeat::Pruebas, 10).unwrap().len(), 2);
    }

    fn activar_automatico(e: &Entorno) {
        let mut c = e.app.configuracion.obtener().unwrap();
        c.envio_automatico_aeat = true;
        e.app.configuracion.actualizar(c).unwrap();
    }

    fn decision(e: &Entorno) -> DecisionEnvio {
        e.app.envio_aeat.estado_automatico(EntornoAeat::Pruebas).unwrap().decision
    }

    #[test]
    fn el_envio_automatico_esta_apagado_hasta_que_se_activa() {
        let e = entorno();
        emitir(&e.app, dec!(100));
        elegir_certificado(&e, 2028);
        let estado = e.app.envio_aeat.automatico(EntornoAeat::Pruebas).unwrap();
        assert_eq!((estado.activado, estado.pendientes, estado.decision), (false, 1, DecisionEnvio::Desactivado));
        assert!(e.cliente.recibido.lock().unwrap().is_empty(), "apagado: no envía nada");
    }

    #[test]
    fn envia_solo_respeta_la_espera_y_agrupa_lo_que_se_emite_mientras_tanto() {
        let e = entorno();
        elegir_certificado(&e, 2028);
        activar_automatico(&e);
        assert_eq!(decision(&e), DecisionEnvio::AlDia);

        emitir(&e.app, dec!(100));
        *e.cliente.respuesta.lock().unwrap() = Some(Ok(respuesta_correcta(&e.app, "Correcto")));
        let estado = e.app.envio_aeat.automatico(EntornoAeat::Pruebas).unwrap();
        assert_eq!((estado.pendientes, estado.decision, estado.incidencia), (0, DecisionEnvio::AlDia, false));
        assert_eq!(e.cliente.recibido.lock().unwrap().len(), 1);

        // Dos facturas más dentro de la espera de 90 s: no se envía nada todavía.
        emitir(&e.app, dec!(50));
        emitir(&e.app, dec!(10));
        *e.reloj.0.lock().unwrap() += Duration::seconds(30);
        let estado = e.app.envio_aeat.automatico(EntornoAeat::Pruebas).unwrap();
        assert_eq!((estado.pendientes, estado.decision), (2, DecisionEnvio::Esperar { segundos: 60 }));
        assert_eq!(e.cliente.recibido.lock().unwrap().len(), 1);

        // Pasada la espera salen las dos juntas.
        *e.reloj.0.lock().unwrap() += Duration::seconds(61);
        *e.cliente.respuesta.lock().unwrap() = Some(Ok(respuesta_correcta(&e.app, "Correcto")));
        let estado = e.app.envio_aeat.automatico(EntornoAeat::Pruebas).unwrap();
        assert_eq!((estado.pendientes, estado.decision), (0, DecisionEnvio::AlDia));
        let recibido = e.cliente.recibido.lock().unwrap();
        assert_eq!(recibido.len(), 2);
        assert_eq!(recibido[1].1.matches("<sum:RegistroFactura>").count(), 2);
        assert!(!recibido[1].1.contains("Incidencia"), "sin incidencia si el envío anterior fue bien");
    }

    #[test]
    fn tras_un_fallo_reintenta_con_espera_creciente_y_marca_la_incidencia() {
        let e = entorno();
        elegir_certificado(&e, 2028);
        activar_automatico(&e);
        emitir(&e.app, dec!(100));

        *e.cliente.respuesta.lock().unwrap() = Some(Err("sin red".into()));
        let estado = e.app.envio_aeat.automatico(EntornoAeat::Pruebas).unwrap();
        assert!(estado.incidencia && estado.ultimo_error.as_deref().unwrap().contains("sin red"));
        assert_eq!((estado.pendientes, estado.decision), (1, DecisionEnvio::Esperar { segundos: 60 }));

        // Otro fallo a los 61 s: la siguiente espera es de 2 minutos.
        *e.reloj.0.lock().unwrap() += Duration::seconds(61);
        let estado = e.app.envio_aeat.automatico(EntornoAeat::Pruebas).unwrap();
        assert_eq!(estado.decision, DecisionEnvio::Esperar { segundos: 120 });
        assert_eq!(e.cliente.recibido.lock().unwrap().len(), 2);

        // A los 121 s vuelve la conexión: sale marcado como incidencia técnica y se normaliza.
        *e.reloj.0.lock().unwrap() += Duration::seconds(121);
        *e.cliente.respuesta.lock().unwrap() = Some(Ok(respuesta_correcta(&e.app, "Correcto")));
        let estado = e.app.envio_aeat.automatico(EntornoAeat::Pruebas).unwrap();
        assert_eq!((estado.pendientes, estado.incidencia, estado.decision), (0, false, DecisionEnvio::AlDia));
        let recibido = e.cliente.recibido.lock().unwrap();
        assert_eq!(recibido.len(), 3);
        assert!(recibido[2].1.contains("<sum1:RemisionVoluntaria><sum1:Incidencia>S</sum1:Incidencia></sum1:RemisionVoluntaria>"), "{}", recibido[2].1);
        assert!(!recibido[0].1.contains("Incidencia"));
    }

    #[test]
    fn sin_contrasena_recordada_o_con_certificado_ajeno_avisa_y_no_envia() {
        let e = entorno();
        emitir(&e.app, dec!(100));
        activar_automatico(&e);
        let motivo = |e: &Entorno| match decision(e) {
            DecisionEnvio::Bloqueado { motivo } => motivo,
            otra => panic!("se esperaba un bloqueo: {otra:?}"),
        };
        assert!(motivo(&e).contains("no tiene certificado"));

        // Certificado sin contraseña recordada.
        e.certificados.importar(b"aa:clave:2028", "clave", false).unwrap();
        let mut c = e.app.configuracion.obtener().unwrap();
        c.certificado = Some("aa".into());
        e.app.configuracion.actualizar(c).unwrap();
        assert!(motivo(&e).contains("contraseña del certificado no está recordada"));
        // Caducado.
        e.certificados.importar(b"aa:clave:2023", "clave", true).unwrap();
        assert!(motivo(&e).contains("caducado"));
        // De otra empresa.
        e.certificados.importar(b"aa:clave:2028", "clave", true).unwrap();
        let mut empresa = e.app.empresa.obtener().unwrap();
        empresa.nif = "B12345674".into();
        e.app.empresa.actualizar(empresa).unwrap();
        assert!(motivo(&e).contains("no es de ACME SL"));

        let estado = e.app.envio_aeat.automatico(EntornoAeat::Pruebas).unwrap();
        assert_eq!(estado.pendientes, 1);
        assert!(e.cliente.recibido.lock().unwrap().is_empty());
    }

    /// Respuesta de la AEAT con el estado que se diga de cada registro enviado (por id de registro).
    fn respuesta_de(app: &Aplicacion, estados: &[(i64, &str)]) -> String {
        let registros = app.verifactu.registros(None, None).unwrap();
        let lineas: String = estados
            .iter()
            .map(|(id, estado)| {
                let r = registros.iter().find(|r| r.id == *id).unwrap();
                let (operacion, error) = (
                    if r.tipo == TipoRegistro::Alta { "Alta" } else { "Anulacion" },
                    if *estado == "Correcto" { String::new() } else { "<R:CodigoErrorRegistro>1100</R:CodigoErrorRegistro><R:DescripcionErrorRegistro>NIF no identificado</R:DescripcionErrorRegistro>".into() },
                );
                format!(
                    "<R:RespuestaLinea><R:IDFactura><S:IDEmisorFactura>{}</S:IDEmisorFactura><S:NumSerieFactura>{}</S:NumSerieFactura><S:FechaExpedicionFactura>22-10-2026</S:FechaExpedicionFactura></R:IDFactura><R:Operacion><S:TipoOperacion>{operacion}</S:TipoOperacion></R:Operacion><R:EstadoRegistro>{estado}</R:EstadoRegistro>{error}</R:RespuestaLinea>",
                    r.nif_emisor, r.num_serie
                )
            })
            .collect();
        format!(
            "<env:Envelope xmlns:env=\"http://schemas.xmlsoap.org/soap/envelope/\"><env:Body><R:RespuestaRegFactuSistemaFacturacion xmlns:R=\"r\" xmlns:S=\"s\"><R:CSV>CSV</R:CSV><R:TiempoEsperaEnvio>60</R:TiempoEsperaEnvio><R:EstadoEnvio>ParcialmenteCorrecto</R:EstadoEnvio>{lineas}</R:RespuestaRegFactuSistemaFacturacion></env:Body></env:Envelope>"
        )
    }

    fn enviar(e: &Entorno, estados: &[(i64, &str)]) {
        *e.reloj.0.lock().unwrap() += Duration::seconds(61);
        *e.cliente.respuesta.lock().unwrap() = Some(Ok(respuesta_de(&e.app, estados)));
        e.app.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 1000, None).unwrap();
    }

    fn correccion(nif: &str) -> CorreccionRegistro {
        CorreccionRegistro {
            descripcion: Some("Servicio corregido".into()),
            destinatario: Some(Persona { nombre: "Cliente Corregido SL".into(), id: IdPersona::Nif(nif.into()) }),
        }
    }

    #[test]
    fn un_alta_rechazada_se_subsana_como_alta_por_rechazo_y_deja_de_estar_por_subsanar() {
        let e = entorno();
        elegir_certificado(&e, 2028);
        emitir(&e.app, dec!(100));
        emitir(&e.app, dec!(50));
        enviar(&e, &[(1, "Correcto"), (2, "Incorrecto")]);

        let problemas = e.app.envio_aeat.registros_con_problemas(EntornoAeat::Pruebas).unwrap();
        assert_eq!(problemas.len(), 1);
        assert_eq!((problemas[0].registro.id, problemas[0].subsanable), (2, true));
        assert_eq!(problemas[0].situacion.codigo_error, Some(1100));
        assert_eq!(problemas[0].destinatarios[0].nombre, "Cliente 1");
        assert_eq!(e.app.envio_aeat.estado_automatico(EntornoAeat::Pruebas).unwrap().por_subsanar, 1);

        // Un NIF mal escrito no se admite, y nada que no sea un problema se subsana.
        let mal = e.app.envio_aeat.subsanar(EntornoAeat::Pruebas, 2, correccion("123"));
        assert!(matches!(mal, Err(ErrorApp::Validacion { .. })), "{mal:?}");
        assert!(mensaje(e.app.envio_aeat.subsanar(EntornoAeat::Pruebas, 1, CorreccionRegistro::default()).unwrap_err()).contains("nada que subsanar"));

        let nuevo = e.app.envio_aeat.subsanar(EntornoAeat::Pruebas, 2, correccion("75546719e")).unwrap();
        assert_eq!((nuevo.id, nuevo.num_serie.as_str(), nuevo.huella_anterior.as_str()), (3, "2600002", e.app.verifactu.registros(None, None).unwrap()[1].huella.as_str()));
        assert!(e.app.verifactu.verificar().unwrap().is_empty(), "la cadena sigue íntegra");
        // El original no se toca y el nuevo está pendiente de enviar.
        assert_eq!(e.app.verifactu.registros(None, None).unwrap().len(), 3);
        assert_eq!(e.app.envio_aeat.estado_automatico(EntornoAeat::Pruebas).unwrap().por_subsanar, 0, "ya está subsanado");
        assert!(mensaje(e.app.envio_aeat.subsanar(EntornoAeat::Pruebas, 2, CorreccionRegistro::default()).unwrap_err()).contains("nada que subsanar"));

        let previa = e.app.envio_aeat.vista_previa(EntornoAeat::Pruebas, 10).unwrap();
        assert_eq!(previa.registros, 1);
        for esperado in [
            "<sum1:Subsanacion>S</sum1:Subsanacion><sum1:RechazoPrevio>X</sum1:RechazoPrevio>",
            "<sum1:DescripcionOperacion>Servicio corregido</sum1:DescripcionOperacion>",
            "<sum1:NombreRazon>Cliente Corregido SL</sum1:NombreRazon><sum1:NIF>75546719E</sum1:NIF>",
            "<sum1:RegistroAnterior><sum1:IDEmisorFactura>12345671F</sum1:IDEmisorFactura><sum1:NumSerieFactura>2600002</sum1:NumSerieFactura>",
        ] {
            assert!(previa.xml.contains(esperado), "falta {esperado}\n{}", previa.xml);
        }
        // Una vez aceptado, no queda nada por subsanar.
        enviar(&e, &[(3, "Correcto")]);
        assert!(e.app.envio_aeat.registros_con_problemas(EntornoAeat::Pruebas).unwrap().is_empty());
    }

    #[test]
    fn un_alta_aceptada_con_errores_se_subsana_sin_marca_de_rechazo() {
        let e = entorno();
        elegir_certificado(&e, 2028);
        emitir(&e.app, dec!(100));
        enviar(&e, &[(1, "AceptadoConErrores")]);
        assert_eq!(e.app.envio_aeat.registros_con_problemas(EntornoAeat::Pruebas).unwrap().len(), 1);
        e.app.envio_aeat.subsanar(EntornoAeat::Pruebas, 1, CorreccionRegistro { descripcion: Some("Otra".into()), destinatario: None }).unwrap();
        let xml = e.app.envio_aeat.vista_previa(EntornoAeat::Pruebas, 10).unwrap().xml;
        assert!(xml.contains("<sum1:Subsanacion>S</sum1:Subsanacion><sum1:TipoFactura>"), "{xml}");
        assert!(!xml.contains("RechazoPrevio"));
        assert!(xml.contains("<sum1:NombreRazon>Cliente 1</sum1:NombreRazon>"), "el destinatario no corregido se conserva");
    }

    #[test]
    fn la_anulacion_de_una_factura_que_la_aeat_no_tiene_va_sin_registro_previo() {
        let e = entorno();
        elegir_certificado(&e, 2028);
        emitir(&e.app, dec!(100));
        emitir(&e.app, dec!(50));
        enviar(&e, &[(1, "Correcto"), (2, "Incorrecto")]);
        // Se anula la 1 (registrada) y la 2 (su alta fue rechazada).
        e.app.documentos.anular(1, "Error").unwrap();
        e.app.documentos.anular(2, "Error").unwrap();
        let xml = e.app.envio_aeat.vista_previa(EntornoAeat::Pruebas, 10).unwrap().xml;
        let anulaciones: Vec<&str> = xml.split("<sum1:RegistroAnulacion>").skip(1).collect();
        assert_eq!(anulaciones.len(), 2);
        assert!(!anulaciones[0].contains("SinRegistroPrevio"), "la 1 está registrada: anulación normal");
        assert!(anulaciones[1].contains("</sum1:IDFactura><sum1:SinRegistroPrevio>S</sum1:SinRegistroPrevio>"), "la 2 no existe en la AEAT");

        // Una anulación rechazada se repite; como el alta sí está registrada, con RechazoPrevio = S.
        enviar(&e, &[(3, "Incorrecto"), (4, "Correcto")]);
        let problemas = e.app.envio_aeat.registros_con_problemas(EntornoAeat::Pruebas).unwrap();
        assert!(problemas.iter().any(|p| p.registro.id == 3 && p.subsanable));
        assert!(mensaje(e.app.envio_aeat.subsanar(EntornoAeat::Pruebas, 3, correccion("75546719E")).unwrap_err()).contains("una anulación no tiene datos que corregir"));
        e.app.envio_aeat.subsanar(EntornoAeat::Pruebas, 3, CorreccionRegistro::default()).unwrap();
        let xml = e.app.envio_aeat.vista_previa(EntornoAeat::Pruebas, 10).unwrap().xml;
        assert!(xml.contains("<sum1:RegistroAnulacion><sum1:IDVersion>1.0</sum1:IDVersion><sum1:IDFactura><sum1:IDEmisorFacturaAnulada>12345671F</sum1:IDEmisorFacturaAnulada><sum1:NumSerieFacturaAnulada>2600001</sum1:NumSerieFacturaAnulada><sum1:FechaExpedicionFacturaAnulada>22-10-2026</sum1:FechaExpedicionFacturaAnulada></sum1:IDFactura><sum1:RechazoPrevio>S</sum1:RechazoPrevio>"), "{xml}");
        assert!(e.app.verifactu.verificar().unwrap().is_empty());
    }
}
