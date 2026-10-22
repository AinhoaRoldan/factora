//! Correo electrónico: configuración, bandeja de salida y envío de documentos en PDF.

use std::sync::Arc;

use factora_core::correo::{Adjunto, ConfiguracionCorreo, DatosMensaje, EstadoMensaje, Mensaje, PlantillaCorreo};
use factora_core::dinero::euros;
use factora_core::documento::{Lado, TipoDocumento};
use serde::{Deserialize, Serialize};

use crate::error::{ErrorApp, ErrorRepositorio};
use crate::reloj::Reloj;
use crate::{RepositorioClientes, RepositorioDocumentos, RepositorioEmpresa, ServicioImpresion};

/// Puerto: configuración, plantillas y mensajes guardados.
pub trait RepositorioCorreo: Send + Sync {
    fn configuracion_correo(&self) -> Result<Option<ConfiguracionCorreo>, ErrorRepositorio>;
    fn guardar_configuracion_correo(&self, configuracion: &ConfiguracionCorreo) -> Result<(), ErrorRepositorio>;
    fn plantilla_correo(&self, tipo: TipoDocumento) -> Result<Option<PlantillaCorreo>, ErrorRepositorio>;
    fn guardar_plantilla_correo(&self, tipo: TipoDocumento, plantilla: Option<&PlantillaCorreo>) -> Result<(), ErrorRepositorio>;
    /// Mensajes (sin el contenido de los adjuntos), los más recientes primero.
    /// Con `texto`, solo los que lo contienen en algún destinatario (para o copia) o en el asunto.
    fn mensajes(&self, estado: Option<&EstadoMensaje>, texto: Option<&str>) -> Result<Vec<Mensaje>, ErrorRepositorio>;
    /// Mensaje completo, con el contenido de los adjuntos.
    fn mensaje(&self, id: i64) -> Result<Option<Mensaje>, ErrorRepositorio>;
    /// Inserta (id 0) o actualiza un mensaje; los adjuntos solo se guardan al insertar.
    fn guardar_mensaje(&self, mensaje: &mut Mensaje) -> Result<(), ErrorRepositorio>;
    fn borrar_mensaje(&self, id: i64) -> Result<bool, ErrorRepositorio>;
}

/// Puerto: transporte de correo (SMTP o carpeta).
pub trait EnviadorCorreo: Send + Sync {
    fn enviar(&self, configuracion: &ConfiguracionCorreo, mensaje: &Mensaje) -> Result<(), String>;
}

struct SinEnviador;

impl EnviadorCorreo for SinEnviador {
    fn enviar(&self, _: &ConfiguracionCorreo, _: &Mensaje) -> Result<(), String> {
        Err("el envío de correo no está disponible en este programa".into())
    }
}

/// Resultado de enviar la bandeja de salida.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "esquema", derive(schemars::JsonSchema))]
pub struct ResultadoEnvio {
    pub enviados: usize,
    pub fallidos: Vec<i64>,
}

#[derive(Clone)]
pub struct ServicioCorreo {
    repositorio: Arc<dyn RepositorioCorreo>,
    documentos: Arc<dyn RepositorioDocumentos>,
    clientes: Arc<dyn RepositorioClientes>,
    empresa: Arc<dyn RepositorioEmpresa>,
    impresion: ServicioImpresion,
    reloj: Arc<dyn Reloj>,
    enviador: Arc<dyn EnviadorCorreo>,
}

impl ServicioCorreo {
    pub fn new(
        repositorio: Arc<dyn RepositorioCorreo>,
        documentos: Arc<dyn RepositorioDocumentos>,
        clientes: Arc<dyn RepositorioClientes>,
        empresa: Arc<dyn RepositorioEmpresa>,
        impresion: ServicioImpresion,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { repositorio, documentos, clientes, empresa, impresion, reloj, enviador: Arc::new(SinEnviador) }
    }

    pub fn con_enviador(self, enviador: Arc<dyn EnviadorCorreo>) -> Self {
        Self { enviador, ..self }
    }

    /// El servicio de impresión cambia al inyectar el maquetador; el correo debe usar el mismo.
    pub(crate) fn con_impresion(self, impresion: ServicioImpresion) -> Self {
        Self { impresion, ..self }
    }

    pub fn configuracion(&self) -> Result<ConfiguracionCorreo, ErrorApp> {
        Ok(self.repositorio.configuracion_correo()?.unwrap_or_default())
    }

    pub fn guardar_configuracion(&self, configuracion: ConfiguracionCorreo) -> Result<ConfiguracionCorreo, ErrorApp> {
        let configuracion = configuracion.validar()?;
        self.repositorio.guardar_configuracion_correo(&configuracion)?;
        Ok(configuracion)
    }

    pub fn plantilla(&self, tipo: TipoDocumento) -> Result<PlantillaCorreo, ErrorApp> {
        Ok(self.repositorio.plantilla_correo(tipo)?.unwrap_or_else(|| PlantillaCorreo::por_defecto(tipo)))
    }

    /// Guarda la plantilla de un tipo; `None` vuelve a la incorporada.
    pub fn guardar_plantilla(&self, tipo: TipoDocumento, plantilla: Option<PlantillaCorreo>) -> Result<(), ErrorApp> {
        Ok(self.repositorio.guardar_plantilla_correo(tipo, plantilla.as_ref())?)
    }

    pub fn mensajes(&self, estado: Option<EstadoMensaje>) -> Result<Vec<Mensaje>, ErrorApp> {
        self.buscar_mensajes(estado, None)
    }

    /// Mensajes de la bandeja filtrados por estado y por texto (destinatario o asunto).
    pub fn buscar_mensajes(&self, estado: Option<EstadoMensaje>, texto: Option<&str>) -> Result<Vec<Mensaje>, ErrorApp> {
        let texto = texto.map(str::trim).filter(|t| !t.is_empty());
        Ok(self.repositorio.mensajes(estado.as_ref(), texto)?)
    }

    pub fn mensaje(&self, id: i64) -> Result<Mensaje, ErrorApp> {
        self.repositorio.mensaje(id)?.ok_or(ErrorApp::NoEncontrado { entidad: "mensaje", id })
    }

    /// Nuevo mensaje libre en la bandeja de salida.
    pub fn redactar(&self, datos: DatosMensaje) -> Result<Mensaje, ErrorApp> {
        self.guardar_nuevo(datos.validar()?, Vec::new(), None)
    }

    /// Prepara en la bandeja de salida el envío de un documento en PDF al correo de su cliente
    /// (o a `para` si se indica), con el asunto y cuerpo de la plantilla de su tipo.
    pub fn redactar_documento(&self, id: i64, para: Option<Vec<String>>) -> Result<Mensaje, ErrorApp> {
        let doc = self.documentos.obtener_documento(id)?.ok_or(ErrorApp::NoEncontrado { entidad: "documento", id })?;
        let empresa = self.empresa.obtener_empresa()?.ok_or(ErrorApp::NoEncontrado { entidad: "empresa", id: 0 })?;
        let destinatarios = match para {
            Some(para) => para,
            None => match (doc.datos.tipo.lado(), doc.datos.tercero.id) {
                (Lado::Venta, Some(cliente)) => self.clientes.obtener(cliente)?.map(|c| c.datos.email).into_iter().filter(|e| !e.is_empty()).collect(),
                _ => Vec::new(),
            },
        };
        let plantilla = self.plantilla(doc.datos.tipo)?;
        let titulo = self.impresion.datos(id, 1)?.titulo;
        let total = euros(doc.totales.total);
        let fecha = doc.datos.fecha.format("%d/%m/%Y").to_string();
        let numero = doc.numero_visible();
        let titulo_minusculas = capitalizar(&titulo.to_lowercase());
        let valores = [
            ("documento", titulo_minusculas.as_str()),
            ("numero", numero.as_str()),
            ("fecha", fecha.as_str()),
            ("total", total.as_str()),
            ("cliente", doc.datos.tercero.nombre.as_str()),
            ("empresa", empresa.nombre_facturacion()),
        ];
        let datos = DatosMensaje {
            para: destinatarios,
            cc: Vec::new(),
            asunto: PlantillaCorreo::rellenar(&plantilla.asunto, &valores),
            cuerpo: PlantillaCorreo::rellenar(&plantilla.cuerpo, &valores),
        };
        let datos = datos.validar()?;
        let pdf = self.impresion.documento_pdf(id, 1)?;
        let adjunto = Adjunto {
            nombre: format!("{} {}.pdf", capitalizar(&titulo.to_lowercase()), numero.replace('/', "-")),
            tipo_mime: "application/pdf".into(),
            tamano: pdf.len(),
            contenido: pdf,
        };
        self.guardar_nuevo(datos, vec![adjunto], Some(id))
    }

    /// Envía los mensajes pendientes o con error; cada fallo queda anotado en su mensaje.
    pub fn enviar_pendientes(&self) -> Result<ResultadoEnvio, ErrorApp> {
        let configuracion = self.configuracion()?.validar()?;
        let mut resultado = ResultadoEnvio::default();
        let pendientes = self.repositorio.mensajes(None, None)?.into_iter().filter(|m| m.estado != EstadoMensaje::Enviado);
        for resumen in pendientes {
            let mut mensaje = self.mensaje(resumen.id)?;
            let firma = (!configuracion.firma.trim().is_empty()).then(|| format!("\n\n--\n{}", configuracion.firma.trim()));
            let mut a_enviar = mensaje.clone();
            a_enviar.datos.cuerpo.push_str(firma.as_deref().unwrap_or_default());
            match self.enviador.enviar(&configuracion, &a_enviar) {
                Ok(()) => {
                    mensaje.estado = EstadoMensaje::Enviado;
                    mensaje.error.clear();
                    mensaje.enviado = Some(self.reloj.ahora());
                    resultado.enviados += 1;
                }
                Err(e) => {
                    mensaje.estado = EstadoMensaje::Error;
                    mensaje.error = e;
                    resultado.fallidos.push(mensaje.id);
                }
            }
            self.repositorio.guardar_mensaje(&mut mensaje)?;
        }
        Ok(resultado)
    }

    pub fn borrar(&self, id: i64) -> Result<(), ErrorApp> {
        if self.repositorio.borrar_mensaje(id)? { Ok(()) } else { Err(ErrorApp::NoEncontrado { entidad: "mensaje", id }) }
    }

    fn guardar_nuevo(&self, datos: DatosMensaje, adjuntos: Vec<Adjunto>, documento_id: Option<i64>) -> Result<Mensaje, ErrorApp> {
        let mut mensaje = Mensaje {
            id: 0,
            datos,
            adjuntos,
            estado: EstadoMensaje::Pendiente,
            error: String::new(),
            documento_id,
            creado: self.reloj.ahora(),
            enviado: None,
        };
        self.repositorio.guardar_mensaje(&mut mensaje)?;
        Ok(mensaje)
    }
}

fn capitalizar(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map(|p| p.to_uppercase().chain(letras).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use chrono::NaiveDate;
    use factora_core::cliente::DatosCliente;
    use factora_core::correo::ModoEnvio;
    use factora_core::documento::{DatosDocumento, Linea, Tercero};
    use factora_core::empresa::DatosEmpresa;
    use rust_decimal_macros::dec;

    use super::*;
    use crate::impresion::tests::MaquetadorFalso;
    use crate::pruebas::RepositoriosEnMemoria;
    use crate::{Aplicacion, RelojFijo};

    /// Enviador falso que falla con los destinatarios de "fallo.es".
    #[derive(Default)]
    struct EnviadorFalso(Mutex<Vec<String>>);

    impl EnviadorCorreo for EnviadorFalso {
        fn enviar(&self, _: &ConfiguracionCorreo, mensaje: &Mensaje) -> Result<(), String> {
            if mensaje.datos.para.iter().any(|p| p.ends_with("fallo.es")) {
                return Err("buzón inexistente".into());
            }
            self.0.lock().unwrap().push(format!("{}|{}", mensaje.datos.asunto, mensaje.datos.cuerpo));
            Ok(())
        }
    }

    fn app(enviador: Arc<EnviadorFalso>) -> (Aplicacion, i64) {
        let repos = Arc::new(RepositoriosEnMemoria::default());
        repos.guardar_empresa(&DatosEmpresa { codigo: "00001".into(), nombre: "ACME".into(), nif: "12345671F".into(), ejercicio: 2026, ..Default::default() }).unwrap();
        let app = Aplicacion::con_reloj(repos, Arc::new(RelojFijo(NaiveDate::from_ymd_opt(2026, 10, 20).unwrap())))
            .con_maquetador(Arc::new(MaquetadorFalso))
            .con_enviador_correo(enviador);
        app.clientes.crear(DatosCliente { nombre: "Ana".into(), nif: "75546719E".into(), email: "ana@cliente.es".into(), ..Default::default() }).unwrap();
        let mut d = DatosDocumento::nuevo(TipoDocumento::Factura, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        d.tercero = Tercero { id: Some(1), ..Default::default() };
        d.lineas = vec![Linea { descripcion: "x".into(), cantidad: dec!(1), precio: dec!(100), iva: dec!(21), ..Default::default() }];
        let f = app.documentos.crear(d, true).unwrap();
        (app, f.id)
    }

    #[test]
    fn redacta_un_documento_con_su_pdf_y_lo_envia() {
        let enviador = Arc::new(EnviadorFalso::default());
        let (app, id) = app(enviador.clone());
        let m = app.correo.redactar_documento(id, None).unwrap();
        assert_eq!(m.datos.para, ["ana@cliente.es"]);
        assert_eq!(m.datos.asunto, "Factura 2600001 de ACME");
        assert_eq!((m.adjuntos[0].nombre.as_str(), m.adjuntos[0].tamano), ("Factura 2600001.pdf", m.adjuntos[0].contenido.len()));
        assert!(m.datos.cuerpo.contains("por importe de 121,00 €"));

        assert!(matches!(app.correo.enviar_pendientes(), Err(ErrorApp::Validacion { .. })), "sin configuración");
        app.correo
            .guardar_configuracion(ConfiguracionCorreo { modo: ModoEnvio::Carpeta, carpeta: "/tmp".into(), remitente_email: "f@acme.es".into(), firma: "ACME SL".into(), ..Default::default() })
            .unwrap();
        app.correo.redactar(DatosMensaje { para: vec!["x@fallo.es".into()], asunto: "Hola".into(), ..Default::default() }).unwrap();
        let resultado = app.correo.enviar_pendientes().unwrap();
        assert_eq!((resultado.enviados, resultado.fallidos.len()), (1, 1));
        assert!(enviador.0.lock().unwrap()[0].ends_with("\n\n--\nACME SL"), "añade la firma");
        assert_eq!(app.correo.mensajes(Some(EstadoMensaje::Error)).unwrap()[0].error, "buzón inexistente");
        assert_eq!(app.correo.enviar_pendientes().unwrap().enviados, 0, "los enviados no se repiten");
    }

    #[test]
    fn plantillas_y_errores() {
        let (app, id) = app(Arc::new(EnviadorFalso::default()));
        app.correo.guardar_plantilla(TipoDocumento::Factura, Some(PlantillaCorreo { asunto: "Su {documento} nº {numero}".into(), cuerpo: "{total}".into() })).unwrap();
        let m = app.correo.redactar_documento(id, Some(vec!["otro@x.es".into()])).unwrap();
        assert_eq!((m.datos.asunto.as_str(), m.datos.cuerpo.as_str()), ("Su Factura nº 2600001", "121,00 €"));
        app.correo.guardar_plantilla(TipoDocumento::Factura, None).unwrap();
        assert_eq!(app.correo.plantilla(TipoDocumento::Factura).unwrap(), PlantillaCorreo::por_defecto(TipoDocumento::Factura));
        assert!(matches!(app.correo.redactar_documento(id, Some(vec![])), Err(ErrorApp::Validacion { .. })));
        app.correo.borrar(m.id).unwrap();
        assert!(app.correo.borrar(m.id).is_err());
    }
}
