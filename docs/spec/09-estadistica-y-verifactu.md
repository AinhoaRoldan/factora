# 09 — Estadística y consulta Veri\*factu

> Fuente: ayuda de FactuCont 5, capítulo «El menú Estadística», más «Certificado de facturas
> (empresa activa)», «Qué cubre SMART» y «Facturar ventas en mostrador». Esquema en
> `re/esquema_tablas.txt`. Redacción propia (sala limpia). La normativa Veri\*factu citada
> (RD 1007/2023, Orden HAC/1177/2024) se resume de memoria y **debe verificarse** contra los
> textos y XSD/WSDL publicados por la AEAT antes de implementar.

## Comportamiento común de las estadísticas

**Reglas de negocio**
1. Ventana dividida en dos zonas vinculadas: **parámetros** (izquierda o arriba) y
   **resultado/gráfico** (derecha o abajo). Cambiar un parámetro recalcula la zona de resultado.
2. Acceso desde el menú Estadística, desde el menú emergente de los ficheros asociados y desde
   el botón «Estadística» de la barra de herramientas.
3. Botones Imprimir, Visualizar y Publicar con el mismo comportamiento que los listados
   (ver `08-listados.md`).
4. Botón **Agilizar**: acelera el cálculo cuando es lento (probablemente reduce resolución o
   desactiva el redibujado continuo; ver Dudas).
5. Moneda conmutable en barra de estado / F5.
6. Gráficos: impresión con la impresora de listados.

**Mejoras para Factora.** Cálculo en SQL con índices (no hará falta «Agilizar»); gráficos
interactivos (tooltips, zoom de rango); exportación CSV.

---

## Consumo de artículos

**Propósito.** Entradas y salidas de artículos (unidades e importe) entre dos fechas, con
balance, últimas fechas de compra/venta y gráfico temporal.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Agrupación | enum {artículos sueltos, agrupados por familias} | | UI |
| Ámbito | todos / rango | Rango por **código** (artículos) o lista de familias | `Articulo.CODIGO`, `FAMILIA` |
| Fecha inicial / final | fecha | | UI |
| Contabilizar | {entradas, salidas, balance} | Series a calcular/mostrar | UI |
| Desglose | enum {ninguno, tallas, colores, ambos} | Si la empresa usa tallas/colores | UI |
| Líneas de documentos | — | Movimientos | `Conteni` (`RFALIN`, `FECHA`, `CODIGO`, `CANTIDAD`, `PRECIO`, `DESCUENTO`, `VALESTOCK`) |
| Unidades / importe entrada | decimal | | calculado |
| Unidades / importe salida | decimal | | calculado |
| Balance | decimal | salidas − entradas | calculado |
| Última entrada / última salida | fecha | | calculado |
| Promedio | decimal | | calculado |

**Reglas de negocio**
1. Consumo = movimientos de entrada (compras) y salida (ventas) registrados en las líneas de los
   documentos dentro del período.
2. Para cada artículo (o familia) se calculan unidades e importe de entradas y de salidas.
3. **Balance = salidas − entradas.** Importe negativo = pérdida en el período; unidades
   negativas = ha entrado más de lo que ha salido (queda stock). Un balance negativo no implica
   que el producto no sea rentable (se informa en una nota).
4. Según lo marcado en Contabilizar se muestran también la fecha de la última compra y de la
   última venta.
5. Rango de artículos por código, nunca por descripción.
6. Gráfico: series Entradas, Salidas y Balance de **un** artículo/familia; una barra bajo el
   gráfico indica cuál.
7. Botones de color bajo el gráfico activan/desactivan cada serie (equivalen a Contabilizar).
8. Clic sobre una serie del gráfico la envía al fondo (reordenar capas).
9. Modo **Acumulado**: cada punto es el acumulado desde la fecha inicial, no el valor del día.
10. Anterior/Siguiente cambian al artículo/familia previo o siguiente (orden alfabético).
11. Cuadro resumen (abajo a la derecha) del elemento mostrado: unidades e importe de entradas y
    salidas, balance, promedio y fechas de última entrada/salida.

**Flujos.** Estadística → Consumo de artículos → agrupación, ámbito, fechas, contabilizar →
ver gráfico/resumen → navegar con Anterior/Siguiente → Visualizar/Imprimir/Publicar.

**Atajos y UI.** Clic en serie = enviar al fondo; Acumulado; Agilizar; F5.

**Mejoras para Factora.** Rotación de stock y cobertura (días); margen real si se guarda el
coste en la línea de venta; comparar con el período anterior.

**Dudas abiertas**
- ¿Qué documentos son entrada (gastos con contenido; ¿pedidos recibidos?) y cuáles salida
  (facturas, albaranes —¿sólo no facturados?—, tiques)? Cómo evitar el doble cómputo
  albarán→factura. Revisar `Conteni.VALESTOCK` y el prefijo de `RFALIN`.
- Importe: ¿con descuentos de línea y general?, ¿con o sin IVA?
- «Promedio»: ¿precio medio por unidad o media diaria?
- Qué hace exactamente «Agilizar».

---

## Consumo de clientes

**Propósito.** Qué compra cada cliente (cantidad e importe) en un período, con fechas de primera
y última compra.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Clientes | uno / varios / todos | | `Cliente.CODIGO` |
| Período | fechas (def. año en curso) | | UI |
| Detallar artículos | bool | Desglose por artículo | UI |
| Un cliente por hoja | bool | Sólo si se detallan artículos | UI |
| Cantidad, importe | decimal | | `Conteni` de documentos del cliente |
| Primera / última compra | fecha | Dentro del período | calculado |

**Reglas de negocio**
1. Período por omisión: año en curso.
2. Por cliente: cantidad e importe totales y fechas de primera y última compra en el período.
3. «Detallar artículos» añade una línea por artículo consumido.
4. «Un cliente por hoja» sólo se habilita con «Detallar artículos» (salto de página por cliente).
5. Zona inferior: consulta cliente a cliente con Anterior/Siguiente, recorriendo sólo clientes
   con movimientos.
6. Salida como listado (Visualizar/Imprimir/Publicar); moneda conmutable.

**Flujos.** Estadística → Consumo de clientes → clientes, período, opciones → consultar o
generar listado.

**Mejoras para Factora.** Ranking de clientes (Pareto), frecuencia de compra, clientes
inactivos.

**Dudas abiertas.** Documentos que cuentan (¿facturas + albaranes no facturados?); importe con o
sin IVA; selección «varios» (¿rango Desde/Hasta?).

---

## Consumidores de un artículo

**Propósito.** Qué clientes han comprado un artículo en un período, separando factura y albarán.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Artículo | código | Se introduce por código | `Articulo.CODIGO` |
| Período | fechas (def. año en curso) | | UI |
| Cliente | texto | | `Ingreso.NOMBREF`, `Albaran.NOMBREF` |
| Unidades en factura / en albarán / total | decimal | | `Conteni.CANTIDAD` |

**Reglas de negocio**
1. Toma las **salidas** del artículo en facturas y albaranes del período (no tiques: no tienen
   cliente).
2. Por cliente: unidades por factura, unidades por albarán y suma de ambas.
3. Anterior/Siguiente pasan al artículo previo/siguiente por **código**.
4. Zona inferior con resumen equivalente al listado; Agilizar disponible.

**Flujos.** Estadística → Consumidores de un artículo → artículo y período → consultar o listar.

**Mejoras para Factora.** Incluir importe y última fecha; alertas de recall por lote
(trazabilidad).

**Dudas abiertas.** Un albarán ya facturado ¿cuenta en albarán y en factura? ¿Muestra importes?

---

## Cálculo del beneficio

**Propósito.** Ingresos, gastos y su diferencia (beneficio) en un período, en gráfico y cifras.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Período | fechas | | UI |
| Contabilizar | {ingresos, gastos, beneficio} | Series | UI |
| Sólo lo pagado | bool | Excluye importes pendientes | `PENDIENTE` / `Plazos` |
| Acumulado | bool | Modo del gráfico | UI |
| Total ingresos / gastos / beneficio | decimal | | `Ingreso`, `Mostrad`?, `Gastos` |

**Reglas de negocio**
1. Beneficio = ingresos − gastos del período. **No** es margen sobre coste de lo vendido
   (el programa no guarda el coste de las salidas).
2. «Sólo lo pagado» deja fuera los plazos pendientes (criterio de caja aproximado).
3. Gráfico de ingresos, gastos y beneficio por día o **acumulado**; barra indicadora del
   período bajo el gráfico.
4. Clic en una serie la envía al fondo (útil en acumulado, donde el beneficio tapa los gastos).
5. Cifras exactas en la zona inferior: total ingresos, total gastos, beneficio.
6. **No hay listado**: sólo se imprime el gráfico.
7. Moneda conmutable.

**Flujos.** Estadística → Cálculo del beneficio (o desde el menú emergente de Gastos) →
período, series, sólo pagado → ver gráfico/cifras → imprimir gráfico.

**Mejoras para Factora.** Cuenta de resultados simplificada por epígrafes de gasto; comparativa
interanual; amortizaciones incluidas como gasto (coherente con el 130); exportable.

**Dudas abiertas**
- ¿Usa bases imponibles o totales con IVA?
- ¿Incluye tiques? ¿Gastos no deducibles? ¿Amortizaciones?
- «Sólo lo pagado»: ¿por fecha de documento o fecha de cobro?

---

## Consultar Veri\*factu

**Propósito.** Mostrar lo que la **AEAT tiene registrado** de las facturas y tiques de la
empresa remitidos por Veri\*factu (no los datos locales), para comprobar que el envío ha sido
correcto.

### Contexto Veri\*factu en FactuCont (datos relacionados)

| Elemento | Descripción | Origen |
|---|---|---|
| Estado Veri\*factu del documento | Estado de envío/registro de cada factura y tique | `Ingreso.VF_ESTADO`, `Mostrad.VF_ESTADO` (N 1) |
| Documento rectificado | Nº de la factura a la que rectifica | `Ingreso.RECTIFICA`, `Mostrad.RECTIFICA` (C 10) |
| Certificado de facturas | PKCS#12 (`.pfx`/`.p12`) con clave privada; sirve para firmar PDFs y para el registro telemático | Configuración → Certificado de facturas (empresa activa) |
| Tipo de impuesto | IVA / IPSI / IGIC / Otros, o «Exento de Veri\*factu» cuando legalmente proceda | misma sección |
| Servicio de envío | El registro telemático está incluido en el servicio de mantenimiento de Binarema (SMART) | Introducción |

### Datos mostrados en la consulta

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Tipo | factura / tique (simplificada) | Se muestran juntos | respuesta AEAT |
| Nº serie y número | texto | Identificador de la factura | respuesta AEAT |
| Fecha de expedición | fecha | | respuesta AEAT |
| Destinatario | NIF / nombre | (si lo hay) | respuesta AEAT |
| Importe total | decimal (±) | | respuesta AEAT |
| Barra | gráfico | Longitud proporcional al importe frente al máximo del mes; verde si positivo, rojo si negativo | calculado |
| Desglose [+] | líneas | Bases imponibles y cuotas por impuesto/tipo | respuesta AEAT |
| Orden | — | Orden de registro en la AEAT, más recientes primero | respuesta AEAT |

### Reglas de negocio
1. La fuente de datos es **exclusivamente** la AEAT (servicio de consulta de Veri\*factu), no
   las tablas locales.
2. Abarca los registros de los últimos años (ver Dudas sobre el rango y cómo se elige).
3. Facturas completas y simplificadas (tiques) se presentan en una única lista.
4. Orden: por orden de registro en Veri\*factu, descendente (lo último registrado arriba).
5. Cada fila es expandible con [+] para ver el desglose de bases y cuotas.
6. Cada fila lleva una barra horizontal: verde para importes positivos, roja para negativos
   (rectificativas/abonos), con longitud relativa al **máximo mensual** de importe.
7. Requiere certificado de facturas activo (autenticación ante la AEAT con el NIF del obligado
   o un apoderado).
8. Si la empresa está configurada como «Exento de Veri\*factu», no hay nada que consultar.

### Reglas normativas que Factora debe cumplir (RD 1007/2023, Orden HAC/1177/2024) — verificar
9. Cada factura genera un **registro de facturación de alta**; una anulación genera un
   **registro de anulación**. Ambos se encadenan: cada registro incluye la huella del anterior
   y su propia huella **SHA-256** calculada sobre campos concretos en un orden fijado por la Orden.
10. Datos esenciales del registro de alta: NIF del emisor, serie y número, fecha de expedición,
    tipo de factura (completa, simplificada, simplificada con destinatario identificado,
    rectificativas por motivo), tipo de rectificación (por sustitución o por diferencias) y
    facturas rectificadas, destinatarios, desglose por impuesto (IVA / IPSI / IGIC / Otros),
    clave de régimen, calificación (sujeta/no sujeta, exenta con causa), tipo, base, cuota,
    recargo de equivalencia, cuota total, importe total, encadenamiento, identificación del
    sistema informático, fecha-hora-huso de generación, tipo de huella y huella.
11. La factura impresa/PDF lleva **código QR** con la URL de cotejo de la AEAT (NIF, serie-número,
    fecha, importe total) y, en modalidad Veri\*factu, la leyenda correspondiente.
12. Los registros no pueden alterarse: corregir una factura = rectificativa o registro de
    subsanación/anulación, nunca editar el emitido.
13. El sistema debe conservar un **registro de eventos** (arranque, exportaciones, fallos de
    envío, etc.) — fuera de esta ventana pero relacionado.
14. Envío: servicio web SOAP de la AEAT con certificado; control de flujo (tiempo de espera
    entre envíos y nº máximo de registros por envío indicados en la respuesta). Ante caída, los
    registros quedan pendientes y se reintentan.
15. El servicio de consulta de la AEAT se invoca por **ejercicio y período (mes)** y devuelve
    resultados **paginados**; también admite filtros (contraparte, número, fecha). Para «últimos
    años» habrá que iterar meses (verificar con el WSDL).
16. Cada registro devuelto incluye su **estado** en la AEAT (correcto, aceptado con errores,
    anulado) y datos de presentación; conviene mostrarlo.

### Flujos
1. Estadística → Consultar Veri\*factu.
2. El programa se conecta con la AEAT usando el certificado de la empresa y descarga los
   registros.
3. El usuario recorre la lista (más reciente arriba), expande [+] para ver el desglose.

### Atajos y comportamiento de UI
- Lista expandible con [+]; barras de magnitud verde/roja por fila.

### Mejoras para Factora
- **Cotejo automático local ↔ AEAT**: marcar registros locales no presentes en la AEAT, registros
  de la AEAT sin documento local, diferencias de importe/desglose y de huella; actualizar
  `estado_verifactu` local con el resultado.
- Filtros por período, serie, tipo de factura, estado y destinatario; búsqueda por número.
- Mostrar estado del registro (correcto / con errores / anulado) y el CSV o identificador de
  presentación; enlace al QR de cotejo.
- Caché local de la última consulta con fecha, para trabajar sin conexión.
- Exportar a CSV y PDF.
- Panel de cola de envíos pendientes y reintentos (registro de eventos visible).
- Envío directo a la AEAT con el certificado del usuario (sin depender de un servicio de
  terceros); opcionalmente vía colaborador social/apoderamiento.
- Tener en cuenta los aplazamientos de obligatoriedad (RD 254/2025 y RDL 15/2025: según la
  información disponible, 2027) — verificar fecha vigente; la app puede funcionar en modo
  Veri\*factu voluntario antes.

### Dudas abiertas
- ¿FactuCont envía directamente a la AEAT con el certificado del usuario o a través de un
  servidor de Binarema (SMART)? ¿La consulta también pasa por Binarema?
- Valores de `VF_ESTADO` (N 1): ¿0 = no enviado, 1 = enviado correcto, 2 = con errores,
  3 = rechazado, …? Comprobar en la demo.
- Rango de la consulta: ¿cuántos años?, ¿lo elige el usuario?, ¿cómo pagina?
- «Máximo mensual» de las barras: ¿máximo absoluto de importe de las facturas de ese mes o del
  total mensual?
- ¿Muestra registros de anulación y subsanaciones como filas propias?
- ¿Qué campos aparecen exactamente en la fila (destinatario, tipo de factura, estado)?
- ¿Cómo se comporta con IGIC/IPSI (empresas en Canarias, Ceuta, Melilla)?
