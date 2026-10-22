//! Casos de uso de Factora.
//!
//! Los servicios dependen solo de los puertos definidos aquí ([`RepositorioClientes`]…), nunca
//! de una base de datos concreta. Los adaptadores (SQLite, interfaz Tauri, servidor MCP) se
//! conectan a través de [`Aplicacion`], de modo que la interfaz y el MCP ejecutan exactamente
//! la misma lógica.

mod bancos;
mod bienes;
mod borrado;
mod calculo;
mod certificados;
mod clientes;
mod cobros;
mod codigos_barras;
mod configuracion;
mod copias;
mod copias_masivas;
mod cierre_masivo;
mod copiar_configuracion;
mod empresas_csv;
mod importacion_masiva;
mod multiempresa;
mod panorama_fiscal;
mod correo;
mod documentos;
mod ejercicios;
mod empresa;
mod envio_aeat;
mod envio_empresas;
mod error;
mod fiscal;
mod impresion;
mod informes;
mod agentes;
mod articulos;
mod avisos;
mod catalogos;
mod declaracion;
mod edicion;
mod proveedores;
#[cfg(test)]
mod pruebas;
mod reglas;
mod reloj;
mod verifactu;
mod importacion;
mod importacion_csv;
mod recibos;
mod devoluciones;
mod etiquetas;
mod variantes;
mod trazabilidad;

use std::sync::Arc;

use factora_core::calculo::RecargoVigente;
use factora_core::fiscal::epigrafes::ClasificadorPorNombre;

pub use bancos::{CuentaConSaldo, RepositorioBancos, Saldo, ServicioBancos};
pub use bienes::{RepositorioBienes, ServicioBienes};
pub use borrado::{DocumentoOmitido, InformeBorrado, RangoDocumentos, ServicioBorradoRango};
pub use calculo::ServicioCalculo;
pub use certificados::{
    AccionEnBloque, ArchivoCertificados, CustodioClaves, ErrorLectura, FalloEnBloque, FicheroPorImportar, GestorCertificados,
    Identidad, IndiceUsos, InformeCarpeta, LectorCertificados, ResultadoEnBloque, ResultadoFichero, ResumenCertificado,
    SinCustodio, SituacionFichero, UsoCertificado,
};
pub use clientes::{RepositorioClientes, ServicioClientes};
pub use cobros::{CobroPlazo, ResultadoCobro, ServicioCobros};
pub use codigos_barras::{CodigoBarras, ServicioCodigosBarras};
pub use configuracion::{ReglaLimiteTiques, RepositorioConfiguracion, ServicioConfiguracion};
pub use correo::{EnviadorCorreo, RepositorioCorreo, ResultadoEnvio, ServicioCorreo};
pub use copias::{
    ArchivoCopias, DatosCopia, EXTENSION_COPIA, InfoCopia, InformeOptimizacion, MantenimientoBase, ManifiestoCopia,
    OpcionesRestauracion, ServicioMantenimiento,
};
pub use cierre_masivo::{EstadoCierre, InformeCierre, ResultadoCierreEmpresa, SolicitudCierre};
pub use copias_masivas::{InformeCopiaMasiva, RepositorioAjustes, ResultadoCopiaEmpresa};
pub use copiar_configuracion::{
    CambioConfiguracion, ElementoConfiguracion, EstadoCopiaConfiguracion, InformeCopiaConfiguracion,
    ResultadoCopiaConfiguracion, SolicitudCopiaConfiguracion,
};
pub use empresas_csv::{
    AccionEmpresaCsv, FilaEmpresaCsv, InformeEmpresasCsv, OpcionesEmpresasCsv, ResumenEmpresasCsv, VistaPreviaEmpresasCsv,
};
pub use importacion_masiva::{
    CifrasImportacion, EstadoImportacionEmpresa, InformeImportacionMasiva, OpcionesImportacionMasiva,
    ResultadoImportacionEmpresa,
};
pub use multiempresa::{Avance, Progreso, sin_progreso};
pub use panorama_fiscal::{ImpuestoTrimestre, ImpuestosEmpresa, InformeImpuestos, SolicitudImpuestos};
pub use documentos::{OpcionesConversion, PropuestaTercero, RepositorioDocumentos, ServicioDocumentos};
pub use ejercicios::{ReglaEjercicioCerrado, RepositorioEjercicios, ServicioEjercicios};
pub use empresa::{AlmacenEmpresas, GestorEmpresas, RepositorioEmpresa, ServicioEmpresa};
pub use declaracion::{SISTEMA_CODIGO, SISTEMA_NOMBRE, declaracion_responsable};
pub use envio_aeat::{
    ClienteAeat, CorreccionRegistro, EstadoEnvioAutomatico, FabricanteSif, RegistroConProblema, PRODUCCION_HABILITADA, RegistroParaEnviar, RepositorioEnviosAeat, ResultadoEnvioAeat, ServicioEnvioAeat,
    SituacionCertificado, SituacionEnvio, VistaPreviaEnvio,
};
pub use envio_empresas::{
    EnvioDeEmpresa, EnvioMultiempresa, FalloDeEmpresa, InformePaso, MAX_REVISIONES_POR_PASO, ResumenEnvioEmpresa, VIGENCIA_LISTA,
};
pub use error::{ErrorApp, ErrorRepositorio};
pub use impresion::{
    DocumentoImprimible, EmpresaImprimible, GrupoImprimible, LineaImprimible, Maquetador, PlazoImprimible,
    RepositorioImpresion, ServicioImpresion, TerceroImprimible,
};
pub use agentes::{RepositorioAgentes, ServicioAgentes};
pub use articulos::{ActualizarPrecioCompra, RepositorioArticulos, ServicioArticulos};
pub use avisos::{AvisoAlbaranes, ServicioAvisos};
pub use catalogos::{RepositorioFormasPago, RepositorioListas, ServicioFormasPago, ServicioListas};
pub use edicion::{ResultadoEdicion, ServicioEdicion};
pub use fiscal::{Exportacion, FicheroExportado, Impreso, ModeloFichero, RepositorioFiscal, ServicioFiscal};
pub use informes::{
    DescripcionInforme, MenuInforme, ParametroInforme, ServicioInformes, SolicitudInforme, TipoParametro,
};
pub use proveedores::{RepositorioProveedores, ServicioProveedores};
pub use reglas::{EfectoDocumentos, ReglaDocumentos};
pub use reloj::{Reloj, RelojFijo, RelojSistema};
pub use verifactu::{GeneradorRegistro, RegistroFiscal, RepositorioVerifactu, ServicioVerifactu};
pub use importacion_csv::{
    AccionFila, Existentes, FilaCsv, InformeCsv, OpcionesCsv, ResumenCsv, ServicioImportacionCsv, VistaPreviaCsv,
};
pub use importacion::{
    AnalisisFactuCont, ArticuloFactuCont, BaseFactuCont, ClaveDocumento, ClienteFactuCont, CombinacionFactuCont,
    DatosFactuCont, Descuadre, DocumentoFactuCont, EmpresaFactuCont, Importacion, InformeImportacion, LectorFactuCont,
    LoteFactuCont, Omision, Recuento, ServicioImportacion, TablaFactuCont,
};
pub use recibos::{
    DatosRemesa, ReciboImprimible, ReciboManualDetallado, ReciboOmitido, ReciboPendiente, ReciboRemesado,
    RecibosImprimibles, Remesa, RepositorioRecibosManuales, RepositorioRemesas, RepositorioSepa, ResultadoRemesa,
    ResumenRemesa, ServicioRecibos, SolicitudRemesa,
};
pub use devoluciones::{
    DatosDevolucion, Devolucion, DevolucionDetallada, LineaDevolucion, RepositorioDevoluciones,
    ResultadoFicheroDevoluciones, ServicioDevoluciones, SolicitudDevolucion,
};
pub use etiquetas::{
    EtiquetaArticuloElegida, EtiquetaCorrespondencia, EtiquetaImprimible, EtiquetasImprimibles, HojaImprimible,
    OrigenEtiquetas, Seleccion, ServicioEtiquetas, SolicitudCorrespondencia, SolicitudEtiquetasArticulos,
};
pub use variantes::{FiltroExistenciasVariantes, LecturaCodigo, ReglaVariantes, RepositorioVariantes, ServicioVariantes};
pub use trazabilidad::{DIAS_AVISO_CADUCIDAD, ReglaTrazabilidad, RepositorioLotes, ServicioTrazabilidad};

/// Todos los puertos de persistencia de una empresa. Un adaptador (p. ej. la base SQLite)
/// implementa cada trait; al añadir un módulo nuevo se añade aquí su repositorio.
pub trait Repositorios:
    RepositorioEmpresa
    + RepositorioClientes
    + RepositorioDocumentos
    + RepositorioImpresion
    + RepositorioVerifactu
    + RepositorioCorreo
    + RepositorioArticulos
    + RepositorioProveedores
    + RepositorioAgentes
    + RepositorioFormasPago
    + RepositorioListas
    + RepositorioBienes
    + RepositorioFiscal
    + RepositorioBancos
    + RepositorioConfiguracion
    + RepositorioEjercicios
    + MantenimientoBase
    + RepositorioRemesas
    + RepositorioRecibosManuales
    + RepositorioDevoluciones
    + RepositorioVariantes
    + RepositorioLotes
    + RepositorioEnviosAeat
    + 'static
{
}

impl<T> Repositorios for T where
    T: RepositorioEmpresa
        + RepositorioClientes
        + RepositorioDocumentos
        + RepositorioImpresion
        + RepositorioVerifactu
        + RepositorioCorreo
        + RepositorioArticulos
        + RepositorioProveedores
        + RepositorioAgentes
        + RepositorioFormasPago
        + RepositorioListas
        + RepositorioBienes
        + RepositorioFiscal
        + RepositorioBancos
        + RepositorioConfiguracion
        + RepositorioEjercicios
        + MantenimientoBase
        + RepositorioRemesas
        + RepositorioRecibosManuales
        + RepositorioDevoluciones
        + RepositorioVariantes
        + RepositorioLotes
        + RepositorioEnviosAeat
        + 'static
{
}

/// Casos de uso de la empresa abierta. Es lo único que ven los adaptadores.
#[derive(Clone)]
pub struct Aplicacion {
    pub empresa: ServicioEmpresa,
    pub clientes: ServicioClientes,
    pub documentos: ServicioDocumentos,
    pub calculo: ServicioCalculo,
    pub impresion: ServicioImpresion,
    pub verifactu: ServicioVerifactu,
    pub envio_aeat: ServicioEnvioAeat,
    pub informes: ServicioInformes,
    pub correo: ServicioCorreo,
    pub articulos: ServicioArticulos,
    pub proveedores: ServicioProveedores,
    pub agentes: ServicioAgentes,
    pub formas_pago: ServicioFormasPago,
    pub listas: ServicioListas,
    pub edicion: ServicioEdicion,
    pub bienes: ServicioBienes,
    pub fiscal: ServicioFiscal,
    pub bancos: ServicioBancos,
    pub cobros: ServicioCobros,
    pub configuracion: ServicioConfiguracion,
    pub ejercicios: ServicioEjercicios,
    pub mantenimiento: ServicioMantenimiento,
    pub borrado: ServicioBorradoRango,
    pub recibos: ServicioRecibos,
    pub devoluciones: ServicioDevoluciones,
    pub etiquetas: ServicioEtiquetas,
    pub variantes: ServicioVariantes,
    pub trazabilidad: ServicioTrazabilidad,
    pub avisos: ServicioAvisos,
    pub importacion_csv: ServicioImportacionCsv,
}

impl Aplicacion {
    pub fn new<R: Repositorios>(repositorios: Arc<R>) -> Self {
        Self::con_reloj(repositorios, Arc::new(RelojSistema))
    }

    /// Como [`Aplicacion::new`] pero con otro reloj (pruebas, simulaciones).
    pub fn con_reloj<R: Repositorios>(repositorios: Arc<R>, reloj: Arc<dyn Reloj>) -> Self {
        let recargos = Arc::new(RecargoVigente);
        let verifactu =
            ServicioVerifactu::new(repositorios.clone(), repositorios.clone(), repositorios.clone(), reloj.clone());
        let impresion =
            ServicioImpresion::new(
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
            );
        let fiscal = ServicioFiscal::new(
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            Arc::new(ClasificadorPorNombre),
            reloj.clone(),
        );
        let bienes = ServicioBienes::new(repositorios.clone(), repositorios.clone());
        let variantes = ServicioVariantes::new(repositorios.clone(), repositorios.clone(), repositorios.clone());
        let trazabilidad = ServicioTrazabilidad::new(
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            reloj.clone(),
        );
        let ejercicio_cerrado = Arc::new(ReglaEjercicioCerrado::new(repositorios.clone()));
        let documentos = ServicioDocumentos::new(
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            recargos.clone(),
            reloj.clone(),
        )
        .con_maestros(repositorios.clone(), repositorios.clone())
        .con_configuracion(repositorios.clone())
        .con_registro_fiscal(Arc::new(verifactu.clone()))
        .con_regla(ejercicio_cerrado.clone())
        .con_regla(Arc::new(ReglaLimiteTiques::new(repositorios.clone())))
        .con_regla(Arc::new(ReglaVariantes::new(repositorios.clone())))
        .con_regla(Arc::new(ReglaTrazabilidad::new(trazabilidad.clone())))
        .con_efecto(Arc::new(ActualizarPrecioCompra::new(repositorios.clone(), repositorios.clone())));
        let mantenimiento = ServicioMantenimiento::new(repositorios.clone(), repositorios.clone(), reloj.clone());
        let bancos = ServicioBancos::new(repositorios.clone(), repositorios.clone(), repositorios.clone(), reloj.clone());
        let recibos = ServicioRecibos::new(
            documentos.clone(),
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            repositorios.clone(),
            reloj.clone(),
        )
        .con_bancos(bancos.clone());
        let empresa = ServicioEmpresa::new(repositorios.clone());
        let clientes = ServicioClientes::new(repositorios.clone()).con_agentes(repositorios.clone());
        let articulos = ServicioArticulos::new(repositorios.clone(), repositorios.clone(), repositorios.clone());
        let proveedores = ServicioProveedores::new(repositorios.clone());
        let formas_pago = ServicioFormasPago::new(repositorios.clone());
        let importacion_csv = ServicioImportacionCsv::new(
            clientes.clone(),
            proveedores.clone(),
            articulos.clone(),
            formas_pago.clone(),
            empresa.clone(),
        );
        Self {
            empresa,
            clientes,
            documentos: documentos.clone(),
            impresion: impresion.clone(),
            correo: ServicioCorreo::new(
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                impresion,
                reloj.clone(),
            ),
            informes: ServicioInformes::new(repositorios.clone()).con_maestros(
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
                repositorios.clone(),
            )
            .con_variantes(variantes.clone(), trazabilidad.clone()),
            envio_aeat: ServicioEnvioAeat::new(repositorios.clone(), repositorios.clone(), repositorios.clone(), repositorios.clone(), reloj.clone()),
            verifactu,
            calculo: ServicioCalculo::new(recargos),
            articulos,
            proveedores,
            agentes: ServicioAgentes::new(repositorios.clone()),
            formas_pago,
            listas: ServicioListas::new(repositorios.clone()),
            edicion: ServicioEdicion::new(repositorios.clone(), repositorios.clone(), repositorios.clone()),
            bienes,
            fiscal,
            cobros: ServicioCobros::new(documentos.clone(), bancos.clone(), reloj.clone()),
            bancos,
            configuracion: ServicioConfiguracion::new(repositorios.clone()),
            ejercicios: ServicioEjercicios::new(repositorios.clone(), repositorios.clone(), mantenimiento.clone(), reloj.clone()),
            mantenimiento,
            borrado: ServicioBorradoRango::new(documentos.clone(), ejercicio_cerrado),
            devoluciones: ServicioDevoluciones::new(recibos.clone(), repositorios.clone()),
            recibos,
            avisos: ServicioAvisos::new(repositorios.clone(), repositorios.clone(), reloj),
            etiquetas: ServicioEtiquetas::new(repositorios.clone(), repositorios.clone(), repositorios.clone(), repositorios),
            variantes,
            trazabilidad,
            importacion_csv,
        }
    }

    /// Inyecta el almacén de certificados y el cliente HTTPS de la AEAT (los pone el adaptador).
    pub fn con_envio_aeat(mut self, certificados: GestorCertificados, cliente: Arc<dyn ClienteAeat>) -> Self {
        self.configuracion = self.configuracion.clone().con_uso_certificados(certificados.clone(), self.empresa.clone());
        self.envio_aeat = self.envio_aeat.con_certificados(certificados).con_cliente(cliente);
        self
    }

    /// Inyecta el maquetador de PDF (lo hacen los adaptadores de escritorio y MCP).
    pub fn con_maquetador(mut self, maquetador: Arc<dyn Maquetador>) -> Self {
        self.impresion = self.impresion.con_maquetador(maquetador.clone());
        self.correo = self.correo.con_impresion(self.impresion.clone());
        self.recibos = self.recibos.con_maquetador(maquetador.clone());
        self.etiquetas = self.etiquetas.con_maquetador(maquetador);
        self
    }

    /// Inyecta el transporte de correo (SMTP o carpeta).
    pub fn con_enviador_correo(mut self, enviador: Arc<dyn EnviadorCorreo>) -> Self {
        self.correo = self.correo.con_enviador(enviador);
        self
    }
}
