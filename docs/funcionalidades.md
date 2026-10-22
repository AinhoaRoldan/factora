# Inventario de funcionalidades de FactuCont 5 y estado en Factora

Objetivo: ≥ 80 % de las funcionalidades (excluidos certificados y envíos a la AEAT).
Estado: ✅ hecho (núcleo + MCP + interfaz) · 🟡 parcial (falta interfaz u opciones) · ⬜ pendiente · ➖ excluido.
Cada fila cuenta igual. El porcentaje se recalcula al final.

## Ficheros
| # | Función | Estado |
|---|---|---|
| 1 | Empresas: alta, datos, selección, varias empresas | ✅ |
| 2 | Artículos (familias, 3 tarifas con margen, IVA, existencias, mínimos, proveedor) | ✅ |
| 3 | Clientes | ✅ |
| 4 | Proveedores | ✅ |
| 5 | Agentes y vendedores (comisiones, rutas) | ✅ |
| 6 | Facturas de ingresos | ✅ |
| 7 | Albaranes | ✅ |
| 8 | Presupuestos | ✅ |
| 9 | Ventas en mostrador (tiques) | ✅ |
| 10 | Gastos (facturas recibidas, epígrafes, deducible) | ✅ |
| 11 | Pedidos a proveedores (recepción) | ✅ |
| 12 | Bienes de inversión (amortización) | ✅ |
| 13 | Bancos: cuentas, movimientos, saldo, extracto | ✅ |
| 14 | Series de documentos | ✅ |
| 15 | Formas de pago y plazos, cobros | ✅ |
| 16 | Importar datos (desde FactuCont y desde CSV) | ✅ |
| 17 | Optimizar ficheros | ✅ |
| 18 | Copias de seguridad y restauración | ✅ |
| 19 | Seleccionar impresora / imprimir | ✅ |

## Editor de formatos e impresión
| # | Función | Estado |
|---|---|---|
| 20 | Impresión de documentos (factura, albarán, presupuesto, pedido, tique) a PDF | ✅ |
| 21 | Formatos personalizables (plantillas) | ✅ |
| 22 | Original, copia y duplicado | ✅ |
| 23 | Impresión de recibos | ✅ |

## Editar
| # | Función | Estado |
|---|---|---|
| 24 | Modificación automática de precios | ✅ |
| 25 | Asignar comisiones a artículos | ✅ |
| 26 | Asignar agentes a clientes por rutas | ✅ |
| 27 | Poner las existencias a cero | ✅ |
| 28 | Borrar un rango de documentos | ✅ |

## Contabilidad
| # | Función | Estado |
|---|---|---|
| 29 | Liquidación de IVA (modelo 303) | ✅ |
| 30 | Pago fraccionado IRPF (modelo 130) | ✅ |
| 31 | Retenciones (modelo 111) | ✅ |
| 32 | Retenciones por arrendamientos (modelo 115) | ✅ |
| 33 | Libros de facturas emitidas y recibidas | ✅ |
| 34 | Libro de bienes de inversión | ✅ |
| 35 | Libros para el contable (exportación) | ✅ |
| 36 | Reordenar gastos | ✅ |
| 37 | Clientes/proveedores que superan cantidad (347) | ✅ |
| 38 | Resúmenes anuales (390, 180, 190, 347) | ✅ |

## Operaciones
| # | Función | Estado |
|---|---|---|
| 39 | Facturar albaranes | ✅ |
| 40 | Facturar presupuestos | ✅ |
| 41 | Facturar ventas en mostrador | ✅ |
| 42 | Facturar pedidos (a gasto) | ✅ |
| 43 | Abonos de facturas (rectificativas) | ✅ |
| 44 | Reimprimir documentos | ✅ |

## Listados
| # | Función | Estado |
|---|---|---|
| 45 | Tarifa de precios | ✅ |
| 46 | Listado de existencias | ✅ |
| 47 | Inventario valorado | ✅ |
| 48 | Listado de documentos | ✅ |
| 49 | Ventas por forma de pago | ✅ |
| 50 | Listado de clientes y proveedores | ✅ |
| 51 | Liquidación de agentes | ✅ |
| 52 | Liquidación de vendedores | ✅ |
| 53 | Recibos y remesas bancarias (SEPA) | ✅ |
| 54 | Plazos pagados o pendientes | ✅ |

## Estadística
| # | Función | Estado |
|---|---|---|
| 55 | Consumo de artículos | ✅ |
| 56 | Consumo de clientes | ✅ |
| 57 | Consumidores de un artículo | ✅ |
| 58 | Cálculo del beneficio | ✅ |
| 59 | Consultar Veri*factu (registros locales) | ✅ |

## Correo-e
| # | Función | Estado |
|---|---|---|
| 60 | Enviar documentos por correo | ✅ |
| 61 | Administrador de correo y mensajes pendientes | ✅ |
| 62 | Configurar envío y correspondencia de formatos | ✅ |

## Otros
| # | Función | Estado |
|---|---|---|
| 63 | Etiquetas de correspondencia | ✅ |
| 64 | Etiquetas de artículos | ✅ |
| 65 | Suprimir (archivar) un ejercicio | ✅ |
| 66 | Configurar (opciones de funcionamiento, listas, epígrafes) | ✅ |
| 67 | Códigos de barras (EAN-13, Code39) | ✅ |
| 68 | Calculadora | ✅ |

## Tallas y colores
| # | Función | Estado |
|---|---|---|
| 69 | Artículos con tallas y colores | ✅ |
| 70 | Documentos, listados y etiquetas con tallas y colores | ✅ |

## Trazabilidad
| # | Función | Estado |
|---|---|---|
| 71 | Lotes en artículos y documentos | ✅ |
| 72 | Caducidad de lotes y trazar un lote | ✅ |

## Veri*factu y fiscal (sin envío)
| # | Función | Estado |
|---|---|---|
| 73 | Registro de facturación encadenado (huella SHA-256) y QR | ✅ |
| 74 | Certificados y envío a la AEAT | 🟡 almacén de certificados y envío Veri*factu al entorno de pruebas de la AEAT hechos y verificados (alta, anulación y cadena aceptadas); falta pantalla, producción (bloqueada), reintentos/subsanación y la declaración responsable |

Fila 19 (diferencia intencionada): no se elige impresora dentro de Factora. Imprimir (Ctrl+P en
documentos y mostrador) genera el PDF y lo abre con el visor de PDF del sistema, que ofrece su diálogo
de impresión con todas las impresoras instaladas; así no hay que mantener controladores ni colas de
impresión propias y el resultado es idéntico en pantalla, en papel y por correo. Original, copia y
duplicado (fila 22) los decide el backend según las impresiones anteriores; «Reimprimir» (fila 44) saca
un ejemplar al momento (Ctrl+Mayús+P). Formatos (fila 21): pantalla «Editor de formatos» con la
plantilla Typst de cada tipo, vista previa sin guardar con un documento real o de ejemplo, guardar
validado y restablecer. Listados y Estadística (48-58) se construyen con el catálogo de informes y se
exportan a PDF o CSV; Correo (60-62) tiene bandeja, mensajes libres, configuración SMTP/carpeta,
firma y plantillas por tipo; Veri*factu (59, 73) muestra los registros, verifica la cadena y el QR.

Filas 69-72 (módulo H): catálogo de tallas y colores (los de FactuCont por omisión), activación reversible,
combinaciones y existencias por artículo, códigos de barras compuestos (patrón `AAAAAAAATTCC`), lotes con
caducidad, reglas de documentos, informes (existencias por talla y color, consumo por talla y color, existencias
por lote, caducidad de lotes, trazar un lote), MCP (`tallas_*`, `colores_*`, `variantes_*`, `lotes_*`,
`trazar_lote`) e interfaz (Tallas y colores, Trazabilidad, pestañas del artículo y columnas de la rejilla). Fila 70:
los formatos de impresión reciben en cada línea `talla`, `color`, `lote` y `caducidad` (solo si la empresa usa
tallas, colores o trazabilidad) y `hay_tallas`/`hay_colores`/`hay_lotes`; el formato incorporado añade las columnas
Talla y Color y escribe «Lote … · Cad. …» bajo la descripción. Etiquetas de artículos «una por talla y color»
(`por_variantes`, también por MCP `etiquetas_articulos*`): cada combinación en uso con su talla y color impresos y el
código de barras compuesto del patrón Estándar; se puede elegir combinación a combinación. En las ventas, la celda
«Lote» ofrece los lotes con existencias del artículo por orden FEFO (los caducados al final) con caducidad y
existencias (`lotes_disponibles` por MCP), y sigue admitiendo escribir el lote.

Fila 38: cálculo, MCP e interfaz, y ficheros de presentación con el diseño de registro de la AEAT
(`fiscal::presentacion` y `fiscal::fichero390`): 347, 180 y 190 con registros de 500 posiciones en ISO-8859-1 y el
390 en el formato de importación de su formulario web (DR390e2025: páginas 1, 2, 2 bis, 3, 4, 6 y 7). Los datos que
Factora no tiene (actividad e IAE del 390, datos personales de las nóminas del 190, referencia catastral del 180…) se
dejan a cero o en blanco y se avisan al guardar. PDF de los libros (emitidas, recibidas, bienes de inversión) y del
resumen de los modelos 303, 130, 111, 115, 390, 180, 190 y 347 con la plantilla de listados (`fiscal::impresos`).
MCP `fiscal_fichero_modelo` y `fiscal_imprimir`; botones «Imprimir (PDF)» en cada apartado de Contabilidad y
«Fichero para la AEAT» en Resúmenes anuales. Sin contrastar con la AEAT: la separación de registros (CR LF) y
si el formulario del 390 exige las páginas vacías.

Fila 16: importador de carpetas de FactuCont 5 (empresa, configuración, listas, maestros y todos los documentos con
líneas y plazos) a una empresa nueva, con informe de omitidos y descuadres; también las tallas y colores
(`TALLASYC`, columna `CTC` de las líneas, listas y equivalencias de `Empresa.ini`) con las existencias de cada
combinación, y los lotes (`TRAZABIL`, columnas `LOTE` y `CADUCIDAD` de las líneas) con su caducidad y existencias
(formato en `docs/hallazgos-demo.md`). MCP `importacion_analizar` / `importacion_ejecutar` y asistente en la
bienvenida y en Utilidades. Importación de CSV en la empresa abierta (clientes, proveedores, artículos y formas de
pago): UTF-8 o Windows-1252 y separador `;`, `,` o tabulador detectados, columnas reconocidas por su nombre con
sinónimos (también los nombres de campo de FactuCont: `DESCRIPCIO`, `CORREOE`, `VENTA1`…) y editables, vista previa
con lo que pasará con cada fila, informe de filas rechazadas con el motivo y opción de actualizar o saltar los
existentes por código; MCP `importacion_csv_campos` / `importacion_csv_analizar` / `importacion_csv_ejecutar` y
apartado «Importar CSV» de Utilidades. En los datos de muestra de FactuCont no hay ningún CSV exportado por el
programa: si lo exporta con otro formato, se reconoce por los nombres de columna o se asignan a mano.

Filas 45-47, 50 y 52: informes `tarifa_precios`, `existencias`, `inventario` (también a una fecha pasada),
`listado_clientes`, `listado_proveedores` y `liquidacion_vendedores` de `SolicitudInforme`, descritos en
`catalogo()`: los muestra la pantalla genérica de informes y salen en PDF/CSV (`informes_*` por MCP). La
liquidación de agentes muestra ya el código y el nombre del agente y solo cuenta facturas (los tiques van a
vendedores). Filas 23 y 53: pantalla «Recibos y remesas» (recibos en PDF con importe en letra, remesa SEPA
CORE pain.008.001.02 con deshacer; IBAN, BIC y mandato en la ficha del cliente, identificador de acreedor en la
empresa; MCP `remesas_*`). Recibos manuales (la pestaña «Nuevos» de FactuCont: cliente, importe, vencimiento,
concepto y, si hace falta, cuenta y mandato propios; número «RM00001»; se imprimen y remesan como los demás y se
cambian o borran mientras no estén remesados). La remesa puede apuntar su abono en una cuenta de Bancos.
Devoluciones y rechazos: a mano (recibo, motivo SEPA AT-R3, fecha) o leyendo el fichero del banco —pain.002.001.03
de rechazos y de devoluciones según la guía de implantación de la banca española (AEB/CECA/UNACC, RB 2019), y
camt.054.001.02—, primero analizando y después registrando, sin duplicar si se lee dos veces; el recibo vuelve a
pendiente y, si la remesa se apuntó en Bancos, se apunta el cargo; se pueden anular. El XML pain.008 se valida
contra el XSD oficial de ISO 20022 (`crates/factora-core/esquemas`, prueba `xsd_*` con `xmllint`, marcada
`#[ignore]`) y sigue las reglas de esa guía (caracteres, longitudes, identificadores sin «/» inicial o final ni
«//», importes con dos decimales, NOTPROVIDED sin BIC, patrón de BIC del XSD). Filas 63-64: pantalla «Etiquetas»
(hojas A4 en rejilla configurable, EAN-13/EAN-8/Code39 dibujados en vectorial; MCP `etiquetas_*`). Pendiente en
remesas: la versión de octubre de 2025 de la guía española describe ya la presentación en pain.008.001.08 (no se
ha podido descargar para contrastarla); Factora genera pain.008.001.02, la versión de la guía RB 2019.

**Progreso**: se calcula como (✅ + 0,5 × 🟡) / filas no excluidas.
