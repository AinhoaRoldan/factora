# 15 — Trazabilidad (lotes y caducidad)

Fuente: ayuda cap. «Trazabilidad». Tabla: `Trazabil._bf` (CODIGO C14, LOTE C10, CADUCIDAD D8, STOCK F11,3).

---

## Activación

**Propósito.** Controlar las existencias de cada artículo por lote y fecha de caducidad (alimentación, medicamentos) para poder rastrear entradas y salidas.

**Reglas de negocio**
1. Por omisión una empresa nueva no tiene trazabilidad.
2. Se activa con «Habilitar trazabilidad» (bloque Alimentación / Medicamentos) en Configurar → Tallas y colores / Trazabilidad.
3. Incompatible con tallas y colores en la misma empresa.
4. Activar/desactivar reestructura la base de datos; irreversible; se recomienda copia previa.
5. Solo con empresa abierta; en red, solo desde el servidor.

**Mejoras para Factora**: tablas de lotes siempre presentes; activar es un flag reversible.

**Dudas abiertas**: qué pasa con los lotes y su stock al desactivar (¿se suman al artículo como en tallas?).

---

## Lotes en el artículo

**Propósito.** Mantener los lotes existentes de cada artículo con su caducidad y existencias.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| artículo | texto 14 | código | `Trazabil._bf` CODIGO |
| lote | texto ≤ 10 | letras, dígitos y separadores espacio, `/`, `-` | `Trazabil._bf` LOTE |
| caducidad | fecha | | `Trazabil._bf` CADUCIDAD |
| existencias | decimal 11,3 | stock del lote | `Trazabil._bf` STOCK |
| tiene_trazabilidad | bool | por artículo | — |

**Reglas de negocio**
1. Cada artículo puede tener o no trazabilidad (casilla, `F8`); sin ella se comporta como siempre (portes, etc.).
2. Con trazabilidad, Existencias general queda deshabilitado; el stock se lleva por lote.
3. Lote: hasta 10 caracteres alfanuméricos más espacio, `/` y `-`. Se recomienda mezclar letras y números y no poner más de 5 dígitos seguidos (para no confundirlo con una fecha), salvo si el lote se deriva de la fecha de caducidad (p. ej. `080715`).
4. Lote por omisión: `AA-0000`.
5. Un lote nuevo se propone incrementando el mayor lote existente del artículo, con acarreo en letras (`AA-0000`→`AA-0001`; `AA-9999`→`AB-0000`).
6. Los lotes solo se crean en el artículo cuando hay entrada real de existencias.
7. Lotes caducados sin existencias (obsoletos) se muestran en azul; al guardar el artículo se propone eliminarlos.
8. Lotes caducados con existencias se muestran en rojo (anomalía).
9. Para intermediarios lo normal es crear lotes vía compras, no a mano en el artículo; un fabricante puede definir los lotes que quiera.

**Flujos**: Editor de artículos → Trazabilidad (`F8`) → rejilla de lotes → Nuevo (`Insert`) / Eliminar (`Ctrl Retroceso`).

**Mejoras para Factora**: fecha de fabricación/envasado opcional; FEFO (primero en caducar, primero en salir) como sugerencia de lote en ventas; alertas de caducidad en el panel principal.

**Dudas abiertas**: comportamiento del incremento si el mayor lote no sigue el patrón letras-dígitos.

---

## Documentos con trazabilidad

**Propósito.** Indicar lote (y caducidad) en cada línea de compra o venta.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| línea.lote | texto 10 | | `Conteni._bf` ampliado |
| línea.caducidad | fecha | | `Conteni._bf` ampliado |

**Reglas de negocio**
1. Aplica a Ingresos, Albaranes, Presupuestos, Ventas en mostrador, Gastos y Pedidos a proveedores (columnas Lote y Caducidad).
2. **Ventas** (salidas): solo se elige un lote existente del artículo en un desplegable; la caducidad viene dada por el lote y no es editable; no se pueden crear lotes.
3. **Compras** (entradas: gastos, pedidos): lote y caducidad editables libremente.
4. En pedidos pendientes de recibir se propone el lote provisional `***PDTE` con caducidad `01/01/1000`; al recibir (pedido recibido o factura de gasto) se introducen los definitivos.
5. El lote se crea en el artículo solo cuando las existencias entran en almacén.
6. Si el artículo no tiene trazabilidad o el código no existe, no se puede indicar lote ni caducidad.
7. Lector de códigos: siempre con el foco en la columna Lote. Falla si el código no es reconocido como propio/compatible o, en ventas, si el lote/caducidad no existen en el artículo.
8. Con trazabilidad, artículo y lote+caducidad son **dos códigos de barras distintos** (en la misma etiqueta), a diferencia de tallas/colores.

**Flujos**: línea → código de artículo → columna Lote → `Intro`/`Alt ↓` → elegir (ventas) o teclear lote y caducidad (compras), o leer con el lector.

**Mejoras para Factora**
- Una línea de venta puede repartirse entre varios lotes (o se divide automáticamente) si un lote no basta.
- Leer GS1-128/DataMatrix con AI (01) GTIN, (10) lote, (17) caducidad en un solo escaneo.
- Bloqueo (configurable) de venta de lotes caducados.

**Dudas abiertas**
- La ayuda escribe el lote provisional como `***PDTE` y como `***PTDE`; comprobar cuál es en la demo.
- Si se puede vender un lote caducado o con stock insuficiente (¿aviso de rotura por lote?).
- Formato del código de barras de lote+caducidad (simbología y composición).

---

## Caducidad de lotes (listado)

**Propósito.** Listar lotes que caducarán pronto.

**Reglas de negocio**
1. Parámetros: plazo en días y familias a examinar.
2. Resultado: lotes que caducan antes de hoy + plazo, ordenados por fecha de caducidad, con sus existencias.
3. Se ignoran lotes sin existencias o con existencias negativas.

**Flujos**: Listados → Caducidad de lotes → plazo y familias → Imprimir/Visualizar/Publicar.

**Mejoras para Factora**: incluir ya caducados con stock en una sección aparte; exportar CSV.

**Dudas abiertas**: si incluye lotes ya caducados (fecha < hoy) con existencias.

---

## Trazar un lote (estadística)

**Propósito.** Ver todas las entradas y salidas de un lote concreto (para retiradas sanitarias).

**Reglas de negocio**
1. Se introduce el código de artículo y el lote.
2. «Ver lotes» lista los lotes del artículo encontrados en el histórico de movimientos (no solo los vigentes).
3. «Trazar» muestra todos los movimientos conocidos (compras y ventas con documento, fecha, titular, cantidad).
4. Se puede Imprimir, Visualizar o Publicar el listado.

**Flujos**: Estadística → Trazar un lote → código → Ver lotes / teclear lote → Trazar → Imprimir.

**Mejoras para Factora**: trazabilidad inversa (de un cliente a todos los lotes recibidos); exportar lista de clientes afectados con datos de contacto.

**Dudas abiertas**: columnas exactas del resultado.

---

## Etiquetas de artículos con trazabilidad

**Reglas de negocio**
1. Columna lote/caducidad en Disponibles y Seleccionados.
2. «Uno»: elegir lote manualmente; «Rango»: lote en blanco; «Recientes» (recomendado): lotes y caducidades tal como figuran en las compras.
3. Campos de formato: Lote, Caducidad y «Lote y Caducidad (cód. barras)», que imprime un código de barras propio con lote y caducidad, legible después por el lector en las ventas.

**Mejoras para Factora**: etiqueta GS1-128 estándar con GTIN + lote + caducidad.
