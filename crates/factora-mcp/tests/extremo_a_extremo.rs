//! Prueba de extremo a extremo: un cliente MCP real maneja Factora sobre una base en memoria.

use factora_db::{BaseDatos, aplicacion};
use factora_mcp::ServidorFactora;
use rmcp::model::{CallToolRequestParams, CallToolResult, ClientConfig};
use rmcp::service::RunningService;
use rmcp::{ClientHandler, RoleClient, ServiceExt};
use serde_json::{Value, json};

#[derive(Clone, Default)]
struct Cliente;

impl ClientHandler for Cliente {
    fn get_info(&self) -> ClientConfig {
        ClientConfig::default()
    }
}

async fn conectar() -> RunningService<RoleClient, Cliente> {
    let (transporte_servidor, transporte_cliente) = tokio::io::duplex(64 * 1024);
    let servidor = ServidorFactora::new(aplicacion(BaseDatos::en_memoria().unwrap()));
    tokio::spawn(async move { servidor.serve(transporte_servidor).await.unwrap().waiting().await });
    Cliente.serve(transporte_cliente).await.unwrap()
}

async fn llamar(cliente: &RunningService<RoleClient, Cliente>, herramienta: &'static str, args: Value) -> CallToolResult {
    let args = args.as_object().cloned().unwrap_or_default();
    cliente.call_tool(CallToolRequestParams::new(herramienta).with_arguments(args)).await.unwrap()
}

fn datos(r: &CallToolResult) -> Value {
    assert_ne!(r.is_error, Some(true), "la herramienta falló: {r:?}");
    r.structured_content.clone().expect("resultado estructurado")
}

fn texto_error(r: &CallToolResult) -> Value {
    assert_eq!(r.is_error, Some(true), "se esperaba error: {r:?}");
    let texto = r.content.first().and_then(|c| c.as_text()).map(|t| t.text.clone()).unwrap();
    serde_json::from_str(&texto).unwrap()
}

#[tokio::test]
async fn publica_todas_las_herramientas() {
    let cliente = conectar().await;
    let mut nombres: Vec<_> = cliente.list_all_tools().await.unwrap().into_iter().map(|t| t.name.to_string()).collect();
    nombres.sort();
    assert_eq!(
        nombres,
        [
            "clientes_actualizar",
            "clientes_borrar",
            "clientes_crear",
            "clientes_listar",
            "clientes_obtener",
            "clientes_siguiente_codigo",
            "documento_calcular",
            "plazos_generar",
        ]
    );
}

#[tokio::test]
async fn ciclo_completo_de_clientes() {
    let cliente = conectar().await;

    let creado = datos(&llamar(&cliente, "clientes_crear", json!({"datos": {"nombre": "Ferretería Núñez", "nif": "75546719e"}})).await);
    assert_eq!(creado["codigo"], "000001");
    assert_eq!(creado["nif"], "75546719E");
    let id = creado["id"].as_i64().unwrap();

    let error = texto_error(&llamar(&cliente, "clientes_crear", json!({"datos": {"nombre": "Mal", "nif": "75546719A"}})).await);
    assert_eq!(error["tipo"], "validacion");
    assert_eq!(error["errores"][0]["campo"], "nif");

    let mut cambio = creado.clone();
    cambio["telefono"] = json!("959 000 000");
    let actualizado = datos(&llamar(&cliente, "clientes_actualizar", json!({"id": id, "datos": cambio})).await);
    assert_eq!(actualizado["telefono"], "959 000 000");

    let lista = datos(&llamar(&cliente, "clientes_listar", json!({"filtro": "núñez"})).await);
    assert_eq!(lista["total"], 1);

    let siguiente = datos(&llamar(&cliente, "clientes_siguiente_codigo", json!({})).await);
    assert_eq!(siguiente["codigo"], "000002");

    assert_eq!(llamar(&cliente, "clientes_borrar", json!({"id": id})).await.is_error, Some(false));
    let error = texto_error(&llamar(&cliente, "clientes_obtener", json!({"id": id})).await);
    assert_eq!(error["tipo"], "no_encontrado");
}

#[tokio::test]
async fn calcula_la_factura_de_referencia() {
    let cliente = conectar().await;
    let linea = |cantidad: &str, precio: &str, descuento: &str, iva: &str| {
        json!({"cantidad": cantidad, "precio": precio, "descuento": descuento, "iva": iva})
    };
    let totales = datos(
        &llamar(
            &cliente,
            "documento_calcular",
            json!({
                "lineas": [
                    linea("1", "0.005", "0", "21"),
                    linea("1", "0.005", "0", "21"),
                    linea("3", "10.333", "7.5", "21"),
                    linea("1.5", "19.99", "0", "10"),
                    linea("7", "0.155", "3", "4"),
                ],
                "condiciones": {"descuento_general": "5", "retencion": "21"}
            }),
        )
        .await,
    );
    assert_eq!(totales["base_imponible"], "56.75");
    assert_eq!(totales["retencion"], "11.92");
    assert_eq!(totales["total"], "53.44");
}

#[tokio::test]
async fn genera_plazos_a_meses() {
    let cliente = conectar().await;
    let plazos = datos(
        &llamar(
            &cliente,
            "plazos_generar",
            json!({
                "importe": "121",
                "fecha": "2026-10-20",
                "forma_pago": {"nombre": "30/60/90", "vencimientos": [
                    {"unidad": "meses", "cantidad": 1}, {"unidad": "meses", "cantidad": 2}, {"unidad": "meses", "cantidad": 3}
                ]}
            }),
        )
        .await,
    );
    let importes: Vec<_> = plazos["elementos"].as_array().unwrap().iter().map(|p| p["importe"].clone()).collect();
    assert_eq!(importes, [json!("40.33"), json!("40.33"), json!("40.34")]);
    assert_eq!(plazos["elementos"][2]["vencimiento"], "2027-01-20");
}
