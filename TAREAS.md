# Checklist de tareas

Detalle de cada fase en [PLAN.md](PLAN.md). Marca `[x]` al terminar; `[~]` = en curso.

## Fase 0 — Especificación
- [x] Descargar demo, manual y ayuda; instalar la demo en Wine (`tools/factucont.sh`)
- [x] Esquema de tablas DBF (`re/esquema_tablas.txt`) e índice de la ayuda (`re/indice_ayuda.txt`)
- [x] Identidad visual: paleta e icono (`assets/icon.svg`)
- [x] 0.1 Especificación funcional por módulo en `docs/spec/` (redactada con palabras propias a partir de la ayuda)
- [~] 0.2 Ejecutar el guion de pruebas de la demo (`docs/guion-demo.md`): estructura de datos, series, cálculo de totales, plazos, Veri*factu
- [ ] 0.3 Volcar el esquema de las tablas generadas (líneas, contadores, ejercicios) y completar el modelo de datos
- [ ] 0.4 Capturas de las pantallas principales de la demo como referencia de flujos (no de diseño)
- [ ] 0.5 Verificar la normativa (Veri*factu, diseños de registro AEAT) contra fuentes oficiales y revisar la especificación y cerrar el alcance del MVP

## Fase 1 — Esqueleto
- [x] 1.1 Workspace Rust (`crates/core`, `db`, `fiscal`, `print`, `import`, `mcp`) + app Tauri 2 + Svelte 5 + Tailwind, diseño SOLID (casos de uso tras traits). Los crates fiscal/print/import se crearán al llegar a sus módulos
- [x] 1.2 Tokens de diseño (paleta claro/oscuro) e icono en todos los tamaños
- [ ] 1.3 CI: build y tests en Linux y Windows
- [ ] 1.4 SQLite + migraciones: empresa, ejercicios, series de numeración
- [~] 1.5 Maestros (hecho: clientes): clientes, proveedores, artículos, agentes, formas de pago, tipos de IVA/RE/IRPF, bancos
- [ ] 1.6 Componente genérico "fichero": lista, búsqueda, editor, atajos de teclado
- [ ] 1.7 Selector de empresa/ejercicio y copias de seguridad básicas
- [~] 1.8 Servidor MCP (hecho: clientes, cálculo y plazos) `factora-mcp`: herramientas para empresas, maestros y documentos; tests end-to-end vía MCP

## Fase 2 — Facturación
- [x] 2.1 Motor de cálculo de documentos (bases por IVA, RE, IRPF, descuentos) con tests exhaustivos
- [ ] 2.2 Presupuestos, pedidos, albaranes, ventas en mostrador
- [ ] 2.3 Facturas: emisión, numeración por series, inmutabilidad
- [ ] 2.4 Conversión de documentos (facturar albaranes/presupuestos/pedidos/mostrador)
- [ ] 2.5 Rectificativas (abonos)
- [ ] 2.6 Cobros, vencimientos, plazos y recibos
- [ ] 2.7 Veri*factu: registros de alta/anulación, huella encadenada, QR, registro de eventos
- [ ] 2.8 Veri*factu: envío a la AEAT y consulta de estado
- [ ] 2.9 Impresión PDF con plantillas Typst
- [ ] 2.10 Envío de documentos por correo electrónico

## Fase 3 — Gastos y fiscal
- [ ] 3.1 Gastos y bienes de inversión
- [ ] 3.2 Libros registro de facturas emitidas y recibidas
- [ ] 3.3 Modelos 303, 130, 111, 115
- [ ] 3.4 Modelos 347, 390, 180, 190
- [ ] 3.5 Libros para el asesor (exportación)

## Fase 4 — Listados y extras
- [ ] 4.1 Listados: tarifas, existencias, inventario, documentos, clientes/proveedores
- [ ] 4.2 Estadísticas: consumos, beneficio, liquidación de agentes/vendedores
- [ ] 4.3 Bancos: cuentas, saldo, extracto
- [ ] 4.4 Etiquetas y códigos de barras (EAN13, Code39)
- [ ] 4.5 Tallas y colores
- [ ] 4.6 Trazabilidad por lotes y caducidades

## Fase 5 — Migración y distribución
- [ ] 5.1 Importador desde FactuCont (`._bf`/`.dbf`)
- [ ] 5.2 Instaladores Windows (MSI/NSIS) y Linux (AppImage/deb/rpm)
- [ ] 5.3 Actualizaciones automáticas
- [ ] 5.4 Facturae y factura electrónica B2B
