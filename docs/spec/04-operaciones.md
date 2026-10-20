# 04 — Operaciones (conversión de documentos, abonos y reimpresión)

> Especificación funcional de sala limpia. Fuente: ayuda de FactuCont 5, capítulo
> "El menú Operaciones", con referencias a "El menú Ficheros" y a la configuración de empresa.
> Redacción propia. Reglas comunes de documentos (series, numeración, repercusión en almacén,
> cálculo de totales, plazos) en `03-documentos-de-venta.md`.

Índice:
1. Ventana de conversión (patrón común)
2. Facturar albaranes
3. Facturar presupuestos
4. Facturar ventas en mostrador
5. Facturar pedidos
6. Abonos de facturas de ingresos (rectificativas)
7. Reimprimir documentos

---

## 1. Ventana de conversión (patrón común)

**Propósito.** Seleccionar uno o varios documentos origen pendientes de convertir y generar los
documentos destino. Todas las operaciones de facturación comparten esta ventana; también se
accede con el botón *Convertir* de la barra de herramientas o con *Facturar* del menú emergente.

**Datos**

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| serie | texto(≤3) | Serie de trabajo (origen y destino) | — |
| titular | texto | Filtro por cliente/proveedor (opcional) | `NOMBREF` del origen |
| fecha_desde / fecha_hasta | fecha? | Rango; vacío = sin límite | `FECHA` del origen |
| solo_pagados | bool | Solo documentos origen totalmente pagados | `PENDIENTE`=0 |
| disponibles | lista | Resultado de la búsqueda (no facturados) | `FACTURADO`=false |
| seleccionados | lista | Acumulado de documentos a convertir | — |
| resumir_articulos | bool | Agrupa líneas iguales y elimina comentarios | — |
| cabeceras_separadoras | bool | Inserta línea de cabecera por documento origen | — |
| copias | entero | Copias al imprimir (por omisión, las de la plantilla de facturas) | — |
| convertir_a | enum | Solo presupuestos: factura / albarán | — |

**Reglas de negocio**

1. Solo aparecen como disponibles los documentos **no facturados** que cumplen el filtro.
2. Solo se trabaja dentro de **una serie**; no se puede convertir de una serie a otra. El destino
   hereda la serie del origen (salvo abonos).
3. Se pueden repetir búsquedas y acumular resultados en *Seleccionados*; se pueden quitar
   documentos de *Seleccionados*.
4. Tras la búsqueda, todos los disponibles aparecen marcados por omisión.
5. *Aceptar* convierte; *Imprimir* convierte e imprime los documentos generados con N copias
   (1.ª original, resto copias).
6. Cada origen convertido queda con `FACTURADO`=true y sigue existiendo (ver 03 §0 reglas 2–4).
7. **Agrupación**: se genera **un documento destino por titular** con el contenido de todos sus
   documentos seleccionados.
8. **Contenido sin resumir** (por omisión): todas las líneas de todos los orígenes, con el mismo
   detalle y orden.
9. **Cabeceras separadoras** (solo si no se resume): antes de las líneas de cada origen se inserta
   una línea de comentario con número y fecha del origen. Texto configurable por empresa con
   marcadores `%1` = número, `%2` = fecha.
10. **Resumir artículos coincidentes**:
    a. Una sola línea por artículo cuya cantidad es la suma de todas sus apariciones.
    b. Solo se fusionan líneas idénticas en todo salvo la cantidad: código, concepto, precio
       unitario, descuento, IVA, talla y color.
    c. Se eliminan todas las líneas que no son de artículo (comentarios, separadores).
    d. Las líneas resultantes se ordenan por código.
    e. Las cantidades negativas restan; puede quedar una línea con cantidad 0 (se conserva).
    f. Desactiva la opción de cabeceras separadoras.
11. **Pagado del destino**: se marca pagado solo si **todos** los orígenes estaban totalmente
    pagados. Si alguno está pendiente, el destino queda no pagado y se calculan plazos para lo
    pendiente según la forma de pago del cliente (si admite aplazamiento).
12. **Discrepancias entre orígenes** (IVA incluido sí/no, exento, RE, descuento…): prevalecen las
    características del **primer** documento facturado; el resto se ajusta a él. Las diferencias de
    moneda (pesetas/euros) se resuelven convirtiendo.
13. Efecto en almacén según la matriz de 03 §0 regla 1 (no hay doble salida/entrada).

**Flujos**
1. Elegir serie; opcionalmente titular, fechas, "solo pagados" → *Buscar*.
2. Marcar/desmarcar en *Disponibles* (`Ctrl+clic`, *Marcar todos*) → *Añadir* (`Insert`).
3. Repetir 1–2 si se desea; quitar con *Eliminar* (`Supr`).
4. Elegir opciones (resumir, cabeceras, copias) → *Aceptar* o *Imprimir*.

**Atajos y comportamiento de UI**
- `Insert` añade a Seleccionados; `Supr` quita; `Ctrl+clic` multiselección.
- La casilla de cabeceras se inhabilita al marcar "resumir".

**Mejoras para Factora**
- Vista previa de los documentos que se van a generar (uno por cliente) antes de confirmar.
- Bloquear (no "desobedecer") la agrupación de orígenes con condiciones fiscales incompatibles,
  o separarlos en facturas distintas, informando al usuario.
- Facturación parcial por línea/cantidad, con vínculo línea origen→línea destino.
- Fecha de la factura generada elegible (por omisión, hoy) y validación de correlatividad
  número/fecha en la serie.
- Las facturas generadas nacen como borrador o se emiten directamente (Veri\*factu) según una
  opción explícita del diálogo.

**Dudas abiertas**
- ¿Qué fecha y qué número reciben las facturas generadas? ¿Se pide fecha en el diálogo?
- ¿Los plazos y datos comerciales del destino se toman de la ficha del cliente o del primer
  origen?
- ¿El filtro "solo pagados" incluye pagados parcialmente?
- ¿Se guarda en el destino alguna referencia a los orígenes además de la cabecera de comentario?

---

## 2. Facturar albaranes

**Propósito.** Generar facturas de ingresos a partir de albaranes de venta (facturas
recapitulativas).

**Datos** — los de §1, con origen `Albaran._bf` y destino `Ingreso._bf`.

**Reglas de negocio**

1. Patrón común de §1, filtro por cliente y fechas.
2. Una factura por cliente con todos los albaranes seleccionados de ese cliente.
3. La factura no vuelve a dar salida de almacén (ya la dio el albarán), pero sí computa en
   contabilidad.
4. Si se borra la factura, se repone el almacén; para refacturar hay que desmarcar el albarán
   (*Conmutar facturado*), con su propio efecto en almacén (ver duda en 03 §5).
5. Agente y comisión de la factura: los del primer albarán (por regla 12 de §1; a confirmar).

**Flujos** — ver §1.

**Mejoras para Factora** — aviso de plazo legal de factura recapitulativa; facturación
automática mensual por cliente (lote) con informe.

**Dudas abiertas** — ver §1.

---

## 3. Facturar presupuestos

**Propósito.** Convertir presupuestos en factura de ingresos o en albarán.

**Reglas de negocio**

1. Mismo funcionamiento que §1/§2, con un selector adicional *Convertir a*: factura o albarán.
2. Al ser el presupuesto neutro en almacén, el documento destino (factura o albarán) **da salida**
   de los artículos.
3. El presupuesto queda marcado como facturado.
4. Agrupación por cliente igual que albaranes (varios presupuestos → un documento por cliente).

**Mejoras para Factora** — conversión 1:1 directa desde el presupuesto ("Aceptar presupuesto →
crear albarán/factura") además de la conversión masiva.

**Dudas abiertas**
- ¿Un presupuesto convertido a albarán puede luego convertirse directamente a factura? (Se espera
  que no; se factura el albarán.)

---

## 4. Facturar ventas en mostrador

**Propósito.** (Opción heredada.) Generar una factura de ingresos que resume los tiques de un
periodo. Desde v5.4.0 no es necesaria porque las bases e IVA de los tiques ya computan en
contabilidad.

**Reglas de negocio**

1. Filtro **solo por fechas** (no hay cliente); entran todos los tiques del periodo, sin poder
   distinguir por forma de pago ni vendedor.
2. Factura generada: titular "Ventas en mostrador", NIF "–", sin detalle de artículos; una línea
   por tipo de IVA con concepto "Ventas del día" y el importe total de ese tipo.
3. Los tiques facturados siguen controlando el almacén (03 §7 regla 10).
4. Ajuste de céntimos: la factura se calcula sin el ajuste de IVA incluido de los tiques, por lo
   que su total puede diferir en céntimos de la suma de tiques.

**Mejoras para Factora**
- **No implementar** el resumen diario como factura: con Veri\*factu cada tique ya es un registro
  F2 y la factura resumen duplicaría bases. En su lugar: factura F3 en sustitución de uno o varios
  tiques concretos, a petición del cliente, que referencia los tiques sustituidos.
- Informe de "ventas del día" (Z de caja) como listado, no como factura.

**Dudas abiertas**
- Si un tique ya se computa en contabilidad y además se factura, ¿cómo evita FactuCont el doble
  cómputo en el 303/130? (¿excluye tiques facturados?)
- ¿Una línea por tipo y **por día**, o una por tipo para todo el periodo?

---

## 5. Facturar pedidos

**Propósito.** Generar facturas de gastos a partir de pedidos a proveedores.

**Reglas de negocio**

1. Patrón común de §1, filtro por proveedor y fechas.
2. Genera **factura de gastos** (no de ingresos), una por proveedor.
3. Si el pedido **no** estaba *Recibido*, la factura de gastos da **entrada** al almacén; si ya
   estaba *Recibido*, no vuelve a darla.
4. Si está activa la opción de empresa "modificar el precio de compra al editar gastos o
   pedidos", el precio de compra de los artículos se actualiza al convertir (y los precios de
   venta calculados por margen).
5. El indicador *Facturado* del editor de pedidos es informativo: la conversión se hace siempre
   con esta operación.

**Mejoras para Factora** — al convertir, pedir el número de factura del proveedor y la fecha de
la factura real (obligatorios para el libro de recibidas).

**Dudas abiertas**
- La ayuda dice literalmente que la factura de un pedido no recibido "da de baja" en almacén; se
  asume errata (debe ser alta/entrada). Comprobar en la demo.
- ¿Qué número interno de gasto recibe la factura generada?

---

## 6. Abonos de facturas de ingresos (rectificativas)

**Propósito.** Generar automáticamente la factura rectificativa que anula íntegramente una
factura de ingresos.

**Datos**

| campo | tipo | descripción | origen DBF |
|---|---|---|---|
| factura_origen | texto | Factura a abonar (serie + número) | — |
| serie_destino | texto(≤3) | Serie de rectificativas | — |
| cabeceras_separadoras | bool | Inserta la línea de comentario "factura rectificativa de…" | — |
| copias | entero | | — |
| rectifica | texto(10) | Número de la factura rectificada, en el abono | `Ingreso.RECTIFICA` |

**Reglas de negocio**

1. Se inserta en Ingresos una factura nueva idéntica a la original salvo que las **cantidades** de
   las líneas van en **negativo**, y por tanto bases, cuotas y total resultan negativos.
2. Con *Usar cabeceras como separadores* activo, la primera línea es un comentario que identifica
   el documento como rectificativo de la factura nº X. La ayuda considera obligatorio marcarlo
   salvo que se indique la condición de rectificativa de otro modo.
3. Las rectificativas deben ir en **serie separada**; si se intenta abonar en la misma serie de
   la original, el programa **avisa** (no consta que lo impida).
4. El abono **repone el almacén** del material de la factura original.
5. Si la original no está pagada, se ofrece marcarla como pagada para que el pendiente de la
   original y del abono queden ambos a cero.
6. Abono parcial (devolución de parte): no lo hace esta operación; se crea manualmente una factura
   con las líneas devueltas en cantidad negativa.
7. Accesible desde Operaciones o desde *Abonar* del menú emergente de Ingresos.
8. Copias, Imprimir y Configurar como en §1.

**Flujos** — seleccionar factura → serie de rectificativas → (cabecera) → Aceptar/Imprimir →
responder si se marca la original como pagada.

**Mejoras para Factora** (obligatorio para Veri\*factu)
- Rectificativa como tipo de documento propio: tipo R1–R4 (según causa del art. 80 LIVA / error
  fundado de derecho) o R5 (sobre simplificadas), modalidad **por diferencias** o **por
  sustitución**, motivo obligatorio, y referencia estructurada a la(s) factura(s) rectificada(s)
  (serie, número, fecha).
- Serie rectificativa **obligatoria** (bloqueo, no aviso), configurada por serie origen.
- Asistente de rectificación parcial: elegir líneas y cantidades a devolver, o cambiar precio
  (rectificación de importe sin devolución de mercancía, que no mueve stock).
- Rectificación de datos no económicos (NIF, nombre): rectificativa por sustitución con importe 0
  respecto a la diferencia, según criterio AEAT.
- Compensación de cobros: aplicar el abono contra el pendiente de la original en la tabla de
  cobros, no "marcando pagado".
- Registro Veri\*factu de alta de la rectificativa encadenado; nunca anular la original.

**Dudas abiertas**
- ¿Rellena FactuCont `RECTIFICA` y qué tipo de rectificativa declara a Veri\*factu (R1? R4?)?
- ¿Copia la fecha de la original o usa la de hoy? ¿Copia forma de pago y plazos?
- ¿Se puede abonar dos veces la misma factura? ¿Se marca la original como abonada?
- ¿Qué pasa con las facturas que provienen de albaranes: el albarán sigue marcado facturado?

---

## 7. Reimprimir documentos

**Propósito.** Volver a imprimir en bloque un rango de documentos ya existentes.

**Datos**

| campo | tipo | descripción |
|---|---|---|
| tipo_documento | enum | Ingresos, Albaranes, Presupuestos, Ventas en mostrador, Pedidos a proveedores |
| serie | texto(≤3) | |
| numero_desde / numero_hasta | texto | Rango, con buscador |
| copias | entero | Por omisión 1, sea cual sea la plantilla |
| clase_impresion | enum | original / copia / duplicado (ver reglas) |

**Reglas de negocio**

1. No incluye facturas de gastos (no se imprimen).
2. Copias por omisión = 1, independientemente de la plantilla; ampliable.
3. Con 1 copia: elegir *original*, *copia* (por omisión) o *duplicado*.
4. Con 2 o más: elegir *original y copias* (por omisión; la primera original, el resto copias) o
   *duplicados* (todas).
5. La marca solo se ve si la plantilla tiene el campo `COPIA/DUPLICADO`.
6. Imprimir un solo documento desde el menú emergente o la barra produce *duplicado* por omisión y
   una única copia.

**Flujos** — Operaciones → Reimprimir → tipo, serie, rango → copias y clase → Imprimir.

**Mejoras para Factora**
- Exportación masiva a PDF (un fichero por documento o uno combinado) y envío por correo en lote.
- Registro de cada reimpresión (fecha, usuario, clase) en el log de eventos; el PDF de una factura
  emitida se regenera siempre desde datos inmutables e incluye el mismo QR.

**Dudas abiertas**
- ¿Se puede elegir "original" en una reimpresión sin restricción? (La ayuda lo permite; legalmente
  debería ser excepcional.)
- ¿El rango es alfanumérico (orden de `NUMERO`) o por fecha?
