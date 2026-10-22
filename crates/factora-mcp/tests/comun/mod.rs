//! Arnés de pruebas de extremo a extremo: un cliente MCP real contra un servidor Factora con un
//! directorio de empresas temporal. Cada módulo tiene su fichero en `tests/` que usa este arnés.

#![allow(dead_code, reason = "cada fichero de pruebas usa una parte del arnés")]

use std::sync::Arc;

use factora_app::{ClienteAeat, GestorCertificados, GestorEmpresas, Identidad, RelojSistema, SinCustodio};
use factora_certificados::{ArchivoEnDisco, LectorPkcs12};
use factora_db::AlmacenSqlite;
use factora_mcp::ServidorFactora;
use rmcp::model::{CallToolRequestParams, CallToolResult, ClientConfig};
use rmcp::service::RunningService;
use rmcp::{ClientHandler, RoleClient, ServiceExt};
use serde_json::{Value, json};

/// Las pruebas nunca hablan con la AEAT: cualquier envío que llegue hasta aquí es un fallo.
struct SinRed;

impl ClienteAeat for SinRed {
    fn enviar(&self, url: &str, _: &str, _: &Identidad) -> Result<String, String> {
        panic!("una prueba intentó conectar con {url}");
    }
}

#[derive(Clone, Default)]
pub struct ClientePrueba;

impl ClientHandler for ClientePrueba {
    fn get_info(&self) -> ClientConfig {
        ClientConfig::default()
    }
}

/// Sesión MCP; el directorio temporal se borra al soltarla.
pub struct Sesion {
    pub cliente: RunningService<RoleClient, ClientePrueba>,
    _directorio: tempfile::TempDir,
}

/// Servidor sin ninguna empresa abierta.
pub async fn sin_empresa() -> Sesion {
    let directorio = tempfile::tempdir().unwrap();
    // Sin llavero: las pruebas no tocan el del usuario.
    let certificados = GestorCertificados::new(
        Arc::new(LectorPkcs12),
        Arc::new(ArchivoEnDisco::new(directorio.path().join("certificados")).unwrap()),
        Arc::new(SinCustodio),
        Arc::new(RelojSistema),
    );
    let empresas = GestorEmpresas::new(Arc::new(AlmacenSqlite::new(directorio.path()).unwrap()))
        .con_maquetador(Arc::new(factora_print::MaquetadorTypst))
        .con_enviador_correo(Arc::new(factora_correo::EnviadorLettre))
        .con_envio_aeat(certificados.clone(), Arc::new(SinRed));
    let (transporte_servidor, transporte_cliente) = tokio::io::duplex(1 << 20);
    let servidor = ServidorFactora::new(empresas, certificados, None);
    tokio::spawn(async move { servidor.serve(transporte_servidor).await.unwrap().waiting().await });
    Sesion { cliente: ClientePrueba.serve(transporte_cliente).await.unwrap(), _directorio: directorio }
}

/// Servidor con la empresa de pruebas "ACME" creada y abierta (ejercicio 2026).
pub async fn con_empresa() -> Sesion {
    let sesion = sin_empresa().await;
    sesion
        .ok("empresas_crear", json!({"datos": {"nombre": "ACME", "nif": "12345671F", "ejercicio": 2026}}))
        .await;
    sesion
}

impl Sesion {
    pub async fn llamar(&self, herramienta: &'static str, args: Value) -> CallToolResult {
        let args = args.as_object().cloned().unwrap_or_default();
        self.cliente.call_tool(CallToolRequestParams::new(herramienta).with_arguments(args)).await.unwrap()
    }

    /// Llama a la herramienta y devuelve su resultado estructurado (o el texto si no lo hay);
    /// falla la prueba si la herramienta devuelve error.
    pub async fn ok(&self, herramienta: &'static str, args: Value) -> Value {
        let r = self.llamar(herramienta, args).await;
        assert_ne!(r.is_error, Some(true), "{herramienta} falló: {}", texto(&r));
        r.structured_content.clone().unwrap_or_else(|| Value::String(texto(&r)))
    }

    /// Llama a la herramienta esperando un error y devuelve el JSON de `ErrorApp`.
    pub async fn error(&self, herramienta: &'static str, args: Value) -> Value {
        let r = self.llamar(herramienta, args).await;
        assert_eq!(r.is_error, Some(true), "{herramienta} debía fallar: {r:?}");
        serde_json::from_str(&texto(&r)).unwrap_or_else(|_| panic!("error no JSON: {}", texto(&r)))
    }

    pub async fn herramientas(&self) -> Vec<String> {
        let mut nombres: Vec<_> =
            self.cliente.list_all_tools().await.unwrap().into_iter().map(|t| t.name.to_string()).collect();
        nombres.sort();
        nombres
    }
}

fn texto(r: &CallToolResult) -> String {
    r.content.first().and_then(|c| c.as_text()).map(|t| t.text.clone()).unwrap_or_default()
}
