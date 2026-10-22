//! Envío a la AEAT de **todas** las empresas (una gestoría con cientos de clientes).
//!
//! Dos casos de uso sobre el almacén de empresas, sin conocer ninguna base de datos concreta:
//! - [`EnvioMultiempresa::paso`]: un paso del envío en segundo plano. Recorre las empresas, pero no
//!   abre las 200 bases cada pocos segundos: cada empresa tiene su próxima revisión planificada
//!   (la espera que pide la AEAT, el reintento tras un fallo o, si no hay nada que hacer, un rato
//!   largo) y en cada paso se atienden como mucho [`MAX_REVISIONES_POR_PASO`]. La empresa abierta
//!   se revisa siempre. Cada empresa envía con su certificado (o el de su representante) y la
//!   contraseña recordada en el llavero, con el mismo control de flujo y reintentos que si fuera
//!   la única ([`ServicioEnvioAeat::automatico_con_envio`]).
//! - [`EnvioMultiempresa::resumen`]: una fila por empresa con cómo va su envío (pantalla «Todas las
//!   empresas»).
//!
//! Solo entorno de **pruebas**: ninguna orden de aquí puede ir a producción.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, TryLockError};

use chrono::{DateTime, Duration, FixedOffset};
use factora_core::configuracion::RepresentanteAeat;
use factora_core::empresa::ResumenEmpresa;
use factora_core::envio_aeat::{DecisionEnvio, EntornoAeat, EnvioAeat, EstadoEnvio, REVISION_EMPRESA_INACTIVA, segundos_hasta_revisar};
use serde::Serialize;

use crate::envio_aeat::SituacionCertificado;
use crate::error::ErrorApp;
use crate::reloj::Reloj;
use crate::GestorEmpresas;

/// Entorno al que envía el envío en segundo plano. Producción está bloqueada en esta versión.
const ENTORNO: EntornoAeat = EntornoAeat::Pruebas;

/// Empresas que se atienden como máximo en cada paso (reparte el trabajo y evita ráfagas al
/// arrancar con cientos de empresas).
pub const MAX_REVISIONES_POR_PASO: usize = 25;

/// Segundos que se reutiliza la lista de empresas (listarla abre todas las bases).
pub const VIGENCIA_LISTA: i64 = 300;

/// Un envío hecho por el envío en segundo plano.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct EnvioDeEmpresa {
    pub codigo: String,
    pub nombre: String,
    pub registros: u32,
    /// `None` si no llegó respuesta.
    pub estado: Option<EstadoEnvio>,
    pub error: Option<String>,
}

/// Una empresa que no se ha podido atender.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct FalloDeEmpresa {
    pub codigo: String,
    pub mensaje: String,
}

/// Qué ha hecho un paso del envío en segundo plano.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct InformePaso {
    /// Empresas que hay.
    pub empresas: u32,
    /// Empresas atendidas en este paso (se ha abierto su base).
    pub revisadas: u32,
    /// Empresas a las que les tocaba y quedan para el siguiente paso.
    pub aplazadas: u32,
    pub envios: Vec<EnvioDeEmpresa>,
    pub fallos: Vec<FalloDeEmpresa>,
}

/// Cómo va el envío de una empresa (una fila de «Todas las empresas»).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResumenEnvioEmpresa {
    pub codigo: String,
    pub nombre: String,
    pub nif: String,
    /// El envío automático está encendido en esa empresa.
    pub activado: bool,
    /// Registros pendientes de remitir.
    pub pendientes: u32,
    /// Registros que la AEAT rechazó o aceptó con errores y están por subsanar.
    pub por_subsanar: u32,
    /// Los últimos envíos han fallado.
    pub incidencia: bool,
    pub ultimo_error: Option<String>,
    pub decision: Option<DecisionEnvio>,
    pub certificado: Option<SituacionCertificado>,
    pub titular_certificado: Option<String>,
    pub representante: Option<RepresentanteAeat>,
    /// Lo último que contestó (o no) la AEAT.
    pub ultima_respuesta: Option<EnvioAeat>,
    /// Algo requiere atención: registros por subsanar, incidencia, envío bloqueado, certificado con
    /// problemas o la empresa no se pudo leer.
    pub con_problemas: bool,
    /// No se pudo leer la empresa.
    pub error: Option<String>,
}

/// Lista de empresas guardada: cuándo se leyó, con qué generación del gestor y las empresas.
type ListaGuardada = Option<(DateTime<FixedOffset>, u64, Vec<ResumenEmpresa>)>;

#[derive(Default)]
struct Plan {
    /// Cuándo toca volver a mirar cada empresa (sin entrada = ya).
    proxima: HashMap<String, DateTime<FixedOffset>>,
    /// La empresa que estaba abierta en el paso anterior.
    abierta: Option<String>,
}

/// Envío a la AEAT de todas las empresas del almacén.
#[derive(Clone)]
pub struct EnvioMultiempresa {
    empresas: GestorEmpresas,
    reloj: Arc<dyn Reloj>,
    plan: Arc<Mutex<Plan>>,
    lista: Arc<Mutex<ListaGuardada>>,
}

impl EnvioMultiempresa {
    pub fn new(empresas: GestorEmpresas, reloj: Arc<dyn Reloj>) -> Self {
        Self { empresas, reloj, plan: Arc::default(), lista: Arc::default() }
    }

    /// Olvida la lista de empresas guardada. Se renueva sola al crear o restaurar una empresa con
    /// el gestor y cada [`VIGENCIA_LISTA`] segundos; esto es para cambios hechos por fuera.
    pub fn invalidar_lista(&self) {
        *self.lista.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    fn lista(&self) -> Result<Vec<ResumenEmpresa>, ErrorApp> {
        let ahora = self.reloj.ahora();
        let mut guardada = self.lista.lock().unwrap_or_else(|e| e.into_inner());
        let generacion = self.empresas.generacion();
        if let Some((cuando, de_generacion, empresas)) = guardada.as_ref()
            && *de_generacion == generacion
            && (ahora - *cuando).num_seconds() < VIGENCIA_LISTA
        {
            return Ok(empresas.clone());
        }
        let empresas = self.empresas.listar()?;
        *guardada = Some((ahora, generacion, empresas.clone()));
        Ok(empresas)
    }

    /// Un paso del envío en segundo plano de todas las empresas. `abierta` es el código de la que
    /// tiene abierta el usuario (se revisa en todos los pasos, para que un cambio de configuración
    /// se note enseguida). Es barato cuando no hay nada que hacer; lo llama un temporizador.
    pub fn paso(&self, abierta: Option<&str>) -> Result<InformePaso, ErrorApp> {
        let empresas = self.lista()?;
        let ahora = self.reloj.ahora();
        // Un solo paso a la vez: el envío no debe duplicarse si dos llamadas coinciden.
        let mut plan = match self.plan.try_lock() {
            Ok(plan) => plan,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => return Ok(InformePaso { empresas: empresas.len() as u32, ..Default::default() }),
        };

        plan.proxima.retain(|c, _| empresas.iter().any(|e| &e.codigo == c));
        // Al cambiar de empresa, la que se deja se vuelve a mirar enseguida (pudo cambiar su configuración).
        if plan.abierta.as_deref() != abierta {
            if let Some(anterior) = plan.abierta.take() {
                plan.proxima.remove(&anterior);
            }
            plan.abierta = abierta.map(str::to_string);
        }

        // Las que tocan: la abierta primero y luego las más atrasadas.
        let mut tocan: Vec<(&ResumenEmpresa, Option<DateTime<FixedOffset>>)> = empresas
            .iter()
            .filter_map(|e| {
                let proxima = plan.proxima.get(&e.codigo).copied();
                (Some(e.codigo.as_str()) == abierta || proxima.is_none_or(|t| t <= ahora)).then_some((e, proxima))
            })
            .collect();
        tocan.sort_by_key(|(e, proxima)| (Some(e.codigo.as_str()) != abierta, *proxima));
        let aplazadas = tocan.len().saturating_sub(MAX_REVISIONES_POR_PASO) as u32;
        tocan.truncate(MAX_REVISIONES_POR_PASO);

        let mut informe = InformePaso { empresas: empresas.len() as u32, aplazadas, ..Default::default() };
        for (empresa, _) in tocan {
            informe.revisadas += 1;
            let resultado = self.empresas.abrir(&empresa.codigo).and_then(|app| app.envio_aeat.automatico_con_envio(ENTORNO));
            let siguiente = match resultado {
                Ok((estado, enviado)) => {
                    if let Some(r) = enviado {
                        informe.envios.push(EnvioDeEmpresa {
                            codigo: empresa.codigo.clone(),
                            nombre: empresa.nombre.clone(),
                            registros: r.envio.registros,
                            estado: r.envio.estado,
                            error: r.envio.error,
                        });
                    }
                    i64::from(segundos_hasta_revisar(&estado.decision))
                }
                Err(e) => {
                    informe.fallos.push(FalloDeEmpresa { codigo: empresa.codigo.clone(), mensaje: e.to_string() });
                    i64::from(REVISION_EMPRESA_INACTIVA)
                }
            };
            plan.proxima.insert(empresa.codigo.clone(), ahora + Duration::seconds(siguiente));
        }
        Ok(informe)
    }

    /// Cómo va el envío de cada empresa, sin enviar nada. Abre cada base una vez.
    pub fn resumen(&self) -> Result<Vec<ResumenEnvioEmpresa>, ErrorApp> {
        Ok(self.lista()?.into_iter().map(|e| self.fila(e)).collect())
    }

    fn fila(&self, e: ResumenEmpresa) -> ResumenEnvioEmpresa {
        let mut fila = ResumenEnvioEmpresa {
            codigo: e.codigo.clone(),
            nombre: e.nombre,
            nif: e.nif,
            activado: false,
            pendientes: 0,
            por_subsanar: 0,
            incidencia: false,
            ultimo_error: None,
            decision: None,
            certificado: None,
            titular_certificado: None,
            representante: None,
            ultima_respuesta: None,
            con_problemas: false,
            error: None,
        };
        match self.empresas.abrir(&e.codigo).and_then(|app| app.envio_aeat.situacion(ENTORNO)) {
            Ok(s) => {
                fila.activado = s.estado.activado;
                fila.pendientes = s.estado.pendientes;
                fila.por_subsanar = s.estado.por_subsanar;
                fila.incidencia = s.estado.incidencia;
                fila.ultimo_error = s.estado.ultimo_error;
                fila.con_problemas = s.estado.por_subsanar > 0
                    || s.estado.incidencia
                    || matches!(s.estado.decision, DecisionEnvio::Bloqueado { .. })
                    || s.certificado.es_problema();
                fila.decision = Some(s.estado.decision);
                fila.certificado = Some(s.certificado);
                fila.titular_certificado = s.titular_certificado;
                fila.representante = s.estado.representante;
                fila.ultima_respuesta = s.ultimo_envio;
            }
            Err(error) => {
                fila.con_problemas = true;
                fila.error = Some(error.to_string());
            }
        }
        fila
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use chrono::NaiveDate;
    use factora_core::cliente::DatosCliente;
    use factora_core::documento::{DatosDocumento, Linea, Tercero, TipoDocumento};
    use factora_core::empresa::DatosEmpresa;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::certificados::falsos::{ArchivoEnMemoria, LectorFalso, LlaveroEnMemoria};
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{AlmacenEmpresas, Aplicacion, ClienteAeat, ErrorRepositorio, GestorCertificados, Identidad, RepositorioEmpresa};

    /// NIF válidos de las empresas de prueba.
    const NIFS: [&str; 5] = ["12345671F", "75546719E", "12345678Z", "B12345674", "99999999R"];

    struct RelojManual(Mutex<DateTime<FixedOffset>>);

    impl Reloj for RelojManual {
        fn hoy(&self) -> NaiveDate {
            self.0.lock().unwrap().date_naive()
        }
        fn ahora(&self) -> DateTime<FixedOffset> {
            *self.0.lock().unwrap()
        }
    }

    /// Almacén en memoria que cuenta cuántas veces se abre cada empresa.
    struct Almacen {
        empresas: Mutex<BTreeMap<String, Arc<RepositoriosEnMemoria>>>,
        reloj: Arc<RelojManual>,
        aperturas: AtomicUsize,
        listados: AtomicUsize,
        /// Empresas cuya base no se puede abrir.
        rotas: Mutex<Vec<String>>,
    }

    impl AlmacenEmpresas for Almacen {
        fn listar(&self) -> Result<Vec<ResumenEmpresa>, ErrorRepositorio> {
            self.listados.fetch_add(1, Ordering::SeqCst);
            Ok(self.empresas.lock().unwrap().values().filter_map(|r| r.obtener_empresa().unwrap()).map(|e| e.resumen()).collect())
        }
        fn existe(&self, codigo: &str) -> Result<bool, ErrorRepositorio> {
            Ok(self.empresas.lock().unwrap().contains_key(codigo))
        }
        fn crear(&self, datos: &DatosEmpresa) -> Result<Aplicacion, ErrorRepositorio> {
            let repos = Arc::new(RepositoriosEnMemoria::default());
            repos.guardar_empresa(datos)?;
            self.empresas.lock().unwrap().insert(datos.codigo.clone(), repos.clone());
            Ok(Aplicacion::con_reloj(repos, self.reloj.clone()))
        }
        fn abrir(&self, codigo: &str) -> Result<Aplicacion, ErrorRepositorio> {
            self.aperturas.fetch_add(1, Ordering::SeqCst);
            if self.rotas.lock().unwrap().iter().any(|c| c == codigo) {
                return Err(ErrorRepositorio("la base de datos está dañada".into()));
            }
            Ok(Aplicacion::con_reloj(self.empresas.lock().unwrap()[codigo].clone(), self.reloj.clone()))
        }
    }

    /// Cliente falso que contesta correcto a todo lo que recibe y apunta quién envió y con qué.
    #[derive(Default)]
    struct ClienteFalso {
        /// (NIF del obligado, titular del certificado, sobre).
        enviados: Mutex<Vec<(String, String, String)>>,
        falla: Mutex<bool>,
    }

    impl ClienteAeat for ClienteFalso {
        fn enviar(&self, _: &str, sobre: &str, identidad: &Identidad) -> Result<String, String> {
            if *self.falla.lock().unwrap() {
                return Err("sin red".into());
            }
            let obligado = sobre.split("<sum1:ObligadoEmision><sum1:NombreRazon>").nth(1).unwrap_or_default();
            let nif = obligado.split("<sum1:NIF>").nth(1).and_then(|r| r.split('<').next()).unwrap_or_default().to_string();
            self.enviados.lock().unwrap().push((nif, identidad.datos.titular.clone(), sobre.to_string()));
            let lineas: String = sobre
                .split("<sum1:IDFactura>")
                .skip(1)
                .map(|f| {
                    let campo = |n: &str| f.split(&format!("<sum1:{n}>")).nth(1).and_then(|r| r.split('<').next()).unwrap_or_default().to_string();
                    format!(
                        "<R:RespuestaLinea><R:IDFactura><S:IDEmisorFactura>{}</S:IDEmisorFactura><S:NumSerieFactura>{}</S:NumSerieFactura><S:FechaExpedicionFactura>22-10-2026</S:FechaExpedicionFactura></R:IDFactura><R:Operacion><S:TipoOperacion>Alta</S:TipoOperacion></R:Operacion><R:EstadoRegistro>Correcto</R:EstadoRegistro></R:RespuestaLinea>",
                        campo("IDEmisorFactura"),
                        campo("NumSerieFactura")
                    )
                })
                .collect();
            Ok(format!(
                "<env:Envelope xmlns:env=\"http://schemas.xmlsoap.org/soap/envelope/\"><env:Body><R:RespuestaRegFactuSistemaFacturacion xmlns:R=\"r\" xmlns:S=\"s\"><R:CSV>CSV123</R:CSV><R:TiempoEsperaEnvio>60</R:TiempoEsperaEnvio><R:EstadoEnvio>Correcto</R:EstadoEnvio>{lineas}</R:RespuestaRegFactuSistemaFacturacion></env:Body></env:Envelope>"
            ))
        }
    }

    struct Entorno {
        almacen: Arc<Almacen>,
        gestor: GestorEmpresas,
        certificados: GestorCertificados,
        cliente: Arc<ClienteFalso>,
        reloj: Arc<RelojManual>,
        multi: EnvioMultiempresa,
    }

    fn entorno() -> Entorno {
        let reloj = Arc::new(RelojManual(Mutex::new(DateTime::parse_from_rfc3339("2026-10-22T12:00:00+02:00").unwrap())));
        let almacen = Arc::new(Almacen { empresas: Mutex::default(), reloj: reloj.clone(), aperturas: AtomicUsize::new(0), listados: AtomicUsize::new(0), rotas: Mutex::default() });
        let certificados =
            GestorCertificados::new(Arc::new(LectorFalso), Arc::new(ArchivoEnMemoria::default()), Arc::new(LlaveroEnMemoria::default()), reloj.clone());
        let cliente = Arc::new(ClienteFalso::default());
        let gestor = GestorEmpresas::new(almacen.clone()).con_envio_aeat(certificados.clone(), cliente.clone());
        let multi = EnvioMultiempresa::new(gestor.clone(), reloj.clone());
        Entorno { almacen, gestor, certificados, cliente, reloj, multi }
    }

    impl Entorno {
        /// Crea una empresa con `nif`; si `con_certificado`, importa uno de ese NIF (huella = código)
        /// con la contraseña recordada y lo elige; con `automatico` enciende el envío.
        fn empresa(&self, n: usize, nif: &str, con_certificado: bool, automatico: bool) -> Aplicacion {
            let datos = DatosEmpresa { nombre: format!("EMPRESA {n}"), nif: nif.into(), ejercicio: 2026, ..Default::default() };
            let app = self.gestor.crear(datos).unwrap();
            let mut c = app.configuracion.obtener().unwrap();
            c.envio_automatico_aeat = automatico;
            if con_certificado {
                let huella = format!("c{n}");
                self.certificados.importar(format!("{huella}:clave:2028:{nif}").as_bytes(), "clave", true).unwrap();
                c.certificado = Some(huella);
            }
            app.configuracion.actualizar(c).unwrap();
            app
        }

        fn avanzar(&self, segundos: i64) {
            *self.reloj.0.lock().unwrap() += Duration::seconds(segundos);
        }

        fn aperturas(&self) -> usize {
            self.almacen.aperturas.load(Ordering::SeqCst)
        }
    }

    fn emitir(app: &Aplicacion, precio: rust_decimal::Decimal) {
        if app.clientes.listar("").unwrap().is_empty() {
            app.clientes.crear(DatosCliente { nombre: "Cliente 1".into(), nif: "75546719E".into(), ..Default::default() }).unwrap();
        }
        let mut d = DatosDocumento::nuevo(TipoDocumento::Factura, NaiveDate::from_ymd_opt(2026, 10, 22).unwrap());
        d.tercero = Tercero { id: Some(1), ..Default::default() };
        d.lineas = vec![Linea { descripcion: "Servicio".into(), cantidad: dec!(1), precio, iva: dec!(21), ..Default::default() }];
        app.documentos.crear(d, true).unwrap();
    }

    #[test]
    fn envia_por_cada_empresa_con_su_certificado_y_solo_las_que_tienen_algo() {
        let e = entorno();
        let a = e.empresa(1, NIFS[0], true, true);
        let b = e.empresa(2, NIFS[1], true, true);
        let c = e.empresa(3, NIFS[2], true, false); // apagada
        let d = e.empresa(4, NIFS[3], false, true); // sin certificado
        let _al_dia = e.empresa(5, NIFS[4], true, true);
        for app in [&a, &b, &c, &d] {
            emitir(app, dec!(100));
        }

        let informe = e.multi.paso(None).unwrap();
        assert_eq!((informe.empresas, informe.revisadas, informe.aplazadas), (5, 5, 0));
        assert!(informe.fallos.is_empty(), "{:?}", informe.fallos);
        let enviados = e.cliente.enviados.lock().unwrap().clone();
        let nifs: Vec<_> = enviados.iter().map(|(n, t, _)| (n.as_str(), t.as_str())).collect();
        assert_eq!(nifs, [(NIFS[0], "TITULAR c1"), (NIFS[1], "TITULAR c2")], "cada una con su propio certificado");
        assert_eq!(informe.envios.iter().map(|x| (x.codigo.as_str(), x.registros)).collect::<Vec<_>>(), [("00001", 1), ("00002", 1)]);
        assert_eq!(a.envio_aeat.estado_automatico(EntornoAeat::Pruebas).unwrap().pendientes, 0);
        assert_eq!(b.envio_aeat.estado_automatico(EntornoAeat::Pruebas).unwrap().pendientes, 0);
        // La apagada y la sin certificado siguen con su pendiente.
        assert_eq!(c.envio_aeat.estado_automatico(EntornoAeat::Pruebas).unwrap().pendientes, 1);
        assert_eq!(d.envio_aeat.estado_automatico(EntornoAeat::Pruebas).unwrap().pendientes, 1);
    }

    #[test]
    fn respeta_la_espera_de_la_aeat_de_cada_empresa_y_no_vuelve_a_abrir_las_que_no_tocan() {
        let e = entorno();
        let a = e.empresa(1, NIFS[0], true, true);
        let b = e.empresa(2, NIFS[1], true, true);
        emitir(&a, dec!(10));
        emitir(&b, dec!(10));
        e.multi.paso(None).unwrap();
        assert_eq!(e.cliente.enviados.lock().unwrap().len(), 2);
        let aperturas = e.aperturas();

        // Tienen cosas nuevas, pero la AEAT pidió esperar 60 s: dentro de la espera no se abren ni se envía.
        emitir(&a, dec!(20));
        e.avanzar(10);
        let informe = e.multi.paso(None).unwrap();
        assert_eq!((informe.revisadas, e.aperturas()), (0, aperturas));
        assert_eq!(e.cliente.enviados.lock().unwrap().len(), 2);

        // Pasada la espera (60 s desde el envío), solo envía la que tiene algo nuevo; la otra queda al día.
        e.avanzar(51);
        let informe = e.multi.paso(None).unwrap();
        assert_eq!(informe.revisadas, 2);
        assert_eq!(informe.envios.iter().map(|x| x.codigo.as_str()).collect::<Vec<_>>(), ["00001"]);
        assert_eq!(e.cliente.enviados.lock().unwrap().len(), 3);
    }

    #[test]
    fn con_muchas_empresas_apagadas_reparte_las_aperturas_y_las_deja_descansar() {
        let e = entorno();
        for n in 1..=60 {
            e.gestor
                .crear(DatosEmpresa { nombre: format!("EMPRESA {n}"), nif: NIFS[0].into(), ejercicio: 2026, ..Default::default() })
                .unwrap();
        }
        let base = e.aperturas();
        let listados = e.almacen.listados.load(Ordering::SeqCst);
        let informe = e.multi.paso(None).unwrap();
        assert_eq!((informe.empresas, informe.revisadas, informe.aplazadas), (60, 25, 35));
        assert_eq!(e.aperturas() - base, 25);
        assert_eq!(e.multi.paso(None).unwrap().revisadas, 25);
        assert_eq!(e.multi.paso(None).unwrap().revisadas, 10);
        // Todas revisadas y apagadas: a los pocos segundos no se abre ninguna.
        e.avanzar(5);
        let tras = e.aperturas();
        assert_eq!(e.multi.paso(None).unwrap().revisadas, 0);
        assert_eq!(e.aperturas(), tras);
        // La lista de empresas se reutiliza (listarla abre todas las bases).
        assert_eq!(e.almacen.listados.load(Ordering::SeqCst), listados + 1);
        // Pasados unos minutos vuelven a mirarse, otra vez repartidas.
        e.avanzar(REVISION_EMPRESA_INACTIVA as i64 + 1);
        assert_eq!(e.multi.paso(None).unwrap().revisadas, 25);
        assert_eq!(e.almacen.listados.load(Ordering::SeqCst), listados + 2, "la lista caducó");
        // Una empresa nueva entra en el siguiente paso sin esperar a que caduque la lista.
        e.gestor.crear(DatosEmpresa { nombre: "NUEVA".into(), nif: NIFS[0].into(), ejercicio: 2026, ..Default::default() }).unwrap();
        assert_eq!(e.multi.paso(None).unwrap().empresas, 61);
    }

    #[test]
    fn la_empresa_abierta_se_revisa_siempre_y_la_que_se_deja_se_vuelve_a_mirar() {
        let e = entorno();
        let a = e.empresa(1, NIFS[0], true, false);
        e.empresa(2, NIFS[1], true, false);
        e.multi.paso(Some("00001")).unwrap();
        e.avanzar(5);
        // La abierta se revisa aunque no le toque; la otra no.
        assert_eq!(e.multi.paso(Some("00001")).unwrap().revisadas, 1);
        // El usuario enciende el envío en la abierta, cambia de empresa y la anterior se mira ya.
        let mut c = a.configuracion.obtener().unwrap();
        c.envio_automatico_aeat = true;
        a.configuracion.actualizar(c).unwrap();
        emitir(&a, dec!(10));
        e.avanzar(5);
        let informe = e.multi.paso(Some("00002")).unwrap();
        assert_eq!(informe.envios.iter().map(|x| x.codigo.as_str()).collect::<Vec<_>>(), ["00001"]);
    }

    #[test]
    fn tras_un_fallo_reintenta_con_espera_creciente_por_empresa() {
        let e = entorno();
        let a = e.empresa(1, NIFS[0], true, true);
        emitir(&a, dec!(10));
        *e.cliente.falla.lock().unwrap() = true;
        let informe = e.multi.paso(None).unwrap();
        assert!(informe.envios[0].error.as_deref().unwrap().contains("sin red"));
        // Un minuto después de un fallo toca reintentar; antes no.
        e.avanzar(30);
        assert_eq!(e.multi.paso(None).unwrap().revisadas, 0);
        e.avanzar(31);
        assert_eq!(e.multi.paso(None).unwrap().envios.len(), 1);
        // El segundo fallo pide esperar 2 minutos.
        e.avanzar(61);
        assert_eq!(e.multi.paso(None).unwrap().revisadas, 0, "a los 61 s del segundo fallo aún no");
        e.avanzar(60);
        *e.cliente.falla.lock().unwrap() = false;
        let informe = e.multi.paso(None).unwrap();
        assert_eq!((informe.envios.len(), informe.envios[0].estado), (1, Some(EstadoEnvio::Correcto)));
        // Las incidencias van marcadas en el mensaje (envío tras fallos).
        let enviados = e.cliente.enviados.lock().unwrap();
        assert!(enviados.last().unwrap().2.contains("<sum1:Incidencia>S</sum1:Incidencia>"));
    }

    #[test]
    fn el_resumen_marca_lo_que_necesita_atencion() {
        let e = entorno();
        let a = e.empresa(1, NIFS[0], true, true);
        e.empresa(2, NIFS[1], false, true);
        let c = e.empresa(3, NIFS[2], true, false);
        emitir(&a, dec!(10));
        emitir(&c, dec!(10));
        // La 2 tiene registros y envío encendido pero ningún certificado: bloqueada.
        let b = e.gestor.abrir("00002").unwrap();
        emitir(&b, dec!(10));
        e.multi.invalidar_lista();

        let filas = e.multi.resumen().unwrap();
        assert_eq!(filas.len(), 3);
        let [fa, fb, fc] = &filas[..] else { panic!() };
        assert_eq!((fa.pendientes, fa.con_problemas, fa.certificado), (1, false, Some(SituacionCertificado::Vigente)));
        assert_eq!(fa.titular_certificado.as_deref(), Some("TITULAR c1"));
        assert!(fb.con_problemas && matches!(fb.decision, Some(DecisionEnvio::Bloqueado { .. })), "{fb:?}");
        assert_eq!(fb.certificado, Some(SituacionCertificado::SinCertificado));
        // Apagada con pendiente: no es un problema por sí misma.
        assert_eq!((fc.activado, fc.pendientes, fc.con_problemas), (false, 1, false));
        assert!(fa.ultima_respuesta.is_none());

        // Tras enviar la 1, se ve su última respuesta.
        e.multi.paso(None).unwrap();
        let filas = e.multi.resumen().unwrap();
        assert_eq!(filas[0].pendientes, 0);
        assert_eq!(filas[0].ultima_respuesta.as_ref().unwrap().estado, Some(EstadoEnvio::Correcto));
    }

    #[test]
    fn el_resumen_avisa_de_certificados_ajenos_y_de_una_empresa_que_no_se_lee() {
        let e = entorno();
        // Certificado de otro NIF elegido en la empresa 1.
        let a = e.empresa(1, NIFS[0], false, true);
        e.certificados.importar(b"x:clave:2028:75546719E", "clave", true).unwrap();
        let mut c = a.configuracion.obtener().unwrap();
        c.certificado = Some("x".into());
        a.configuracion.actualizar(c).unwrap();
        let filas = e.multi.resumen().unwrap();
        assert_eq!(filas[0].certificado, Some(SituacionCertificado::Ajeno));
        assert!(filas[0].con_problemas);
        // Una base que no se puede abrir sale como fila con error y con problemas, sin tumbar el resto.
        e.empresa(2, NIFS[1], false, false);
        e.almacen.rotas.lock().unwrap().push("00002".into());
        e.multi.invalidar_lista();
        let filas = e.multi.resumen().unwrap();
        assert_eq!(filas.len(), 2);
        assert!(filas[1].con_problemas && filas[1].error.as_deref().unwrap().contains("dañada"), "{:?}", filas[1]);
        // En el envío en segundo plano, igual: se anota el fallo y se sigue con las demás.
        let informe = e.multi.paso(None).unwrap();
        assert_eq!(informe.fallos.len(), 1);
        assert_eq!(informe.fallos[0].codigo, "00002");
    }

    #[test]
    fn con_representante_envia_con_el_certificado_de_la_gestoria_y_lo_declara_en_la_cabecera() {
        let e = entorno();
        let a = e.empresa(1, NIFS[0], false, true);
        emitir(&a, dec!(10));
        // Certificado de la gestoría (B12345674) elegido en la empresa, pero sin representante: es ajeno.
        e.certificados.importar(b"gestoria:clave:2028:B12345674", "clave", true).unwrap();
        let mut c = a.configuracion.obtener().unwrap();
        c.certificado = Some("gestoria".into());
        a.configuracion.actualizar(c.clone()).unwrap();
        let estado = a.envio_aeat.estado_automatico(EntornoAeat::Pruebas).unwrap();
        assert!(matches!(&estado.decision, DecisionEnvio::Bloqueado { motivo } if motivo.contains("no es de EMPRESA 1")), "{estado:?}");
        assert!(e.multi.paso(None).unwrap().envios.is_empty());

        // Con la gestoría como representante, ya sirve; y el mensaje lo declara.
        c.representante_aeat = Some(RepresentanteAeat { nombre: "GESTORÍA PÉREZ SL".into(), nif: "B12345674".into() });
        a.configuracion.actualizar(c).unwrap();
        e.avanzar(REVISION_EMPRESA_INACTIVA as i64 + 1);
        let informe = e.multi.paso(None).unwrap();
        assert_eq!(informe.envios.len(), 1, "{informe:?}");
        let enviados = e.cliente.enviados.lock().unwrap();
        let (obligado, titular, sobre) = &enviados[0];
        assert_eq!((obligado.as_str(), titular.as_str()), (NIFS[0], "TITULAR gestoria"));
        assert!(
            sobre.contains("</sum1:ObligadoEmision><sum1:Representante><sum1:NombreRazon>GESTORÍA PÉREZ SL</sum1:NombreRazon><sum1:NIF>B12345674</sum1:NIF></sum1:Representante>"),
            "{sobre}"
        );
    }

    #[test]
    fn el_certificado_de_la_empresa_no_vale_cuando_hay_representante_y_el_envio_manual_lo_dice() {
        let e = entorno();
        let a = e.empresa(1, NIFS[0], true, false);
        emitir(&a, dec!(10));
        let mut c = a.configuracion.obtener().unwrap();
        c.representante_aeat = Some(RepresentanteAeat { nombre: "GESTORÍA PÉREZ SL".into(), nif: "B12345674".into() });
        a.configuracion.actualizar(c).unwrap();
        let error = a.envio_aeat.enviar_pendientes(EntornoAeat::Pruebas, 10, Some("clave")).unwrap_err().to_string();
        assert!(error.contains("no es del representante GESTORÍA PÉREZ SL (B12345674)"), "{error}");
        assert!(e.cliente.enviados.lock().unwrap().is_empty());
        assert_eq!(a.envio_aeat.situacion_certificado().unwrap(), SituacionCertificado::Ajeno);
        // La vista previa lleva el representante en el XML.
        let previa = a.envio_aeat.vista_previa(EntornoAeat::Pruebas, 10).unwrap();
        assert!(previa.xml.contains("<sum1:Representante>"), "{}", previa.xml);
    }

    #[test]
    fn produccion_sigue_bloqueada() {
        const { assert!(!crate::PRODUCCION_HABILITADA) };
        assert_eq!(ENTORNO, EntornoAeat::Pruebas);
    }
}
