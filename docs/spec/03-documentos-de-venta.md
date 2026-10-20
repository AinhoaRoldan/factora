# 03 — Documentos de venta

> Especificación funcional de sala limpia. Fuentes: ayuda de FactuCont 5 (cap. "El menú
> Ficheros": introducción a la facturación, Ingresos, Albaranes, Presupuestos, Ventas en
> mostrador; y referencias cruzadas a configuración, listados y contabilidad) y
> `re/esquema_tablas.txt`. Redacción propia; los nombres de campo DBF se citan para cruzar datos.
>
> **Aviso de terminología.** En FactuCont el fichero *Pedidos* son **pedidos a proveedores**
> (lado compras, se convierten en factura de gastos). Se especifican en
> `05-gastos-y-bienes.md`. El ciclo de venta real del original es
> **presupuesto → albarán → factura** (o presupuesto → factura directa). El "pedido de
> cliente" no existe en FactuCont; se propone como mejora (ver §0).

Índice:
0. Conceptos comunes a todos los documentos
1. Líneas de documento (Contenido)
2. Cálculo de totales (bases por tipo, IVA, RE, retención, descuentos, redondeos)
3. Formas de pago, plazos, vencimientos y recibos
4. Ingresos (facturas emitidas) — incluye Veri\*factu e inmutabilidad
5. Albaranes
6. Presupuestos
7. Ventas en mostrador (tiques / facturas simplificadas)
8. Comisiones de agente y vendedor

---

## 0. Conceptos comunes a todos los documentos

**Propósito.** Reglas transversales a los seis ficheros "documentales" (facturas de ingresos,
albaranes, presupuestos, ventas en mostrador, facturas de gastos, pedidos a proveedores):
repercusión en almacén y contabilidad, series, numeración automática, cambio de titular,
IVA incluido, original/copia/duplicado y moneda.

**Datos** (comunes a cabeceras de documento)

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| serie | texto(≤3) | Serie del documento; vacía = serie general | no aparece en el esquema (ver dudas) |
| numero | texto(10) alfanumérico | Número del documento dentro de la serie | `NUMERO` C10 |
| fecha | fecha | Fecha de expedición | `FECHA` D |
| fecha_operacion | fecha? | Fecha de la operación si difiere de la de expedición | `FECHAOPERA` D |
| moneda_euro | bool | Documento en euros (true) o pesetas (false) | `EURO` L |
| titular (snapshot) | texto | Nombre fiscal, dirección, población, NIF copiados del cliente/proveedor | `NOMBREF`, `DIRECCIONF`, `CIUDADF`, `CIF` |

**Reglas de negocio**

1. Matriz de repercusión de cada tipo de documento:

   | Documento | Se convierte en | Almacén | Contabilidad (libros/modelos) |
   |---|---|---|---|
   | Factura de ingresos | — | Sí (salida) | Sí |
   | Albarán | Factura de ingresos | Sí (salida) | No |
   | Presupuesto | Albarán o factura de ingresos | No | No |
   | Venta en mostrador (tique) | Factura de ingresos (resumen diario, opción heredada) | Sí (salida) | Sí desde v5.4.0 (bases e IVA de cada tique) |
   | Factura de gastos | — | Sí (entrada, solo "con contenido") | Sí |
   | Pedido a proveedor | Factura de gastos | Solo si está marcado *Recibido* (entrada) | No |

2. Convertir un documento **no lo mueve: lo duplica**. El origen sigue existiendo y queda marcado
   como *facturado* (`FACTURADO`=true); se crea un documento destino con el mismo contenido.
3. Un documento marcado como facturado **deja de controlar el almacén**; el control pasa al
   documento destino. Consecuencias:
   - Borrar un albarán ya facturado no repone existencias.
   - Borrar un albarán no facturado sí las repone.
   - Borrar la factura generada desde un albarán repone existencias (la factura tenía el control).
   - Excepción: las ventas en mostrador facturadas **siguen** controlando el almacén (la factura
     resumen no lleva artículos). Ver §7.
4. Al convertir, el almacén solo se toca si el origen no repercutía y el destino sí (p. ej.
   presupuesto → factura da salida; albarán → factura no vuelve a dar salida).
5. **Series.** Cada fichero documental admite varias series por empresa. La serie general es la
   de por omisión y se muestra vacía. Un código de serie tiene hasta 3 caracteres alfanuméricos.
6. Cada serie numera de forma independiente.
7. Una serie solo "existe" mientras contiene al menos un documento: si se crea y no se graba
   ningún documento, o se borra el último, desaparece de la lista.
8. Los documentos convertidos conservan la serie de origen en el destino (albaranes de la serie
   A generan facturas de la serie A, aunque la serie A no existiera aún en facturas).
   Excepción: abonos/rectificativas, que deben ir en serie propia (ver `04-operaciones.md`).
9. Solo se pueden agrupar/convertir juntos documentos de la misma serie.
10. Listados fiscales y estadísticas suman todas las series. Solo los libros de facturas y el
    listado de documentos distinguen serie.
11. Representación de un número con serie no general: `SERIE/NUMERO` (p. ej. `R/2600123`).
    En listados filtrados por una sola serie, se omite el prefijo.
12. **Numeración automática** al insertar (campo primario):
    a. Se toma el mayor número existente **en orden alfanumérico** (no numérico) dentro de la
       serie.
    b. Se incrementa el bloque de dígitos final, de derecha a izquierda, con acarreo, hasta llegar
       al inicio o a un carácter no numérico; la longitud nunca crece.
       Ej.: `B0419`→`B0420`; `B0999`→`B1000`.
    c. Si el incremento desborda (todos los dígitos del bloque eran 9 y no hay más espacio, p. ej.
       `B999`), el número se deja **vacío** y el usuario debe teclearlo.
    d. Si el fichero/serie está vacío: `AA00001`, donde `AA` = dos últimas cifras del año en curso.
    e. Consecuencia del orden alfanumérico: con números de longitud irregular el "siguiente" puede
       no ser el esperado (p. ej. `90` va detrás de `100`). Se recomienda longitud fija.
    f. El usuario puede sobrescribir el número propuesto.
    g. Formato recomendado: `AANNNNN` (año + correlativo).
13. **Cambio de titular** en un documento existente: al cambiar el cliente (o proveedor), el
    programa pregunta si se conservan las condiciones de cálculo del titular anterior.
    - Respuesta "conservar": solo cambian los datos identificativos; totales, descuento, RE,
      retención, IVA incluido, exento… quedan como estaban.
    - Respuesta "recalcular": se aplican las condiciones del nuevo titular y se recalculan totales.
14. **Valores por omisión desde la ficha.** Todos los datos generales y comerciales del cliente se
    vuelcan al documento como valores iniciales editables; cambiar el documento no modifica la
    ficha.
15. **Original/copia/duplicado** (RD 1496/2003, hoy RD 1619/2012): de un documento de venta solo
    hay un original.
    - Impresión desde el editor con N copias: la 1.ª es *original*, las demás *copias*.
    - Reimpresión desde Operaciones → Reimprimir: por omisión *copia* (ver `04-operaciones.md`).
    - Reimpresión con el botón Imprimir de la barra/menú emergente: por omisión *duplicado*.
    - La diferencia solo se ve si la plantilla incluye el campo `COPIA/DUPLICADO`; en el original
      imprime vacío; los textos "COPIA"/"DUPLICADO" son configurables.
    - En el envío por correo-e ese campo nunca se imprime (se considera original).
16. **Moneda.** Documentos con fecha ≥ 01/01/2002 solo pueden estar en euros. Anteriores: euros
    o pesetas (conmutables). Los listados convierten internamente.
17. **Pagado por omisión** (configurable por empresa) en facturas de ingresos, gastos, albaranes y
    presupuestos.

**Flujos**
- Alta de documento: Insertar → número y fecha propuestos → titular → líneas → (pestaña datos
  comerciales) → Aceptar (graba) o Imprimir (graba e imprime).
- Crear serie: desplegable de serie en la ventana del fichero → "nueva serie…" → código → grabar
  un documento en ella para que persista.

**Atajos y comportamiento de UI**
- `Alt+↓` despliega el selector de series. Serie general con fondo blanco; otras con fondo rojo.
- `Ctrl+Tab` cambia de pestaña en el editor (Datos generales / Datos comerciales / Previsualizar).
- `F5` (o clic en la barra de estado) conmuta euros/pesetas.
- `Esc` cancela la edición; opcionalmente con confirmación (configurable).
- Foco inicial configurable: primer campo o primer campo no rellenado automáticamente.

**Mejoras para Factora**
- Serie y ejercicio como columnas explícitas; numeración **numérica** por (empresa, tipo,
  serie, ejercicio) con formato de presentación configurable (prefijo, relleno, año). Elimina el
  problema del orden alfanumérico y del desbordamiento.
- Series persistentes como entidad (no "desaparecen"); marca de serie rectificativa y de serie
  de simplificadas.
- Enlace por clave a cliente/proveedor **y** snapshot de datos fiscales en el documento.
- Trazabilidad de conversiones con tabla de vínculos origen→destino (línea a línea), en lugar
  de solo un booleano `FACTURADO`.
- Pedido de cliente (no existe en FactuCont) como documento opcional entre presupuesto y albarán,
  con reserva de stock.
- Solo euros; las pesetas se convierten en el importador (166,386 ESP/EUR).

**Dudas abiertas**
- ¿Dónde se guarda la serie? `NUMERO` es C10 y no hay campo `SERIE`; ¿ficheros separados por
  serie, prefijo dentro de `NUMERO`, o parte de `Conteni.RFALIN` (C15)? Comprobar en la demo.
- ¿Se reinicia la numeración por ejercicio o depende de que el usuario use el prefijo de año?
  ¿Los datos están separados por ejercicio (un directorio por año)?
- Contradicción en la ayuda sobre desmarcar *Facturado* en un albarán (ver §5, dudas).
- El documento no guarda código de cliente, solo `NOMBREF`/`CIF`: ¿cómo se relaciona con la ficha
  al editar (por nombre fiscal)?

---

## 1. Líneas de documento (Contenido)

**Propósito.** Rejilla de líneas común a facturas, albaranes, presupuestos, tiques, gastos con
contenido y pedidos. Cada línea es un artículo, un artículo libre, un comentario o un separador.

**Datos**

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| ref_documento | texto | Referencia del documento al que pertenece la línea | `Conteni.RFALIN` C15 |
| fecha | fecha | Fecha (copiada del documento) | `Conteni.FECHA` |
| codigo | texto(14) | Código de artículo (opcional) | `Conteni.CODIGO` |
| concepto | texto(100) | Descripción o comentario | `Conteni.CONCEPTO` |
| cantidad | decimal(12,3) | Cantidad; negativa = devolución | `Conteni.CANTIDAD` |
| precio | decimal(14,5) o vacío | Precio unitario; vacío = línea de comentario | `Conteni.PRECIO` |
| descuento | decimal(5,2) % | Descuento de línea | `Conteni.DESCUENTO` |
| iva | decimal(5,2) % | Tipo de IVA de la línea | `Conteni.IVA` |
| afecta_stock | bool | La línea mueve existencias (artículo existente) | `Conteni.VALESTOCK` (interpretación) |
| es_comentario | bool | Línea sin valorar (precio vacío) | `Conteni.COMENTARIO` |
| moneda_euro | bool | | `Conteni.EURO` |
| talla/color, lote | texto | Columnas extra si la empresa usa tallas/colores o trazabilidad | `Tallasyc`, `Trazabil` (otro spec) |

**Reglas de negocio**

1. Tipos de línea:
   a. **Artículo de fichero**: se teclea el código (o se lee con lector de barras, o se elige con
      el icono de acceso rápido); se autocompletan descripción, precio, IVA y, si procede, descuento.
   b. **Artículo libre**: código no existente, todos los campos a mano; no afecta al almacén.
   c. **Comentario/separador**: solo descripción, **precio vacío**; no suma.
   d. **Línea sin valorar**: precio **0** (distinto de vacío); suma 0 pero es línea de artículo.
2. Cantidad negativa = devolución: repone existencias y resta del total.
   Precio negativo = solo resta del total; **no** repone existencias.
3. Importe de línea = cantidad × precio × (1 − dto_línea/100). (Redondeo: ver §2.)
4. Precio propuesto según la tarifa del cliente (1, 2 o 3 → `VENTA1..3` del artículo).
5. Descuento propuesto en la línea: el del artículo; si la empresa configura "descuento de
   cliente en líneas", el del cliente; si ambos existen, **prevalece el del artículo**. Si se
   configura "descuento de cliente como general", va a la cabecera (`DESCUENTO`).
6. Artículos marcados "sin descuento" (`Articulo.SINDTO`) no reciben descuento (a confirmar).
7. **Conversión IVA incluido**: si el indicador *IVA incluido* del artículo no coincide con el del
   documento, el precio se convierte al insertar:
   - artículo con IVA → documento sin IVA: precio / (1 + iva/100)
   - artículo sin IVA → documento con IVA: precio × (1 + iva/100)
8. El IVA del artículo es una referencia a una casilla de la tabla de tipos de la empresa, no un
   porcentaje fijo; la línea guarda el porcentaje resultante.
9. Descripción limitada a 100 caracteres, sin saltos de línea.
10. Opción (por omisión activa desde 5.3.6): una línea de comentario puede **concatenarse** con la
    siguiente al imprimir, formando párrafos; al llenar los 100 caracteres, la última palabra pasa
    automáticamente a una línea nueva.
11. Altas, bajas y modificaciones de líneas ajustan existencias por diferencia (solo en documentos
    que repercuten en almacén y en artículos del fichero).
12. Aviso opcional de rotura de stock al vender más cantidad de la disponible (configurable).
13. Con lector de códigos de barras (tiques): leer de nuevo el mismo código **incrementa la
    cantidad** de la línea existente en lugar de añadir otra, y el cursor salta a una línea nueva.

**Flujos**
- Insertar línea → código → (autocompletado) → cantidad → descuento → IVA → siguiente línea.

**Atajos y comportamiento de UI**
- `Insert` o `↓` tras la última línea: nueva línea. `Ctrl+Supr`: borrar línea. `Tab`: columna
  siguiente. `Ctrl+Intro` o clic en la cabecera de columna: icono de acceso rápido (buscador de
  artículos, calculadora en numéricos).

**Mejoras para Factora**
- Orden de línea explícito (`posicion`), descripción multilínea real (sin la treta de concatenar).
- Tipo de línea enumerado (artículo, libre, comentario, subtotal) en vez de inferirlo del precio vacío.
- Guardar en la línea el tipo de IVA como referencia a catálogo + porcentaje y categoría fiscal
  (S1/S2/E1…/N1… para Veri\*factu) — necesario para exentas y no sujetas por línea.
- Importe de línea y base calculados con `rust_decimal`.

**Dudas abiertas**
- Significado exacto de `VALESTOCK` y de `COMENTARIO` (¿redundante con precio vacío?).
- ¿Cómo se ordenan las líneas? No hay campo de orden; ¿orden físico de registro?
- ¿Se redondea el importe de cada línea a 2 decimales antes de sumar a la base, o se suma con
  5 decimales y se redondea la base?
- Comportamiento real de `SINDTO`.

---

## 2. Cálculo de totales

**Propósito.** Obtener, para cualquier documento, las bases imponibles agrupadas por tipo de IVA
(hasta 5), cuotas de IVA y RE, descuento general, retención, total y pendiente.

**Datos**

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| base1..base5 | decimal(14,2) | Base imponible del grupo n | `BASE1..BASE5` |
| iva1..iva5 | decimal(5,2) % | Tipo de IVA del grupo n | `IVA1..IVA5` |
| re1..re5 | decimal(5,2) % | Tipo de RE del grupo n | `RE1..RE5` (no en `Mostrad`) |
| exento | bool | Documento exento de IVA | `EXENTO` |
| iva_incluido | bool | Precios de las líneas con IVA incluido | `IVAINCL` |
| descuento | decimal(6,2) % | Descuento general (p. ej. pronto pago) | `DESCUENTO` |
| retencion | decimal(5,2) % | Porcentaje de retención IRPF | `RETENCION` (no en `Mostrad`) |
| retenido | decimal(14,2) | Importe retenido | `RETENIDO` |
| pendiente | decimal(14,2) | Importe pendiente de cobro/pago | `PENDIENTE` |
| acogido_re | bool | Titular en recargo de equivalencia | no persistido; se infiere de `REn`≠0 (a confirmar) |
| retiene | bool | El cliente practica retención | se infiere de `RETENCION`≠0 |

**Reglas de negocio**

1. **Agrupación por tipo**: las líneas valoradas se agrupan por porcentaje de IVA; cada grupo
   ocupa una ranura `BASEn/IVAn/REn`. Máximo 5 tipos distintos por documento.
2. **Orden de descuentos**: primero el de cada línea, luego el general sobre el resultado.
   base_grupo = Σ importe_línea(grupo) × (1 − dto_general/100).
   Ejemplo propio: líneas 100,00 € con 20 % de dto. y 50,00 € con 10 % → 80,00 + 45,00 = 125,00;
   con 4 % general → 120,00.
3. **Redondeo**: la base de cada grupo se redondea a 2 decimales; la cuota de IVA se calcula sobre
   la base ya redondeada y se vuelve a redondear a 2 decimales. Idem cuota de RE.
   cuota_iva_n = round2(base_n × iva_n/100); cuota_re_n = round2(base_n × re_n/100).
   Modo de redondeo: "mitad hacia arriba" (a confirmar con la demo; ver dudas).
4. **IVA incluido**: la base se obtiene desde el total de cada grupo:
   base_n = round2(bruto_n / (1 + iva_n/100)); cuota = round2(base_n × iva_n/100).
   Puede producir descuadres de ±0,01 € respecto al bruto tecleado (ejemplo propio: bruto 10,00 € al
   21 % → base 8,26 + IVA 1,73 = 9,99 €). En facturas se acepta el descuadre.
5. **Ajuste en tiques** (opción de empresa, activa por omisión): en ventas en mostrador con IVA
   incluido, la cuota mostrada/impresa = bruto − base, para que el total cuadre con lo cobrado.
   Es solo presentación: los datos guardados no cambian. Al convertir ese tique en factura, el
   total se recalcula "en limpio" (9,99 € en el ejemplo).
6. **Recargo de equivalencia**: si el documento está marcado *Acogido al RE*, a cada grupo se le
   asigna el RE emparejado con su IVA según la tabla de impuestos de la empresa (pares IVA↔RE
   configurables; p. ej. 0↔0, 4↔0,5; actuales en España 21↔5,2, 10↔1,4, 4↔0,5, 0↔0).
7. **Exento**: IVA y RE al 0 % en todos los grupos (las líneas conservan su tipo de origen, a
   confirmar).
8. **Retención IRPF**: si el titular *retiene*, aparece el campo de porcentaje, prellenado con el
   porcentaje de la ficha de empresa (`Empresa.RETENCION`).
   retenido = round2(Σ base_n × retencion/100).
9. **Total** = Σ base_n + Σ cuota_iva_n + Σ cuota_re_n − retenido.
10. **Pendiente** = total − Σ plazos marcados como pagados. Documento *Pagado* ⇔ pendiente = 0
    (el DBF no tiene campo `PAGADO`; a confirmar).
11. Al cambiar cualquier línea, descuento, condición fiscal o titular (con "recalcular"), se
    recalculan bases, cuotas, retención, total, pendiente y plazos no pagados.
12. *IVA incluido* se propone con el valor usado en el último documento introducido.

**Flujos** — automático en el editor; los totales por tipo aparecen junto al descuento general.

**Mejoras para Factora**
- Motor de cálculo único en `fiscal`, con tests de tabla (incluidos los casos de ±0,01).
- Sin límite de 5 tipos (tabla de desglose 1:N), pero exportable a 5 ranuras para compatibilidad.
- Redondeo explícito y documentado (ROUND_HALF_UP a 2 decimales en base y cuota por tipo), que es
  el criterio que espera la AEAT en el desglose de Veri\*factu.
- Opción para IVA incluido "a la inversa" en facturas: fijar total y ajustar base si el usuario lo
  pide, registrando la diferencia.
- Exenciones con causa (E1–E6, art. 20–25 LIVA) y operaciones no sujetas / inversión del sujeto
  pasivo, necesarias para Veri\*factu y para el 303.

**Dudas abiertas**
- ¿El descuento general se aplica a cada base o al total? ¿Afecta al IVA en el mismo orden?
- ¿Redondeo half-up, half-even o truncado? ¿Se redondea por línea o por grupo?
- ¿Qué pasa si un documento tiene más de 5 tipos de IVA distintos (error, bloqueo, fusión)?
- Con *IVA incluido* y *RE*: ¿el precio incluye también el RE?
- ¿La retención se calcula antes o después del descuento general? (se asume después).

---

## 3. Formas de pago, plazos, vencimientos y recibos

**Propósito.** Registrar cómo y cuándo se cobra un documento, generar automáticamente los
vencimientos, controlar lo cobrado y lo pendiente y emitir recibos (papel o fichero SEPA).

**Datos** — cabecera

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| forma_pago | texto(20) | "Aplazamiento": texto libre o de la lista configurada | `FORMAPAGO` |
| dias_pago | texto(10) | Días del mes de pago, separados (p. ej. `5/20`) | `DIASPAGO` |
| domiciliacion | texto(40) | Banco/domicilio de pago (informativo) | `DOMICILIA` |
| iban | texto(29) | IBAN del pagador | `CCC` |
| bic | texto(11) | BIC11 | `BIC` |

**Datos** — plazos

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| referencia | texto(11) | Documento al que pertenece | `Plazos.REFERENCIA` |
| tipo | texto(1) | Tipo de documento o estado (a confirmar) | `Plazos.TIPO` |
| fecha | fecha | Vencimiento | `Plazos.FECHA` |
| concepto | texto(30) | Texto del plazo (plantilla configurable) | `Plazos.CONCEPTO` |
| importe | decimal(14,2) | Importe del plazo | `Plazos.IMPORTE` |
| pagado | bool | Marca de cobrado | no localizado en el DBF |

**Reglas de negocio**

1. Lista de formas de pago configurable por empresa. Una forma de pago **sin cifras** = contado.
2. Interpretación del texto de aplazamiento (cada cifra es un vencimiento):
   a. Número múltiplo de 30 → meses (n/30 meses tras la fecha del documento), aunque el mes tenga
      28–31 días. `30/60/90` = 3 vencimientos mensuales.
   b. Número no múltiplo de 30 → días naturales (`15 días`).
   c. Texto con la palabra "mes" → el número es la cantidad de mensualidades (`3 meses` ≡
      `30/60/90`).
   d. El separador entre cifras es libre (`/`, `,`, espacios).
3. Días de pago: el vencimiento se desplaza al siguiente día de pago indicado del mes; si el día
   indicado es > 28, se usa el último día del mes cuando el mes no lo tenga.
4. Importe de cada plazo = pendiente / número de plazos (reparto del céntimo sobrante: ver dudas).
5. Los plazos se regeneran automáticamente al cambiar forma de pago, días de pago o el total.
6. El usuario puede añadir, modificar y borrar plazos (p. ej. entrega a cuenta).
7. **Recalcular plazos** regenera fechas e importes de los plazos **no pagados**, repartiendo el
   pendiente (total − pagados) y respetando los ya pagados.
   Ejemplo propio: total 300 €, forma `30/60`, entrega a cuenta de 60 € marcada pagada →
   tras recalcular, dos plazos de 120 € a 30 y 60 días de la fecha del documento.
8. Solo se pueden editar plazos si el documento no está marcado *Pagado*.
9. Marcar *Pagado* el documento = todo cobrado; desmarcarlo muestra los plazos.
10. Texto del plazo configurable con marcadores: `%1` = nº de plazo, `%2` = nº de documento.
11. Opción de empresa "borrar plazos al pagarse por completo" (por omisión **desactivada**): si se
    activa, al marcar el último plazo se eliminan todos y se pierde el historial.
12. **IBAN**: se valida el dígito de control (mod 97); si es incorrecto no se permite grabar.
13. **BIC**: se propone desde el IBAN usando la tabla de entidades del Banco de España
    (`NRBE.dbf`: `NRBE` 4 dígitos → `BIC11`). Un BIC8 se completa a 11 caracteres (sufijo `XXX`).
    IBAN y BIC deben estar ambos completos o ambos vacíos.
14. Albaranes y presupuestos también tienen plazos (los albaranes no facturados aparecen en el
    listado de plazos).
15. **Recibos** (Listados → Impresión de recibos): selección de plazos pendientes por cliente y/o
    fecha de vencimiento, con listas Disponibles/Seleccionados.
    - *Listar*: relación de recibos seleccionados.
    - *Imprimir*: recibos en papel; **no** marca los plazos como pagados.
    - *A disco*: genera fichero bancario (SEPA CORE 19.14 / COR1 19.15; AEB 19/58 heredados) y
      **marca automáticamente** los plazos como pagados; *Deshacer* revierte todos los del lote
      mientras no se cierre la ventana.
    - Opción "ignorar sin IBAN/BIC" con aviso si quedan plazos excluidos.
    - Solo euros.
    - Requiere IBAN/BIC de la empresa (`Empresa.CCC/BIC`) y datos de mandato del cliente
      (`Cliente.SEPA_MANDA`, `SEPA_FIRMA`, `SEPA_TIPO`); sin mandato se genera como "único".
    - Importe en letra en castellano, catalán, euskera o gallego (configurable).
16. Listado de plazos pagados o pendientes sobre Ingresos, Gastos o Albaranes (no facturados),
    por periodo, cliente/proveedor, documento; orden cronológico de vencimiento.

**Flujos**
- Entrega a cuenta: desmarcar Pagado → pestaña Datos comerciales → elegir aplazamiento → insertar
  plazo con fecha del documento, concepto e importe → marcarlo pagado → Recalcular plazos → Aceptar.
- Cobro de un plazo: abrir documento → marcar el plazo (`Ctrl+P` o clic en la casilla).

**Atajos y comportamiento de UI**
- En la rejilla de plazos: `Insert` añade, `Ctrl+Supr` borra, `Ctrl+P` conmuta pagado.
- El campo *Pagado* aparece en las dos pestañas (es el mismo).

**Mejoras para Factora**
- Entidad `vencimiento` con estado (pendiente, cobrado parcial, cobrado, devuelto, remesado),
  fecha de cobro real, medio y cuenta, y tabla de **cobros** aplicados (N:M cobros↔vencimientos).
  Así un cobro parcial no obliga a partir el plazo.
- Formas de pago como entidad estructurada (n.º de plazos, intervalo, días de pago, medio:
  transferencia/recibo SEPA/tarjeta/efectivo) en lugar de interpretar texto; mantener el parser
  solo en el importador.
- Remesas SEPA (pain.008) con historial, devoluciones (R-transactions) y deshacer persistente.
- Reparto de céntimos determinista (sobrante al último plazo).

**Dudas abiertas**
- ¿Dónde se guarda la marca de plazo pagado? (`Plazos` no tiene campo lógico; ¿`TIPO`?).
- Formato de `Plazos.REFERENCIA` (C11) y de `Conteni.RFALIN` (C15): ¿letra de tipo + serie + número?
- ¿A qué plazo va el céntimo sobrante del reparto?
- Con "días de pago", ¿siguiente día de pago igual o posterior, o el más cercano?
- Fecha base de los vencimientos: ¿`FECHA` o `FECHAOPERA`?

---

## 4. Ingresos (facturas emitidas)

**Propósito.** Generar, imprimir, almacenar y enviar las facturas de venta; controlar su cobro
(plazos) y dar salida de almacén a los artículos. Es el registro que alimenta libros y modelos
(303, 130, 347, 390) y Veri\*factu.

**Datos** (`Ingreso._bf`, además de los de §0–§3)

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| numero | texto(10) | Nº de factura | `NUMERO` |
| fecha | fecha | Fecha de expedición | `FECHA` |
| fecha_operacion | fecha | Fecha de operación si distinta | `FECHAOPERA` |
| cliente_nombre_fiscal | texto(40) | | `NOMBREF` |
| cliente_direccion | texto(40) | | `DIRECCIONF` |
| cliente_cp_poblacion | texto(40) | | `CIUDADF` |
| cliente_nif | texto(20) | | `CIF` |
| base1..5 / iva1..5 / re1..5 | ver §2 | | `BASEn/IVAn/REn` |
| exento, iva_incluido, descuento | ver §2 | | `EXENTO`, `IVAINCL`, `DESCUENTO` |
| retencion, retenido, pendiente | ver §2 | | `RETENCION`, `RETENIDO`, `PENDIENTE` |
| agente | texto(20) | Agente comercial | `AGENTE` |
| comision | decimal(5,2) % | Comisión del agente en esta factura | `COMISION` |
| forma_pago, dias_pago, domiciliacion, iban, bic | ver §3 | | `FORMAPAGO`, `DIASPAGO`, `DOMICILIA`, `CCC`, `BIC` |
| moneda_euro | bool | | `EURO` |
| vf_estado | entero(1) | Estado del registro Veri\*factu | `VF_ESTADO` |
| rectifica | texto(10) | Nº de la factura que rectifica (si es abono) | `RECTIFICA` |
| copias | entero | Nº de copias a imprimir (de la plantilla); no persistido | — |

**Reglas de negocio**

1. Al teclear el cliente se busca por **nombre comercial/postal** (`Cliente.NOMBRE`) y se sustituye
   por el nombre fiscal (`NOMBREF`); se vuelcan dirección, NIF, tarifa, descuento, RE, retención,
   exento, agente, comisión, forma de pago, días de pago, domiciliación, IBAN/BIC.
2. Se admiten facturas a clientes no dados de alta: los datos de dirección y NIF quedan vacíos para
   rellenar; el cliente **no** se crea automáticamente.
3. Cada artículo facturado sale del almacén; cantidades negativas entran. Modificar la factura
   ajusta existencias por diferencia. Borrar la factura repone existencias.
4. Fecha propuesta = hoy. Número propuesto según §0 regla 12.
5. *Copias*: valor de la plantilla; 0 = no imprime (equivale a Aceptar).
6. *Aceptar* graba sin imprimir; *Imprimir* graba e imprime (botón por omisión con `Intro`).
7. Agente y comisión se precargan del cliente; editables por factura.
8. Datos comerciales vacíos si el cliente no existe o no los tiene.
9. Abono total: operación *Abonar* (ver `04-operaciones.md`). Abono parcial: factura nueva con
   cantidades negativas.
10. Guardar como PDF usa la plantilla "electrónica" si existe; la previsualización usa la de
    impresión (pueden diferir).
11. Exportar borrador **FACe** (factura electrónica para Administraciones Públicas) para completarlo
    en la aplicación externa del Ministerio.
12. **Veri\*factu (FactuCont 5)**: la empresa activa un certificado (PKCS#12 `.pfx/.p12` con clave
    privada) que firma los PDF y se usa para el envío telemático. Se elige el impuesto
    (IVA / IPSI / IGIC / Otros) o "Exento de Veri\*factu". Cada factura y tique guarda un estado de
    registro (`VF_ESTADO`). Existe una consulta (menú Estadística) de lo registrado en la AEAT:
    facturas y tiques juntos, en orden de registro, con desglose por base/impuesto.
13. **Inmutabilidad (Factora, obligatoria por RD 1007/2023 y Orden HAC/1177/2024)**:
    a. Estados: *borrador* → *emitida* (registrada) → opcionalmente *anulada*.
    b. El número definitivo se asigna al emitir, correlativo y sin huecos por serie y ejercicio.
    c. Una factura emitida **no se puede modificar ni borrar**. Cualquier cambio de importe,
       titular, NIF o contenido se hace mediante **factura rectificativa** (por diferencias o por
       sustitución, tipos R1–R4; R5 para simplificadas) que referencia a la original.
    d. La **anulación** (registro de anulación) solo para facturas expedidas por error que no
       debieron emitirse; no sustituye a la rectificativa.
    e. Cada emisión genera un **registro de facturación de alta** con huella SHA-256 encadenada a
       la del registro anterior del mismo obligado/sistema, fecha-hora con zona horaria, y se
       conserva junto a un **registro de eventos** del sistema.
    f. La factura impresa/PDF lleva **código QR** (URL de cotejo de la AEAT con NIF emisor, número,
       fecha, importe total) y la leyenda "VERI\*FACTU" cuando se usa la modalidad de envío.
    g. Datos mínimos del registro: NIF emisor, número y serie, fecha de expedición, fecha de
       operación si difiere, tipo de factura (F1/F2/F3/R1–R5), descripción, destinatario (salvo
       F2), desglose por tipo (base, tipo, cuota, RE), cuota total, importe total, huella anterior.
    h. Lo que en FactuCont son operaciones "destructivas" sobre facturas (editar, borrar, cambiar
       titular, desmarcar *Facturado* en el albarán origen, borrar la factura para refacturar)
       quedan bloqueadas tras la emisión y se canalizan por rectificativa.
14. Fecha de vigencia de la obligación Veri\*factu: aplazada a 2027 (1-ene para contribuyentes del
    IS, 1-jul para el resto) — verificar normativa vigente antes de la fase 2.

**Flujos**
- Nueva factura: Insertar → (nº, fecha) → Cliente (buscador) → condiciones fiscales → líneas →
  descuento general → pestaña Datos comerciales (agente, forma de pago, plazos) → Imprimir/Aceptar.
- Enviar por correo-e desde el menú emergente (solo si el cliente tiene correo).

**Atajos y comportamiento de UI**
- Editor con pestañas *Datos generales*, *Datos comerciales*, *Previsualizar* (`Ctrl+Tab`).
- Casillas en datos generales: Acogido al RE, Retiene (muestra % *Retenido* sobre el total),
  Exento de IVA, IVA incluido, Pagado, Copias.
- Previsualizar: zoom tamaño real / ajustar página / ajustar ancho; página anterior/siguiente;
  botón PDF.
- Botón *Configurar* con flecha: cambiar plantilla o impresora sin abrir el editor de formatos; la
  elección queda como predeterminada.
- Menú emergente / barra: Listado (de documentos), Imprimir (1 copia, ignora las copias de la
  plantilla), Correo-e, Abonar (Convertir), Estadística (Beneficio), FACe, Guardar como PDF,
  Configurar.

**Mejoras para Factora**
- Flujo borrador/emitida explícito con botón "Emitir" y confirmación; el borrador no consume número.
- Rectificativa asistida desde la factura (selección de líneas a devolver, tipo R1–R4, motivo).
- Facturae 3.2.x y FACe/B2B (Ley Crea y Crece) generados de forma nativa, no como "borrador".
- Envío Veri\*factu en cola con reintentos y estado visible por factura; modo NO-VERI\*FACTU
  posible pero con los requisitos de conservación/firma correspondientes.
- PDF/A con QR; firma PAdES opcional.

**Dudas abiertas**
- Valores posibles de `VF_ESTADO` y qué hace FactuCont con facturas emitidas ya registradas
  cuando el usuario las edita o borra (¿lo bloquea, genera anulación, avisa?).
- ¿FactuCont genera huella/encadenamiento localmente (algún fichero de registros no listado en el
  esquema) o lo delega en el servicio SMART de Binarema?
- ¿Cómo se rellena `RECTIFICA` y qué tipo de rectificativa declara?
- ¿El buscador de cliente en el editor usa `NOMBRE` y el documento guarda `NOMBREF`? Confirmar.

---

## 5. Albaranes

**Propósito.** Documentar entregas de mercancía a clientes; dan salida de almacén y se agrupan
después en facturas.

**Datos** (`Albaran._bf`): mismos campos que Ingresos (§4) salvo `VF_ESTADO` y `RECTIFICA`, más:

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| facturado | bool | Ya convertido en factura (columna *S/F* = sin facturar) | `FACTURADO` |

**Reglas de negocio**

1. Edición idéntica a la de facturas, más el indicador *Facturado* sobre la rejilla.
2. Numeración con el mismo criterio que facturas.
3. Al grabar, los artículos salen del almacén.
4. Se facturan con Operaciones → Facturar albaranes (ver `04-operaciones.md`); no marcando la
   casilla a mano.
5. La ventana del fichero muestra la columna *S/F* con un punto verde en los no facturados.
6. *Conmutar facturado* (menú emergente) alterna el indicador. Uso previsto: tras abonar la
   factura generada, reabrir el albarán, modificarlo y volver a facturarlo. Sin desmarcarlo no
   puede volver a facturarse.
7. Cambiar el indicador *Facturado* altera existencias (el control de stock pasa entre albarán y
   factura). Ver dudas.
8. Aviso al seleccionar empresa de albaranes sin facturar próximos al límite legal (configurable:
   "avisar con X días de antelación"; la ayuda toma un mes como límite).
9. Enviar por correo-e deshabilitado si el cliente no tiene correo.

**Flujos**
- Alta como una factura → más tarde Facturar albaranes (agrupados por cliente).
- Reapertura: abonar factura → Conmutar facturado → editar → refacturar.

**Atajos y comportamiento de UI**
- Menú emergente / barra: Conmutar facturado, Listado, Imprimir (1 copia), Correo-e, Facturar
  (Convertir), Guardar como PDF, Configurar.

**Mejoras para Factora**
- Estado derivado de los vínculos albarán↔factura; facturación parcial de líneas.
- Sin "conmutar facturado" manual: reabrir solo si la factura vinculada se anula o rectifica, y
  siempre con trazabilidad.
- Aviso según la norma actual: factura recapitulativa de entregas de un mes natural, como tarde
  el día 16 del mes siguiente cuando el destinatario es empresario (art. 11 RD 1619/2012).
- Albarán valorado / sin valorar como opción de impresión.

**Dudas abiertas**
- **Contradicción en la ayuda**: una sección dice que al desmarcar *Facturado* los artículos
  vuelven a darse de **alta**; la introducción dice que, tras borrar la factura, desmarcar el
  albarán los da de **baja**. Hay que comprobar en la demo qué ocurre en ambos órdenes
  (con la factura existente y tras borrarla).
- ¿Albaranes con *Pagado* y plazos propios? ¿Se trasladan a la factura?

---

## 6. Presupuestos

**Propósito.** Ofertas a clientes. No afectan a almacén ni a contabilidad; su destino es
convertirse en albarán o factura.

**Datos** (`Presupu._bf`): idénticos a `Albaran._bf` (incluye `FACTURADO`, plazos y datos
comerciales).

**Reglas de negocio**

1. Editor y numeración iguales que los de facturas/albaranes.
2. Ningún efecto en existencias ni libros.
3. Conversión con Operaciones → Facturar presupuestos, eligiendo destino *factura* o *albarán*
   (ver `04-operaciones.md`). Al convertir se marca `FACTURADO`.
4. Columna *S/F* y *Conmutar facturado* como en albaranes.

**Flujos** — Alta → impresión/envío → conversión.

**Atajos y comportamiento de UI** — como albaranes.

**Mejoras para Factora**
- Estados de presupuesto (borrador, enviado, aceptado, rechazado, caducado) y fecha de validez.
- Conversión parcial y versiones del presupuesto.

**Dudas abiertas**
- ¿Tiene sentido real `PENDIENTE`/plazos en un presupuesto o es herencia de la estructura?
- Tras convertir a albarán, ¿puede el presupuesto volver a convertirse a factura (no, por
  `FACTURADO`)?

---

## 7. Ventas en mostrador (tiques)

**Propósito.** Ventas de caja a clientes no identificados, con un editor tipo TPV. Generan tique
(factura simplificada), dan salida de almacén y, desde v5.4.0, computan directamente en
contabilidad.

**Datos** (`Mostrad._bf`)

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| numero | texto(10) | Nº de tique | `NUMERO` |
| fecha | fecha | | `FECHA` |
| fecha_operacion | fecha | | `FECHAOPERA` |
| base1..5 / iva1..5 | | Sin RE | `BASEn/IVAn` |
| exento, iva_incluido, descuento | | | `EXENTO`, `IVAINCL`, `DESCUENTO` |
| forma_pago | texto(20) | Solo formas sin aplazamiento | `FORMAPAGO` |
| vendedor | texto(20) | Vendedor (fichero de agentes) | `AGENTE` |
| moneda_euro | bool | | `EURO` |
| vf_estado | entero(1) | Estado Veri\*factu | `VF_ESTADO` |
| rectifica | texto(10) | Tique que rectifica | `RECTIFICA` |
| ofrecer_cambio | bool | Abre la ventana de cambio al terminar (no persistido) | — |
| facturado | bool | Mostrado en *S/F*; no aparece en el DBF | ? |

**Reglas de negocio**

1. Sin cliente, sin datos comerciales, sin RE ni retención.
2. Cada artículo del fichero sale del almacén; borrar el tique lo repone.
3. Forma de pago sin valor por omisión; la lista solo ofrece formas sin aplazamiento.
4. El vendedor se recuerda de un tique al siguiente.
5. *Ofrecer cambio*: tras Aceptar/Imprimir se abre una ventana con el importe entregado en grande
   y se calcula el cambio = entregado − total. El tique empieza a imprimirse **antes**, por lo
   que no puede incluir entregado/cambio.
6. Límite de importe por tique (opción por omisión activa: 3.000 €).
7. Ajuste de IVA incluido para cuadrar el total (ver §2 regla 5).
8. Lector de códigos de barras de tipo teclado: detecta lectura por velocidad (configurable),
   añade línea o incrementa cantidad, y avanza a nueva línea. Soporta códigos con talla/color.
9. Visor de cliente por puerto serie (formato de texto configurable), impresora de tiques con
   plantillas en modo texto/papel de rollo, apertura de cajón portamonedas por comando
   configurable (vía impresora o puerto serie) al terminar la venta, se imprima o no.
10. Facturación (heredada): genera una factura de ingresos resumen de un periodo — titular
    "Ventas en mostrador", NIF "–", una línea por tipo de IVA con concepto "Ventas del día" e
    importe del total. Los tiques facturados **siguen controlando el almacén**; al borrar un tique
    facturado se pregunta si debe afectar o no a existencias.
11. Liquidación de vendedores sobre tiques usando el % de la ficha del vendedor en el momento de
    liquidar (el tique no guarda %).
12. El IVA de tiques no facturados entra en el 303 y los ingresos en el 130 (desmarcable).

**Flujos**
- Venta: (vendedor recordado) → leer artículos → forma de pago → Imprimir → ventana de cambio →
  cajón se abre.

**Atajos y comportamiento de UI**
- Botón *Especial TPV* con ayuda de uso como TPV.
- Total en cifras grandes visibles para el cliente.

**Mejoras para Factora**
- Tique = **factura simplificada F2** de Veri\*factu, con su propia serie y registro encadenado.
- Límite legal correcto: 400 € IVA incl. con carácter general; 3.000 € solo en los sectores del
  art. 4.1 RD 1619/2012; además F2 "cualificada" con NIF del destinatario si lo pide.
- Sustituir "Facturar ventas en mostrador" (resumen diario, incompatible con registros ya
  emitidos) por **factura completa en sustitución de simplificadas (F3)** por tique, a petición
  del cliente.
- Ajuste de céntimo resuelto calculando la base a partir del total y fijando cuota = total − base
  (documentado y aceptado por AEAT para simplificadas con IVA incluido), en datos y no solo en
  pantalla.
- Cierre de caja (arqueo) por forma de pago y vendedor; impresión ESC/POS.

**Dudas abiertas**
- ¿Dónde se guarda que un tique está facturado (`Mostrad` no tiene `FACTURADO`)?
- ¿El límite de 3.000 € bloquea o solo avisa?
- ¿Cómo registra FactuCont los tiques en Veri\*factu (F2) y qué hace con la factura resumen
  "Ventas del día" (¿la registra también?, duplicaría la base)?
- Contenido del mensaje/decisión al borrar un tique facturado (dos opciones de stock).

---

## 8. Comisiones de agente y vendedor

**Propósito.** Asignar un agente comercial y su comisión a cada documento de venta y liquidar las
comisiones.

**Datos**

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| agente (doc) | texto(20) | Agente de la factura/albarán/presupuesto o vendedor del tique | `AGENTE` |
| comision (doc) | decimal(5,2) % | % de comisión aplicable al documento | `COMISION` |
| comision (artículo) | decimal(6,2) % | % por artículo | `Articulo.COMISION` |
| comision (agente) | decimal(5,2) % | % por omisión del agente / incentivo del vendedor | `Agente.COMISION` |
| agente / comisión (cliente) | texto(3) / % | Agente asignado y % del cliente | `Cliente.AGENTE`, `Cliente.COMISION` |

**Reglas de negocio**

1. Al elegir cliente, el agente y la comisión del documento se toman de la ficha del cliente
   (asignables masivamente por rutas). Editables por documento.
2. Al elegir agente en la ficha del cliente se propone la comisión del agente.
3. Liquidación de agentes solo sobre **facturas de ingresos**, por periodo, todos o uno,
   "todas las facturas" o "solo cobradas":
   a. **Por factura**: comisión = Σ (bases imponibles sin impuestos) × % de comisión de cada factura.
   b. **Por artículos**: comisión = Σ importe de línea neto (aplicando descuento de línea y
      descuento general) × % de comisión del artículo; solo artículos existentes con % asignado.
4. Liquidación de vendedores solo sobre ventas en mostrador, sin modo por artículos; % leído de la
   ficha del vendedor al liquidar.

**Flujos** — Factura con agente → Listados → Liquidación de agentes.

**Mejoras para Factora** — guardar el código del agente (no el nombre) y el % efectivo por línea;
liquidaciones como documento con estado (pendiente/pagada) para no liquidar dos veces.

**Dudas abiertas**
- En "solo cobradas", ¿factura totalmente cobrada o proporcional a lo cobrado?
- ¿Las bases de facturas rectificativas (negativas) restan comisión?
