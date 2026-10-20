# Factora — plan de trabajo

Programa de facturación y gestión para pymes y autónomos (España), multiplataforma
(Windows + Linux), inspirado en la funcionalidad de FactuCont 5 de Binarema.

## Principios

- **Sala limpia.** La funcionalidad se toma del manual, la ayuda y el uso de la demo.
  No se copia ni se traduce código de FactuCont. La licencia prohíbe "traducción,
  adaptación o transformación", así que **no se decompila el ejecutable para reproducirlo**.
  Ghidra queda reservado, si hiciera falta, a formatos de datos que haya que leer para
  el importador (interoperabilidad, art. 100 LPI / Directiva 2009/24/CE art. 6).
- **Nada propietario en git.** `descargas/` y `re/demo_sfx/`, `re/prog2/`, `re/ayuda_html/`
  están en `.gitignore`.
- **Diseño SOLID.** Cada crate con una responsabilidad (cálculo, persistencia, fiscal,
  impresión, importación); la lógica depende de *traits* (repositorios, reloj, firma,
  cliente AEAT), no de implementaciones concretas, para poder sustituirlas en tests.
  La interfaz (Tauri) y el MCP son adaptadores finos sobre los mismos casos de uso.
- **Controlable por MCP.** Un servidor MCP (`factora-mcp`) expone los casos de uso de la
  aplicación (empresas, maestros, documentos, cálculo, listados, Veri*factu en modo pruebas)
  para que un agente pueda manejar y probar Factora de punta a punta sin la interfaz gráfica.
- **Cumplimiento desde el diseño:** Veri\*factu (FactuCont ya lo tiene, es requisito
  mínimo), factura rectificativa en vez de editar facturas emitidas, numeración por series.

## Stack

| Capa | Elección |
|---|---|
| App de escritorio | Tauri 2 |
| Interfaz | Svelte 5 + TypeScript + Tailwind, TanStack Table para rejillas |
| Lógica | Rust (workspace: `core`, `db`, `fiscal`, `print`, `import`, `app`, `mcp`) |
| Control por agentes | Servidor MCP (`rmcp`) sobre los mismos casos de uso que la UI |
| Base de datos | SQLite (`sqlx`, migraciones) — un fichero por empresa |
| Dinero | `rust_decimal` (nunca `f64`) |
| Impresión/PDF | Typst embebido, plantillas editables |
| Veri\*factu | huella SHA-256 encadenada, QR (`qrcode`), XML de registro, envío AEAT (fase posterior) |

## Lo que ya sabemos de FactuCont (ingeniería inversa legítima, sin decompilar)

- Delphi + BDE. Los datos son **dBase (versión 0x03) (`.dbf`) con la extensión renombrada**:
  `._bf` = `.dbf`, `._dx` = índice `.mdx`, `._mt` = plantillas de formato (INI de texto),
  `._tf` = textos RTF. El esquema completo de las tablas está en `re/esquema_tablas.txt`.
  El importador será sencillo.
- Módulos: el índice de la ayuda está en `re/indice_ayuda.txt` (es nuestra especificación funcional).
- Demo instalada en el prefijo `~/.wine-factucont` (`C:\Binarema\FC5`), arranque con
  `tools/factucont.sh`.

## Fases

### Fase 0 — Especificación (en curso)
1. Recorrer la demo pantalla a pantalla y anotar campos, atajos y flujos.
2. Crear una empresa de prueba con datos ficticios y ver dónde y cómo guarda los `.dbf`
   (por empresa y ejercicio), y dónde guarda las líneas de los documentos.
3. Escribir `docs/spec/*.md` por módulo, a partir de la ayuda y lo observado.

### Fase 1 — Esqueleto (MVP técnico)
- Workspace Rust + Tauri + Svelte, CI para Linux y Windows.
- Modelo de datos y migraciones: empresa, ejercicio, series, clientes, proveedores,
  artículos, agentes, formas de pago, tipos de IVA/RE/retención.
- Pantalla genérica de "fichero" (lista + búsqueda + editor) reutilizable: es el patrón
  de toda la aplicación.

### Fase 2 — Facturación (el núcleo)
- Presupuestos → pedidos → albaranes → facturas (+ ventas en mostrador).
- Facturar albaranes/presupuestos/pedidos, abonos (rectificativas).
- Cálculo de bases por tipo de IVA, recargo de equivalencia, retención IRPF, descuentos.
- Cobros y vencimientos (plazos, recibos, remesas SEPA más adelante).
- Impresión PDF con plantillas y envío por correo.
- **Veri\*factu**: registro de alta/anulación, encadenado, QR en la factura.

### Fase 3 — Gastos y contabilidad fiscal
- Fichero de gastos, bienes de inversión.
- Libros registro de facturas emitidas/recibidas, modelos 303, 130, 111, 115, 347, 390
  (generación de fichero para la sede electrónica de la AEAT).

### Fase 4 — Listados, estadísticas, extras
- Tarifas, existencias, inventario, consumos, beneficio, liquidación de agentes.
- Bancos (cuentas, extractos), etiquetas, códigos de barras EAN13/Code39.
- Tallas y colores, trazabilidad por lotes.

### Fase 5 — Migración y distribución
- Importador desde FactuCont (`._bf`/`.dbf`).
- Instaladores: MSI/NSIS (Windows), AppImage/deb/rpm (Linux). Copias de seguridad.
- Más adelante: Facturae / factura electrónica B2B, versión en red.

## Herramientas en el repo
- `tools/dbf_schema.py` — vuelca el esquema de ficheros DBF de FactuCont.
- `tools/chm_extract/` — extractor de CHM en Rust.
- `tools/factucont.sh` — lanza la demo en Wine.
- `tools/ayuda_a_texto.py` — convierte la ayuda extraída en un .txt por menú (`re/ayuda_txt/`, fuera de git).

Checklist de tareas: [TAREAS.md](TAREAS.md). Icono: `assets/icon.svg`.

## Servidor MCP (`crates/factora-mcp`)

- Arranque: `cargo run -q -p factora-mcp -- [--db RUTA]` (o `FACTORA_DB`). Sin ruta usa la misma
  base de datos que la app de escritorio (`<datos de usuario>/es.factora.app/factora.sqlite`), en
  modo WAL para que ambas puedan tenerla abierta a la vez.
- Registrado para Claude Code en `.mcp.json` (servidor `factora`).
- Herramientas: `clientes_listar`, `clientes_obtener`, `clientes_siguiente_codigo`,
  `clientes_crear`, `clientes_actualizar`, `clientes_borrar`, `documento_calcular`, `plazos_generar`.
  Cada caso de uso nuevo se publica aquí y se prueba en `tests/extremo_a_extremo.rs`.
