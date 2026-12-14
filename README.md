# Factora

Programa de **facturación y gestión para autónomos y pymes de España**, de escritorio y
multiplataforma (Linux y Windows).

## Qué hace

- Varias empresas y ejercicios, con una base de datos por empresa.
- Maestros: clientes, proveedores, artículos (tarifas, existencias, tallas y colores, lotes),
  agentes, formas de pago y series de numeración.
- Ventas: presupuestos, pedidos, albaranes, facturas, tiques y facturas rectificativas.
- Compras y gastos: pedidos a proveedores, gastos y bienes de inversión con amortización.
- Cobros, recibos, remesas y bancos.
- Fiscal: IVA, recargo de equivalencia, retenciones y resúmenes trimestrales.
- **Veri\*factu**: registros con huella SHA-256 encadenada, código QR y envío a la AEAT con
  certificado electrónico.
- Impresión a PDF con plantillas editables, envío por correo, copias de seguridad e importación
  desde CSV.
- Servidor **MCP** que permite manejar la aplicación desde un agente de IA.

Lista completa en [docs/funcionalidades.md](docs/funcionalidades.md).

## Tecnologías

| Capa | Tecnología |
|---|---|
| Aplicación de escritorio | Tauri 2 |
| Interfaz | Svelte 5 + TypeScript + Tailwind (Vite) |
| Lógica | Rust (workspace de *crates*) |
| Base de datos | SQLite, un fichero por empresa, con migraciones |
| Dinero | `rust_decimal` (nunca `float`) |
| PDF | Typst embebido |
| Control por agentes | MCP (`rmcp`) |

## Estructura

```
crates/factora-core          Dominio: entidades, validación y cálculos (sin E/S)
crates/factora-app           Casos de uso y puertos (traits de repositorios, reloj…)
crates/factora-db            Adaptador SQLite
crates/factora-print         PDF con Typst
crates/factora-import        Importación de CSV y .dbf
crates/factora-correo        Envío por SMTP
crates/factora-certificados  Certificados electrónicos
crates/factora-aeat          Envío a la AEAT (Veri*factu)
crates/factora-mcp           Servidor MCP
app/src-tauri                Aplicación de escritorio (comandos Tauri)
app/src                      Interfaz Svelte
docs/                        Arquitectura, especificación por módulo y Veri*factu
```

Detalle de capas y convenciones en [docs/arquitectura.md](docs/arquitectura.md).

## Requisitos

- [Rust](https://rustup.rs/) (edición 2024)
- [Node.js](https://nodejs.org/) y npm
- Dependencias del sistema de Tauri 2: <https://v2.tauri.app/start/prerequisites/>

## Uso

Lanzar en modo desarrollo:

```bash
./lanzar.sh
```

Tests:

```bash
cargo test --workspace
cd app && npm test
```

Compilar la interfaz:

```bash
cd app && npm run build
```

## Estado

En desarrollo (versión 0.1.0). Plan de trabajo en [PLAN.md](PLAN.md).

## Autores

Proyecto de jjvalle y Ainhoa Roldán, hecho con agentes de IA para aprender a usarlos en un proyecto real.

Los datos personales que aparecen en el código y en los tests (NIF, correos, certificados) son ficticios.
