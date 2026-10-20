# 02 — Maestros: Artículos, Clientes, Proveedores, Agentes y Vendedores

Fuentes: ayuda de FactuCont 5 (menú Ficheros: Artículos, Clientes, Proveedores, Agentes
y Vendedores; referencias a configuración de empresa, liquidaciones, tallas/colores,
trazabilidad y códigos de barras) y `re/esquema_tablas.txt`. Redacción propia.

Notación de tipos DBF: `C n` carácter de n; `N n,d` numérico; `F n,d` flotante;
`L` lógico; `D` fecha (AAAAMMDD).

Todos los maestros siguen el patrón de ventana de fichero + editor descrito en
`00-interfaz-general.md` §2–§6.

---

## Relaciones (visión de conjunto)

| desde | campo | hacia | cómo se enlaza en FactuCont |
|---|---|---|---|
| Artículo | `PROVEEDOR C40` | Proveedor | por **nombre** (texto), no por código |
| Artículo | `FAMILIA C14` | lista Familias (config.) | texto libre, 14 caracteres |
| Artículo | `IVA F1` | tabla de impuestos (config.) | **posición** en la tabla, no porcentaje |
| Cliente | `AGENTE C3` | Agente | por **código** |
| Cliente | `RUTA C20` | lista Rutas (config.) | texto |
| Cliente/Proveedor | `FORMAPAGO C20` | lista Formas de pago | texto interpretado (ver Clientes regla 7) |
| Proveedor | `EPIGRAFE N1` | epígrafes de gasto (Empresa) | posición 1–10 |
| Documentos | `NOMBREF C40`, `CIF` | Cliente/Proveedor | se copian los datos fiscales; la identidad efectiva es el **nombre fiscal** |
| Documentos | `AGENTE C20` | Agente | por **nombre** |
| Líneas (`Conteni`) | `CODIGO C14` | Artículo | por código |
| Tallas/colores (`Tallasyc`) | `CTC C25` | Artículo + talla + color | clave compuesta en texto |
| Lotes (`Trazabil`) | `CODIGO C14` + `LOTE C10` | Artículo | por código |

Consecuencia: en FactuCont, nombres de cliente (fiscal), proveedor y agente funcionan como
identificador; si hay dos iguales, siempre se toma el primero introducido.

---

## Artículos

**Propósito**
Catálogo de productos y servicios con precios de compra, hasta tres tarifas de venta,
IVA, descuento, comisión y control de existencias.

**Datos** (`Articulo._bf`, longitud de registro 289)

| campo | tipo | descripción | origen |
|---|---|---|---|
| Código | texto 14 | campo primario; numérico o alfanumérico; legible por lector de códigos de barras | `CODIGO C14` |
| Descripción | texto 100, una línea | texto que aparece en documentos; al imprimir se parte en varias líneas si no cabe | `DESCRIPCIO C100` |
| Familia | texto 14 | clasificación; desplegable con la lista de familias | `FAMILIA C14` |
| Proveedor | texto 40 | nombre del proveedor habitual (selector) | `PROVEEDOR C40` |
| Referencia del proveedor | texto 14 | código del artículo en el catálogo del proveedor | `RFAPROV C14` |
| Precio de compra | decimal 12,5 | coste unitario | `COMPRA F12,5` |
| Margen 1 / 2 / 3 | decimal 7,2 (%) | beneficio sobre compra para cada tarifa | `MARGEN1..3 F7,2` |
| Tarifa 1 / 2 / 3 (precio de venta) | decimal 12,5 | precios de venta | `VENTA1..3 F12,5` |
| Descuento | decimal 6,2 (%) | descuento propio del artículo aplicado automáticamente en documentos | `DESCUENTO F6,2` |
| Siempre sin descuento | booleano | el descuento del cliente no se aplica a este artículo | `SINDTO L` |
| Comisión | decimal 6,2 (%) | comisión para el agente en liquidación por artículos | `COMISION F6,2` |
| IVA incluido | booleano | los precios (compra y ventas) de la ficha incluyen IVA | `IVAINCL L` |
| IVA | entero 1 dígito | posición en la tabla de tipos IVA/RE de la empresa | `IVA F1` |
| Existencias | decimal 11,3 | stock actual; admite decimales y negativos | `STOCK F11,3` |
| Existencias mínimas | decimal 11,3 | umbral para el listado de bajo mínimos | `STOCKMIN F11,3` |
| (tallas/colores) Existencias por combinación | rejilla | stock y mínimo por talla×color | `Tallasyc.CTC C25`, `STOCK`, `STOCKMIN F11,3` |
| (trazabilidad) Lotes | rejilla | lote, caducidad y stock por lote | `Trazabil.LOTE C10`, `CADUCIDAD D`, `STOCK F11,3` |

**Reglas de negocio**

*Identificación*
1. El código es único, de hasta 14 caracteres. **No se autonumera** al insertar.
2. Puede introducirse con lector de códigos de barras con el foco en Código.
3. La descripción no admite saltos de línea; máx. 100 caracteres.
4. En documentos, el artículo puede indicarse por código, por descripción o por referencia del proveedor; en este último caso se sustituye por el código interno.
5. Familia y proveedor deberían elegirse de la lista/selector: un error tipográfico crea, a efectos de filtros y listados, otra familia u otro proveedor. Familias con los mismos 14 primeros caracteres son la misma.

*Precios y márgenes*
6. Si un margen está relleno, el precio de venta de esa tarifa se calcula como `compra × (1 + margen/100)` y **se recalcula cada vez que cambia el precio de compra**.
7. Precisión del cálculo: el precio de venta se redondea al **mismo nº de decimales con que se escribió el precio de compra**. Ej.: 30,05 y 30 % ⇒ 39,07; 30,0543 y 30 % ⇒ 39,0706; 10,00 y 25 % ⇒ 12,50.
8. Para fijar una venta calculada sin que siga al coste: rellenar el margen (se calcula la venta) y borrarlo después; la venta queda fija.
9. Si un margen está vacío, la tarifa correspondiente es un precio introducido a mano y no depende de la compra.
10. Hay 3 tarifas de venta; el documento de venta toma la tarifa indicada en la ficha del cliente (1, 2 o 3).
11. El precio de compra se propone automáticamente al añadir el artículo a facturas de gastos y pedidos.
12. Si la empresa lo configura, registrar un gasto o un pedido (recibido o convertido) actualiza el precio de compra del artículo y, en consecuencia, las ventas que tienen margen. Ningún otro dato del artículo cambia.

*IVA*
13. Un único tipo de IVA por artículo, válido para compra y venta (puede ser 0 %/exento).
14. El artículo guarda la **posición** en la tabla de tipos de la empresa; modificar el % de esa posición en configuración cambia el IVA de todos los artículos que la usan. El RE asociado sale de la misma tabla (pareja IVA↔RE).
15. "IVA incluido" afecta a la vez a la compra y a las tres ventas.
16. Al añadir un artículo a un documento, si el indicador IVA incluido del artículo difiere del del documento, el precio se convierte: con IVA → sin IVA dividiendo por `(1 + IVA/100)`; sin IVA → con IVA multiplicando.
17. Con IVA incluido, la base se redondea a 2 decimales y luego se calcula el IVA redondeado a 2 decimales, por lo que el total puede desviarse ±0,01 € del precio con IVA esperado (p. ej. 7,00 € al 16 % ⇒ base 6,03 + IVA 0,96 = 6,99). Solo en tiques puede activarse el ajuste del IVA para cuadrar el total (ajuste de presentación, no de datos).

*Descuentos*
18. El descuento del artículo se aplica automáticamente en cada línea donde aparezca.
19. Si "Siempre sin descuento" está marcado, el descuento del cliente no se aplica a ese artículo (p. ej. portes), sea cual sea el modo (general o por línea) configurado.

*Comisión*
20. La comisión del artículo solo interviene en la liquidación de agentes **por artículos**; los artículos sin comisión (o no registrados en el fichero) no generan comisión en esa modalidad.

*Existencias*
21. Se introduce el stock inicial al dar de alta; después lo mantiene el programa.
22. Aumentan: facturas de gastos y pedidos **marcados como recibidos**. Disminuyen: facturas de ingresos, albaranes **no facturados** y ventas en mostrador. Presupuestos no afectan.
23. Al convertir un documento que ya movió stock (albarán, tique) en factura, la factura no vuelve a mover stock; el documento origen marcado como facturado deja de repercutir.
24. Borrar o modificar un documento revierte o ajusta su efecto en stock.
25. Se admiten cantidades decimales (3 decimales) y stock negativo (servicios, fabricación propia, venta antes de recibir).
26. Opcionalmente, aviso en tiempo real cuando se vende más cantidad de la disponible.
27. Existencias mínimas solo se usan para el listado de artículos bajo mínimos (stock < mínimo).

*Tallas y colores / trazabilidad (si la empresa los activa; incompatibles entre sí)*
28. Cada artículo puede activar o no su propia rejilla (F8). Con rejilla activa, Existencias y Existencias mínimas de la ficha quedan bloqueadas y muestran la **suma** de la rejilla.
29. Tallas: combinación por artículo elegida de la lista de la empresa (tallas de hasta 4 caracteres); siempre al menos una talla y un color; si no se elige, se usan la talla genérica y el color genérico (equivale a artículo sin tallas). Los genéricos se imprimen en blanco en documentos y etiquetas.
30. Combinaciones de tallas/colores con nombre pueden guardarse y reutilizarse en otros artículos.
31. Un color borrado de la configuración que siga en uso se muestra con un código de recuperación que permite recrearlo.
32. Lotes: hasta 10 caracteres (letras, dígitos, espacio, `/`, `-`); un lote nuevo se propone incrementando el mayor lote del artículo con acarreo en letras y dígitos (`AA-0000`→`AA-0001`, `AA-9999`→`AB-0000`); lote por defecto `AA-0000`.
33. En pedidos sin datos de lote se usa el lote provisional `***PDTE` con caducidad 01/01/1000; los lotes reales se crean al entrar existencias (gasto o pedido recibido).
34. Lotes caducados sin existencias = obsoletos (se propone eliminarlos al guardar); caducados con existencias se señalan como anomalía.
35. Con tallas/colores o trazabilidad activos no se pueden importar artículos.

*Códigos de barras (impresión en etiquetas)*
36. EAN-13 solo si el código es enteramente numérico y ≤ 13 dígitos: < 12 dígitos se rellenan con ceros a la izquierda; con 12 se añade dígito de control; con 13 se imprime tal cual.
37. Code 39 admite `0-9`, `A-Z`, espacio, `. / + - $ %`; cualquier otro carácter impide imprimir el código de barras.
38. Modo "óptimo": por cada código se usa el estándar que ocupe menos espacio.
39. Lectura: se busca primero el código leído tal cual; si no existe, se quitan ceros a la izquierda y el dígito de control y se busca de nuevo. Por ello códigos que solo difieren en ceros iniciales colisionan; se desaconsejan códigos que empiecen por 0.

**Flujos**
1. Alta: Artículos → Insert → código → descripción → familia (desplegable) → proveedor (Ctrl+Intro/Alt+Intro) → ref. proveedor → precios (compra, márgenes ⇒ ventas) → IVA e IVA incluido → descuento/sin descuento → comisión → existencias y mínimas → Aceptar.
2. Subida de precios por familia o proveedor: Editar › Modificación automática de precios (ver 00 §9.3).
3. Comisiones en bloque: Editar › Asignar comisiones a artículos.
4. Menú contextual / barra: Listado (listados de artículos) y Estadística (consumo de artículos). Otros › Etiquetas de artículos.

**Atajos y comportamiento de UI**
- Búsqueda rápida por Código y Descripción.
- Campo Proveedor con selector y autocompletado (Alt+Intro).
- Campos de precio con calculadora (Ctrl+Intro) — útil para fijar ventas calculadas sin margen.
- F8 activa/desactiva tallas-colores o trazabilidad del artículo.

**Mejoras para Factora**
- Proveedor y familia como claves foráneas (tabla `familias`), con renombrado en cascada.
- Tipo de IVA como FK a una tabla de tipos con vigencia temporal (cambios legales de tipo con fecha de efecto) en lugar de "posición".
- Precio con margen configurable como "margen sobre coste" o "margen sobre venta"; bloqueo explícito por tarifa ("fijar precio") en vez del truco de borrar el margen; precisión decimal configurable por empresa.
- N tarifas (no solo 3) y precios especiales por cliente.
- Existencias calculadas a partir de un libro de movimientos de stock (auditable) además del campo acumulado; varios almacenes en fase posterior.
- Unidad de medida, código EAN separado del código interno (evita el problema de ceros iniciales), imágenes, notas.
- Validar dígito de control EAN al teclearlo.

**Resolución en Factora** (implementado en `factora-core/src/articulo.rs`)
- Precio con margen = compra × (1 + margen/100), redondeado con los medios alejándose de cero a los
  decimales con que se escribió la compra, con **mínimo 2 y máximo 5** (compra «10» ⇒ venta «12,50»).
- Una tarifa sin margen es un precio fijo. **Diferencia intencionada**: escribir el precio de una
  tarifa con margen recalcula el margen (4 decimales) para que dé ese precio y siga a la compra; no
  hace falta el truco de borrar el margen.
- Con «IVA incluido», el margen se aplica igual sobre la compra (que también incluye el IVA).
- IVA como **porcentaje**, que debe ser uno de los tipos de la empresa (no una posición).
- Proveedor por `id`; código hasta 20 caracteres; familia hasta 40; código de barras aparte del
  código, con comprobación del dígito de control si es un EAN-13.
- Existencias actuales = existencias iniciales + Σ (cantidad × signo) de las líneas de documentos
  que mueven existencias (`documentos.signo_stock`: −1 albarán/factura/tique emitidos, +1 gasto y
  pedido recibido, 0 presupuestos, borradores y anulados). No se guardan: se calculan en cada consulta.
- Bajo mínimos: existencias < existencias mínimas.
- En documentos (`propuesta_linea`): tarifa 1–3 o 0 = precio de compra; si el artículo y el documento
  difieren en IVA incluido, el precio se convierte y se guarda con hasta 5 decimales.

**Dudas abiertas**
- Redondeo exacto (¿half-up?) y comportamiento si la compra se escribe sin decimales (¿0 decimales ⇒ venta entera?).
- Con IVA incluido en la ficha, ¿el margen se aplica sobre el precio con IVA?
- Si el artículo tiene descuento propio y el cliente descuento por línea, ¿cuál prevalece, se suman o se encadenan?
- Valores de `IVA F1`: ¿0–9 índice de la tabla? ¿Cuántas parejas IVA/RE admite la tabla?
- Formato de `Tallasyc.CTC C25` (¿código artículo 14 + talla 4 + color ~7?).
- ¿Se valida que el proveedor tecleado exista en el fichero?

---

## Clientes

**Propósito**
Datos postales, fiscales, de contacto y comerciales de los clientes; proporcionan los
valores por defecto de los documentos de venta.

**Datos** (`Cliente._bf`, longitud de registro 775)

*Pestaña Datos generales*

| campo | tipo | descripción | origen |
|---|---|---|---|
| Código | numérico, texto 6 con ceros | campo primario; autonumerado `000001…` | `CODIGO C6` |
| Nombre (postal/comercial) | texto 40 | nombre comercial; campo de búsqueda rápida | `NOMBRE C40` |
| Dirección (postal) | texto 40 | | `DIRECCION C40` |
| CP y población (postal) | texto 40 | | `CIUDAD C40` |
| Nombre fiscal | texto 40 | titular; aparece en facturas; identifica al cliente | `NOMBREF C40` |
| Dirección fiscal | texto 40 | | `DIRECCIONF C40` |
| CP y población fiscal | texto 40 | | `CIUDADF C40` |
| NIF/CIF | texto 20 | identificación fiscal | `CIF C20` |
| Acogido a RE | booleano | aplicar recargo de equivalencia | `RECARGO L` |
| Retiene | booleano | el cliente practica retención IRPF | `RETIENE L` |
| Exento de IVA | booleano | documentos al 0 % de IVA | `EXENTO L` |
| Tarifa | entero 1–3 | tarifa de precios por defecto | `TARIFA N1` |
| Descuento | decimal 5,2 (%) | descuento por defecto | `DESCUENTO N5,2` |
| Teléfono | texto 14 | | `TELEFONO C14` |
| Móvil | texto 14 | | `MOVIL C14` |
| Fax | texto 14 | | `FAX C14` |
| Correo electrónico | texto 40 | con acción "enviar correo" | `CORREOE C40` |
| Sitio en Internet | texto 40 | con acción "abrir navegador" | `URL C40` |
| Persona de contacto | texto 30 | | `CONTACTO C30` |

*Pestaña Datos comerciales*

| campo | tipo | descripción | origen |
|---|---|---|---|
| Agente | código 3 (selector) | agente asignado | `AGENTE C3` |
| Comisión | decimal 5,2 (%) | comisión del agente para este cliente | `COMISION N5,2` |
| Ruta | texto 20 (desplegable) | ruta comercial | `RUTA C20` |
| Aplazamiento (forma de pago) | texto 20 (desplegable) | forma de pago por defecto | `FORMAPAGO C20` |
| Días de pago | texto 10 | días fijos de pago, separados (`5/20`) | `DIASPAGO C10` |
| Domiciliación | texto 40 | entidad/sucursal de domiciliación (texto) | `DOMICILIA C40` |
| IBAN | texto 29 | cuenta del cliente (agrupada con espacios) | `CCC C29` |
| BIC | texto 11 | BIC11 | `BIC C11` |
| Referencia única de mandato | texto 35 | mandato SEPA | `SEPA_MANDA C35` |
| Fecha de firma | fecha | firma del mandato | `SEPA_FIRMA D8` |
| Próximo recibo | enum (1 dígito) | secuencia SEPA (p. ej. Primero/Siguientes/Último/Único) | `SEPA_TIPO N1` |
| Libre 1 / 2 / 3 | texto 55 ×3 | observaciones | `LIBRE1..3 C55` |

**Reglas de negocio**
1. Código único, numérico, de 6 posiciones con ceros a la izquierda; se autonumera (siguiente al mayor; primero `000001`); al teclearlo en selectores bastan las cifras significativas.
2. **Copia postal → fiscal**: al editar Nombre, Dirección o CP y población postales, si el campo fiscal homólogo tenía el mismo contenido que el postal, se actualiza a la vez. Si ya eran distintos, no se toca.
3. En documentos de venta se usan solo los **datos fiscales**; los postales sirven para etiquetas de correspondencia o información.
4. El **nombre fiscal** identifica al cliente: con dos clientes del mismo nombre fiscal, cualquier referencia (incluso por código) resuelve al primero introducido. Se recomienda diferenciarlos (p. ej. con un punto final).
5. NIF de persona física sin letra: se calcula y añade la letra de control automáticamente (sirve como verificación).
6. Acogido a RE ⇒ los documentos del cliente calculan RE según la tabla IVA↔RE. Retiene ⇒ se aplica la retención por defecto de la empresa (modificable en cada documento). Exento ⇒ IVA 0 % en sus documentos.
7. **Interpretación del aplazamiento** (texto de forma de pago):
   1. Sin cifras ⇒ pago no aplazado (un único vencimiento en la fecha del documento).
   2. Con cifras ⇒ cada cifra es un vencimiento en días desde la fecha del documento.
   3. Cifra múltiplo de 30 ⇒ se interpreta como meses naturales (30 = 1 mes, 60 = 2 meses…), con independencia de los días del mes.
   4. Cifra no múltiplo de 30 ⇒ días naturales (p. ej. "10 días", "15 días").
   5. Si el texto contiene "mes" ⇒ la cifra es nº de mensualidades: "3 meses" = 30/60/90.
   6. El separador entre cifras es libre: "30/60/90" y "30, 60, 90 días" son equivalentes.
8. **Días de pago**: lista de días del mes separados por un carácter no numérico (`5/20`). Cada vencimiento se traslada a un día de pago. Un día > 28 se interpreta como el último día del mes cuando el mes no lo tiene.
9. IBAN: si los dígitos de control no son válidos (mod 97), no se permite guardar.
10. BIC: se propone automáticamente a partir del IBAN usando la tabla de entidades del Banco de España (código de entidad de 4 cifras → BIC11; fichero `NRBE.dbf`, 262 entidades).
11. BIC tecleado: se exige BIC11; si se introduce un BIC8 se completa hasta 11 caracteres.
12. IBAN y BIC: ambos correctos o ambos vacíos.
13. Mandato SEPA: si se dejan en blanco referencia, fecha y tipo, al generar la remesa se rellenan automáticamente y el adeudo se presenta como "Único"; si no se sabe qué poner en Próximo recibo, se recomienda "Siguientes".
14. Al elegir el agente con el selector, la Comisión se rellena con la del agente; después puede modificarse (comisión específica por cliente).
15. Todos los datos comerciales son **valores por defecto** del documento; en cada factura/albarán pueden cambiarse.
16. Cambiar el cliente de un documento existente pregunta si recalcular totales con las condiciones del nuevo cliente o conservar las del anterior.
17. Descuento del cliente: según configuración de empresa, va al descuento general del documento o al descuento de cada línea; no se aplica a artículos "siempre sin descuento".

**Flujos**
1. Alta: Clientes → Insert (código propuesto) → Datos generales (nombre, dirección, CP/población ⇒ copiados a fiscales) → ajustar fiscales si difieren → NIF → RE/Retiene/Exento → tarifa, descuento → contacto → Ctrl+Tab → agente (⇒ comisión), ruta, forma de pago, días de pago, IBAN (⇒ BIC), mandato → libres → Aceptar.
2. Alta desde un documento: en el campo Cliente, Ctrl+Intro → Insert en la ventana de Clientes → Aceptar → Selección.
3. Menú contextual / barra: Listado, Estadística (consumo de clientes), Enviar correo-e. Otros › Etiquetas de correspondencia. Editar › Asignar agentes a clientes por rutas.

**Atajos y comportamiento de UI**
- Búsqueda rápida por Código y Nombre (postal).
- Ctrl+Tab alterna pestañas.
- Acceso rápido en Correo electrónico (redactar con el gestor de correo interno o el cliente de correo del sistema, según configuración) y en Sitio en Internet (abrir navegador).

**Mejoras para Factora**
- Identidad por clave interna; aviso (no bloqueo) de NIF o nombre fiscal duplicado; los documentos guardan FK + instantánea de datos fiscales.
- Validación completa de NIF/NIE/CIF (incluido NIF-IVA intracomunitario y VIES opcional); tipo de identificación y país (necesario para Veri\*factu y SII/347).
- Dirección estructurada (calle, CP, población, provincia, país) y varias direcciones de envío.
- Formas de pago como entidad estructurada (nº de plazos, días, meses, día fijo) en lugar de interpretar texto; el texto antiguo se convierte al importar.
- Varios contactos y varios correos; consentimiento RGPD.
- Riesgo/crédito máximo y aviso de impagados.

**Dudas abiertas**
- Valores exactos de `SEPA_TIPO` y su correspondencia con FRST/RCUR/FNAL/OOFF.
- Algoritmo exacto de días de pago: ¿se mueve al siguiente día de pago ≥ vencimiento, saltando de mes si hace falta?
- ¿La letra de NIF se calcula también para NIE (X/Y/Z)? ¿Se valida el CIF?
- La ayuda menciona una "funcionalidad añadida" de la búsqueda por Nombre en Clientes sin detallarla (¿busca también por nombre fiscal?).
- Qué guarda exactamente `DOMICILIA` (¿nombre del banco autocompletado desde el IBAN?).

---

## Proveedores

**Propósito**
Datos de los proveedores para agilizar facturas de gastos y pedidos.

**Datos** (`Proveedo._bf`, longitud de registro 621)

| campo | tipo | descripción | origen |
|---|---|---|---|
| Código | numérico, texto 6 | campo primario autonumerado | `CODIGO C6` |
| Nombre (postal) | texto 40 | | `NOMBRE C40` |
| Dirección (postal) | texto 40 | | `DIRECCION C40` |
| CP y población (postal) | texto 40 | | `CIUDAD C40` |
| Nombre fiscal | texto 40 | identifica al proveedor | `NOMBREF C40` |
| Dirección fiscal | texto 40 | | `DIRECCIONF C40` |
| CP y población fiscal | texto 40 | | `CIUDADF C40` |
| NIF/CIF | texto 20 | | `CIF C20` |
| Teléfono / Móvil / Fax | texto 14 ×3 | | `TELEFONO`, `MOVIL`, `FAX C14` |
| Correo electrónico | texto 40 | | `CORREOE C40` |
| Sitio en Internet | texto 40 | | `URL C40` |
| Persona de contacto | texto 30 | | `CONTACTO C30` |
| Epígrafe de gasto más frecuente | entero 1 dígito | posición (1–10) del epígrafe por defecto en sus gastos | `EPIGRAFE N1` |
| Retención que repercute | decimal 5,2 (%) | % que la empresa debe retener al proveedor (profesionales, alquileres) | `RETENCION N5,2` |
| Factura sin IVA | booleano | el proveedor factura sin IVA (p. ej. compras en el extranjero) | `EXENTO L` |
| Aplazamiento (forma de pago) | texto 20 | forma de pago por defecto | `FORMAPAGO C20` |
| Días de pago | texto 10 | | `DIASPAGO C10` |
| Libre 1 / 2 / 3 | texto 55 ×3 | observaciones | `LIBRE1..3 C55` |

**Reglas de negocio**
1. Código, datos postales/fiscales, copia postal → fiscal, NIF con letra automática, contacto y campos libres: idénticos a Clientes (reglas 1–5).
2. El nombre fiscal identifica al proveedor; los artículos guardan el **nombre** del proveedor (`Articulo.PROVEEDOR C40`).
3. Al registrar un gasto o pedido del proveedor se proponen: epígrafe, % de retención, exención de IVA, forma y días de pago.
4. El epígrafe se guarda como posición; su texto sale de la configuración de empresa.
5. Forma de pago y días de pago se interpretan como en Clientes (reglas 7–8).
6. Proveedores no tienen tarifa, descuento, RE, agente, ruta ni datos bancarios en el esquema.

**Flujos**
Alta análoga a Clientes. Menú contextual: Listado, Estadística, Enviar correo-e.

**Atajos y comportamiento de UI**
Igual que Clientes (búsqueda por Código y Nombre, pestañas con Ctrl+Tab).

**Mejoras para Factora**
- Mismo modelo de tercero que Clientes (tabla `terceros` con rol cliente/proveedor), para no duplicar quien es ambas cosas.
- IBAN del proveedor para pagos por transferencia (SEPA SCT) en fase posterior.
- Tipo de operación por defecto (intracomunitaria, importación, ISP) en vez de un simple "sin IVA".
- Validar el NIF de proveedores (necesario para 347 y libros registro).

**Dudas abiertas**
- La ayuda dice que los datos comerciales de proveedores solo difieren de los de clientes en epígrafe, retención y sin IVA, pero el esquema no tiene IBAN, agente ni ruta: comprobar en la demo qué muestra realmente la pestaña.
- ¿`EPIGRAFE` es 0–9 o 1–10? ¿0 = sin epígrafe?
- ¿"Factura sin IVA" implica inversión del sujeto pasivo o simplemente IVA 0 %?

---

## Agentes y Vendedores

**Propósito**
Comerciales externos (agentes, cobran comisión sobre facturas) y empleados de tienda
(vendedores, cobran incentivo sobre ventas en mostrador). Comparten fichero y campos.
Con el producto TPV, el mismo fichero guarda usuarios y permisos.

**Datos** (`Agente._bf`, longitud de registro 46)

| campo | tipo | descripción | origen |
|---|---|---|---|
| Código | numérico, texto 3 | campo primario autonumerado `001…` | `CODIGO C3` |
| Nombre | texto 20 | identifica al agente/vendedor | `NOMBRE C20` |
| Comisión | decimal 5,2 (%) | comisión (agente) o incentivo (vendedor) | `COMISION N5,2` |
| Clave (TPV) | texto 10 | contraseña del usuario en el TPV; no visible en el programa principal | `CLAVE C10` |
| Permiso Ventas en mostrador | entero 1 | acceso TPV | `MOSTRADOR N1` |
| Permiso Ingresos | entero 1 | | `INGRESO N1` |
| Permiso Albaranes | entero 1 | | `ALBARAN N1` |
| Permiso Presupuestos | entero 1 | | `PRESUPUEST N1` |
| Permiso Artículos | entero 1 | | `ARTICULO N1` |
| Permiso Clientes | entero 1 | | `CLIENTE N1` |
| Permiso Proveedores | entero 1 | | `PROVEEDOR N1` |

**Reglas de negocio**
1. Código único numérico de 3 posiciones, autonumerado; en selectores basta teclear las cifras significativas.
2. El **nombre** identifica al agente: los documentos guardan el nombre (`AGENTE C20` en Ingresos, Albaranes, Presupuestos, Mostrador); con nombres repetidos se resuelve siempre al primero. El cliente, en cambio, guarda el código (`Cliente.AGENTE C3`).
3. La comisión del agente se propone en el cliente al asignarlo; la del cliente se propone en cada documento (`COMISION` del documento), donde puede cambiarse.
4. **Liquidación de agentes** (solo facturas de ingresos), por periodo, para todos o uno, sobre todas las facturas o solo las cobradas:
   1. *Por factura*: comisión = Σ base imponible (sin impuestos) × % de comisión **guardado en cada factura**.
   2. *Por artículos*: comisión = Σ importe de línea × `Articulo.COMISION`, teniendo en cuenta descuento de línea y descuento general; ignora líneas sin artículo registrado o con comisión vacía.
5. **Liquidación de vendedores** (solo ventas en mostrador), por rango de fechas, todos o uno: el % se lee de la ficha del vendedor **en el momento de liquidar** (los tiques no guardan el %); no admite modalidad por artículos.
6. Los datos de clave y permisos solo los gestiona el TPV; el programa principal no los muestra ni los edita.

**Flujos**
1. Alta: Agentes → Insert → nombre → comisión → Aceptar.
2. Asignar a clientes: individualmente en la ficha del cliente o en bloque con Editar › Asignar agentes a clientes por rutas.
3. Liquidar: botón Listado / menú contextual → Liquidación de agentes.

**Atajos y comportamiento de UI**
- Búsqueda rápida por Código y Nombre.
- Listado (barra y menú contextual) abre Liquidación de agentes.

**Mejoras para Factora**
- Documentos con FK al agente (no por nombre) y % de comisión guardado también en tiques para que la liquidación sea reproducible.
- Separar "usuario de la aplicación" (login, rol, permisos) de "agente/vendedor" (comercial), con enlace opcional entre ambos; claves con hash.
- Comisiones escalonadas o por familia; estado "liquidado" por factura para no pagar dos veces.

**Dudas abiertas**
- Valores de los permisos `N1` (¿0 sin acceso, 1 consulta, 2 total?).
- ¿`CLAVE` en claro? (afecta a la migración de usuarios TPV).
- En liquidación "solo cobradas", ¿se usa la fecha de factura o la de cobro? ¿Facturas parcialmente cobradas cuentan en proporción?
- ¿La base imponible usada es neta de descuento general y de retención?
