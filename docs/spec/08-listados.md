# 08 — Listados

> Fuente: ayuda de FactuCont 5, capítulos «El menú Listados» y «Características de los
> listados», más referencias a los ficheros de Artículos, Clientes, Agentes e Ingresos.
> Esquema en `re/esquema_tablas.txt`. Redacción propia (sala limpia).

## Comportamiento común de todos los listados

**Propósito.** Patrón compartido por todo lo que produce un informe imprimible (menú Listados,
libros de Contabilidad y estadísticas).

**Reglas de negocio**
1. Tres salidas: **Visualizar** (visor en pantalla), **Imprimir** (impresora de listados),
   **Publicar** (HTML a fichero `.htm` o como cuerpo de un correo).
2. El botón Publicar tiene un submenú (fichero / correo); la opción por defecto (en negrita)
   es configurable.
3. Publicar por correo no envía al momento: deja el mensaje en la bandeja de salida del gestor
   de correo interno.
4. Papel siempre A4, márgenes de 1 cm; el usuario no cambia formato, sólo impresora. Hay opción
   de configuración para ampliar el margen inferior.
5. La impresora de listados se elige en Fichero → Seleccionar impresora (origen de papel,
   calidad, color/BN) y se recuerda entre sesiones. Es distinta de la de documentos (que va en
   cada formato).
6. Casilla **Líneas resaltadas** en casi todos: filas alternas con fondo gris/blanco.
7. Moneda (euro/peseta) en la barra de estado; clic o F5 la conmuta. Excepción: recibos (sólo
   euro).
8. Listados con importes llevan sumas al pie de página y acumulado arrastrado («suma y sigue»).
9. Rangos Desde/Hasta vacíos = todo; fechas vacías = todas las fechas.

**Atajos del visor**

| Tecla | Acción |
|---|---|
| Esc | Cerrar |
| RePág / AvPág | Pantalla anterior/siguiente |
| Inicio / Fin | Primera / última página |
| Ctrl+P | Ir a página |
| Ctrl+1 | Zoom 100 % |
| Ctrl+A | Ajustar a ancho (por defecto) |
| Ctrl+I | Menú imprimir (todas / esta página / rango / seleccionar impresora) |
| Ctrl++ / Ctrl+− | Zoom ±25 % |

Cambiar impresora desde el visor la cambia también de forma permanente.

**Mejoras para Factora.** Generar PDF (Typst) en vez de HTML 4; exportar CSV/XLSX; filtros
guardables; eliminar pesetas y fax; no usar Ctrl+A para zoom (choca con «seleccionar todo»).

**Dudas abiertas.** Cabecera estándar del listado (empresa, fecha, filtros aplicados)?

---

## Tarifa de precios

**Propósito.** Imprimir la lista de precios de los artículos (compra o una de las tres tarifas
de venta).

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Ámbito | enum {todos, rango} | | UI |
| Desde / Hasta | texto | Valor según el orden elegido | UI |
| Precio | enum {compra, venta 1, venta 2, venta 3} | | `Articulo.COMPRA`, `VENTA1..3` |
| Orden | enum {código, concepto, familia, familia+código, familia+concepto} | | UI |
| Tarifa dual | bool | Precio en euros y pesetas | UI |
| Líneas resaltadas | bool | | UI |
| Código, descripción, familia, precio | — | Columnas | `CODIGO`, `DESCRIPCIO`, `FAMILIA` |

**Reglas de negocio**
1. Las opciones Tarifa de precios, Existencias e Inventario abren la **misma ventana**
   («Listado de artículos») en la pestaña correspondiente.
2. El rango Desde/Hasta se interpreta según el campo de **Orden**: por código, por concepto
   (descripción) o por familia. El selector rápido de Desde/Hasta vuelca el código, el concepto
   o la familia del artículo elegido según ese orden.
3. Con orden por familia se puede sub-ordenar por código o por concepto.
4. Precio listado: de compra o una de las tres tarifas de venta.
5. Tarifa dual: imprime dos columnas de precio (euro y peseta); si no, una en la moneda de la
   barra de estado.

**Flujos.** Listados → Tarifa de precios → ámbito/orden/precio → salida.

**Atajos y UI.** Selector rápido en Desde/Hasta; F5 moneda.

**Mejoras para Factora.** Precio con/sin IVA; tarifas ilimitadas; filtro por familia y por
proveedor como en existencias; sustituir «tarifa dual» por moneda alternativa genérica (o
eliminar).

**Dudas abiertas.** ¿El precio se muestra con o sin IVA (`IVAINCL` del artículo)? ¿Se agrupa
con subtítulo por familia?

---

## Listado de existencias

**Propósito.** Estado del almacén por artículo.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Ámbito | enum {todos, rango Desde–Hasta, una familia, un proveedor} | | UI |
| Sub-orden | enum {código, concepto} | Sólo con familia/proveedor | UI |
| Qué listar | enum {todas, bajo mínimos} | | UI |
| Ignorar sin existencias | bool | Excluye stock ≤ 0 | UI |
| Desglose | enum {ninguno, tallas, colores, ambos} | Sólo si la empresa usa tallas/colores | UI |
| Existencias / mínimo | decimal | | `Articulo.STOCK`, `STOCKMIN`; `Tallasyc.STOCK`, `STOCKMIN` |

**Reglas de negocio**
1. Ámbito: todos, rango, una familia (`FAMILIA`) o un proveedor (`PROVEEDOR`).
2. «Bajo mínimos»: sólo artículos cuyas existencias están por debajo del mínimo.
3. «Ignorar sin existencias»: excluye artículos con existencias cero o negativas.
4. Con tallas y colores activados aparece la casilla Desglose (por talla, color, ambos o nada);
   el desglose usa `Tallasyc` (clave `CTC`).
5. Moneda conmutable (si muestra importes).

**Flujos.** Listados → Listado de existencias → filtros → salida.

**Mejoras para Factora.** Incluir pendiente de recibir (pedidos no recibidos) y pendiente de
servir; desglose por lote (trazabilidad, `Trazabil`); exportar a pedido a proveedor.

**Dudas abiertas**
- «Bajo mínimos»: ¿`STOCK < STOCKMIN` o `≤`? ¿Ignora artículos con mínimo 0?
- Columnas exactas (¿incluye precio o valoración?).

---

## Inventario

**Propósito.** Inventario valorado: existencias × precio de compra por artículo, con acumulado.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Proveedor | todos / uno | | `Articulo.PROVEEDOR` |
| Familia | todas / una | | `Articulo.FAMILIA` |
| Con IVA | bool | Valorar con o sin IVA | UI, `Articulo.IVA` |
| Desglose tallas/colores | enum | Si la empresa lo usa | UI |
| Existencias, precio compra, importe | decimal | | `STOCK`, `COMPRA` |

**Reglas de negocio**
1. Importe de línea = existencias × precio de compra (opcionalmente con IVA aplicado).
2. Se **ignoran** artículos con existencias negativas o nulas.
3. Acumulado arrastrado al pie de cada página y total final.
4. Filtros: todos los proveedores o uno; todas las familias o una.

**Flujos.** Listados → Inventario → filtros → salida.

**Mejoras para Factora.** Valoración alternativa (precio medio ponderado, último precio de
compra); inventario a una fecha pasada reconstruido desde movimientos.

**Dudas abiertas.** ¿`Articulo.IVA` (F 1) es el índice en la tabla de tipos configurables?
(La ayuda indica que el artículo guarda la casilla, no el porcentaje.)

---

## Listado de documentos

**Propósito.** Relación informativa de documentos de cualquier fichero de ventas o compras
(no es libro registro legal).

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Fichero | enum {ingresos, albaranes, presupuestos, ventas en mostrador, gastos, pedidos a proveedores} | | `Ingreso`, `Albaran`, `Presupu`, `Mostrad`, `Gastos`, `Pedidos` |
| Modalidad | enum {de todos, de todos resumiendo, de uno} | | UI |
| Titular | código | Si «de uno» | cliente/proveedor |
| Estado | enum {pendientes, pagados, ambos} | | `PENDIENTE` |
| Serie | texto | | `NUMERO` |
| Período | fechas | Vacío = todas | `FECHA` |
| Sólo no facturados | bool | | `FACTURADO` |

**Reglas de negocio**
1. «De todos»: una línea por documento.
2. «De todos resumiendo»: una línea por cliente/proveedor con sus totales.
3. «De uno»: sólo documentos de un titular; **no disponible** para ventas en mostrador.
4. Estado: pendientes (importe pendiente ≠ 0), pagados (pendiente = 0) o ambos.
5. Serie obligatoria en el recuadro Rango; período opcional.
6. «Listar sólo no facturados»: inhabilitada para Ingresos y Gastos (siempre son facturas).
7. Totales al pie y acumulados; moneda conmutable.
8. Advertir que no cumple los requisitos de los libros registro.

**Flujos.** Listados → Listado de documentos → fichero, modalidad, estado, serie, período →
salida. También desde el menú emergente de cada fichero («Listado»).

**Mejoras para Factora.** Columnas configurables; exportación; filtro por agente, forma de
pago y estado Veri\*factu.

**Dudas abiertas**
- Columnas exactas por tipo de documento.
- ¿Presupuestos y pedidos tienen estado de pago? (Tienen `PENDIENTE` en el esquema.)
- ¿«Pedidos» con `RECIBIDO` se pueden filtrar?

---

## Ventas por forma de pago

**Propósito.** Total de ventas de un período agrupado por forma de pago, útil para cuadrar caja
y liquidaciones de tarjeta.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Período | fechas | | UI |
| Forma de pago | texto | Clave de agrupación | `FORMAPAGO` de `Mostrad`, `Ingreso`, `Albaran` |
| Total | decimal | | totales de documento |
| % | decimal | Peso sobre el total | calculado |

**Reglas de negocio**
1. Fuentes: ventas en mostrador, facturas de ingresos y albaranes del período.
2. Una línea por forma de pago con su total y su porcentaje sobre el total general.
3. Total general al pie (100 %).

**Flujos.** Listados → Ventas por forma de pago → período → salida.

**Mejoras para Factora.** Cierre de caja por usuario/terminal y arqueo; separar cobrado real
(plazos) de lo facturado.

**Dudas abiertas**
- ¿Excluye albaranes ya facturados para no contar dos veces? ¿Y tiques facturados?
- ¿Total con impuestos o base?
- ¿Filtra por serie?

---

## Listado de clientes y proveedores

**Propósito.** Listado de fichas de clientes o proveedores con columnas elegibles.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Tipo | enum {clientes, proveedores} | | UI |
| Desde / Hasta | texto | Por omisión vacío / «ZZZ» | UI |
| Agente | código | Sólo clientes | `Cliente.AGENTE` |
| Ruta | texto | Sólo clientes | `Cliente.RUTA` |
| Detallar | conjunto de campos | Columnas a incluir | campos de `Cliente` / `Proveedo` |

**Reglas de negocio**
1. Por omisión selecciona todos: Desde vacío, Hasta «ZZZ».
2. Clientes: filtro adicional por agente y por ruta.
3. El recuadro Detallar permite incluir o excluir campos (dirección, teléfonos, correo, NIF…).

**Flujos.** Listados → Listado de clientes y proveedores → filtros → campos → salida.

**Mejoras para Factora.** Rango por código real (no «ZZZ»); exportar CSV / vCard; etiquetas.

**Dudas abiertas.** Lista exacta de campos en Detallar; ¿rango por código o por nombre?

---

## Liquidación de agentes

**Propósito.** Calcular comisiones de agentes comerciales sobre facturas de ingresos.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Agente | todos / uno | | `Agente.CODIGO`, `Ingreso.AGENTE` |
| Período | fechas | Vacío = todas | `Ingreso.FECHA` |
| Tipo de comisión | enum {por factura, por artículos} | | UI |
| Facturas | enum {todas, sólo cobradas} | | `Ingreso.PENDIENTE` |
| % comisión de factura | decimal | | `Ingreso.COMISION` |
| % comisión de artículo | decimal | | `Articulo.COMISION` |
| Líneas | — | Para «por artículos» | `Conteni` (`CODIGO`, `CANTIDAD`, `PRECIO`, `DESCUENTO`) |

**Reglas de negocio**
1. Sólo facturas de **ingresos** (no tiques; para tiques, Liquidación de vendedores).
2. «Todos» lista los agentes juntos y da el **total** de comisiones (no una liquidación
   separada por agente).
3. **Por factura**: comisión = Σ (base imponible sin impuestos de la factura × % comisión
   guardado en la factura).
4. **Por artículos**: comisión = Σ por línea (importe neto de la línea × % comisión de la ficha
   del artículo).
5. En «por artículos» sólo cuentan líneas cuyo artículo existe en el fichero y tiene comisión;
   las demás se ignoran.
6. En «por artículos» el importe de línea descuenta tanto el descuento de línea como el
   descuento general del documento.
7. «Sólo cobradas»: únicamente facturas sin importe pendiente.

**Flujos.** Listados → Liquidación de agentes → agente, período, tipo, todas/cobradas → salida.

**Mejoras para Factora.** Liquidación por agente con detalle y total; marcar facturas como
liquidadas para no pagar dos veces; comisiones sobre lo cobrado en el período (criterio de caja).

**Dudas abiertas**
- `Ingreso.AGENTE` es C 20 (¿nombre?) mientras `Agente.CODIGO` es C 3: ¿cómo se enlaza?
- «Sólo cobradas»: ¿totalmente cobradas o la parte cobrada?
- Columnas del listado.

---

## Liquidación de vendedores

**Propósito.** Calcular incentivos de vendedores sobre ventas en mostrador.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Vendedor | todos / uno | | `Mostrad.AGENTE` |
| Período | fechas | | `Mostrad.FECHA` |
| % incentivo | decimal | Leído de la ficha al liquidar | `Agente.COMISION` |

**Reglas de negocio**
1. Se basa en ventas en mostrador (no en facturas).
2. Sólo liquidación global (no por artículos).
3. El tique **no guarda** el porcentaje: se lee de la ficha del vendedor en el momento de
   liquidar (un cambio de porcentaje afecta retroactivamente).
4. Agentes y vendedores comparten fichero y campo de porcentaje.

**Flujos.** Listados → Liquidación de vendedores → vendedor, período → salida.

**Mejoras para Factora.** Guardar el % en el tique en el momento de la venta.

**Dudas abiertas.** ¿Base del incentivo = base imponible del tique? ¿Opción «sólo cobradas»?

---

## Impresión de recibos

**Propósito.** Seleccionar plazos de cobro pendientes y emitir recibos impresos o una remesa
bancaria de adeudos directos; también crear recibos manuales.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Plazo: referencia | texto | Documento al que pertenece | `Plazos.REFERENCIA` |
| Plazo: tipo | carácter | Origen (factura/albarán/gasto) | `Plazos.TIPO` |
| Vencimiento | fecha | | `Plazos.FECHA` |
| Concepto | texto | Concepto del recibo | `Plazos.CONCEPTO` |
| Importe | decimal | | `Plazos.IMPORTE` |
| Cuenta del deudor | IBAN/BIC | | `Ingreso.CCC`, `BIC`, `DOMICILIA`; `Cliente.CCC`, `BIC` |
| Mandato SEPA | ref., fecha, tipo | | `Cliente.SEPA_MANDA`, `SEPA_FIRMA`, `SEPA_TIPO` |
| Cuenta del acreedor | IBAN/BIC | | `Empresa.CCC`, `BIC` (modificable) |
| Ordenante | texto | Nombre que verá el deudor | `Empresa.NOMBRE` (modificable) |
| Sufijo | 3 dígitos (def. 000) | Identificador del presentador junto al NIF | configuración empresa |
| Formato | enum {SEPA 19.14 CORE, SEPA 19.15 COR1, AEB 19, AEB 58} | | UI |
| Carpeta / nombre | texto (def. `Recibos.txt`) | | UI |

**Reglas de negocio**
1. Pestaña **Plazos existentes**: búsquedas sucesivas que van llenando la lista «Disponibles»;
   el usuario pasa los elegidos a «Seleccionados» (mismo patrón que Facturar albaranes).
2. Búsquedas: todos los plazos pendientes de un cliente, o todos los que vencen en una fecha.
3. Fuentes: plazos de Ingresos y de Albaranes.
4. Sólo euros; F5 no tiene efecto.
5. «Ignorar sin IBAN/BIC»: excluye plazos de facturas sin cuenta; si hubo exclusiones, avisa.
6. **Listar**: imprime la relación de recibos seleccionados (se recomienda guardarla).
7. **Imprimir**: imprime recibos en papel con formato editable (Configurar → Editor de
   formatos). **No** marca los plazos como pagados.
8. **A disco**: genera el fichero de remesa y **marca los plazos como pagados**.
9. **Deshacer**: habilitado sólo tras «A disco»; devuelve todos los recibos de esa remesa a
   pendientes. Debe usarse antes de modificar la selección o salir del programa.
10. Para que Deshacer sea posible, los plazos de un documento totalmente pagado no se borran,
    aunque la configuración diga lo contrario.
11. Concepto del recibo = concepto del plazo (texto configurable). Importe en letra en el
    idioma configurado (castellano, catalán, euskera, gallego).
12. Pestaña **Nuevos**: recibo manual con vencimiento, cliente, concepto e importe; «Añadir» lo
    pasa a Seleccionados. Se puede imprimir siempre; sólo va a disco si el cliente existe y
    tiene cuenta.
13. Diálogo A disco: carpeta y nombre (def. `Recibos.txt`), formato, datos de la empresa
    (precargados desde la ficha y la configuración, editables: otra cuenta, otro ordenante).
14. Siempre se deja copia de la última remesa como `RECIBOS.TXT` en la carpeta del programa.
15. La remesa sólo puede presentarse en la entidad de la cuenta del acreedor.
16. Las devoluciones del banco traen el código de cliente (coincide con el del fichero) y,
    con SEPA, el número de factura.

**Flujos**
1. Listados → Impresión de recibos.
2. Buscar plazos (cliente o fecha) → mover a Seleccionados (repetir).
3. (Opcional) crear recibos manuales en Nuevos.
4. Listar → Imprimir y/o A disco → (Deshacer si procede).

**Atajos y UI.** Listas Disponibles/Seleccionados con botones de traspaso.

**Mejoras para Factora**
- Generar remesas **SEPA XML pain.008** (esquema CORE; B2B como opción). COR1 desapareció en
  2017 y las normas AEB 19/58 están obsoletas: no implementarlas.
- Gestión explícita de **remesas** (entidad, estado: generada/enviada/cobrada/devuelta) en vez de
  marcar pagado al generar; registrar devoluciones (importar pain.002 / camt) y reabrir plazo.
- Validar mandato (referencia y fecha de firma) antes de incluir un recibo; secuencia
  FRST/RCUR.
- Guardar copia de cada remesa en el directorio de datos de la empresa, no en la del programa.

**Dudas abiertas**
- ¿Cómo sabe un plazo si está pagado? `Plazos` no tiene campo de estado: ¿se borra al pagarse?
  ¿Se marca vía `PENDIENTE` del documento? Comprobar en la demo (afecta a Deshacer y al listado
  de plazos pagados).
- Valores de `Plazos.TIPO`.
- «19.14 CORE» generado como `.txt`: ¿formato plano o XML?
- Dónde se configura el sufijo y el identificador de acreedor SEPA.

---

## Plazos pagados o pendientes

**Propósito.** Listado de vencimientos de cobro o pago en orden cronológico.

**Datos**

| Campo | Tipo | Descripción | Origen |
|---|---|---|---|
| Documentos | enum {ingresos, gastos, albaranes} | | UI |
| Estado | enum {pagados, pendientes} | | UI |
| Documento | todos / uno | | `Plazos.REFERENCIA` |
| Titular | todos / uno | | cliente/proveedor |
| Período | fechas | Vacío = todas | `Plazos.FECHA` |
| Omitir totalmente pagados | bool | | `PENDIENTE` = 0 |
| Columnas | — | Fecha, nº doc., titular (si todos), concepto, total doc., pagado/pendiente | `Plazos`, documento |

**Reglas de negocio**
1. Orden por fecha de vencimiento.
2. De albaranes, sólo los **no facturados**.
3. El titular aparece sólo cuando se listan todos.
4. Cada línea muestra el total del documento y el importe pagado o pendiente.
5. Sumas por página y acumulados.
6. «Omitir documentos totalmente pagados» los excluye.

**Flujos.** Listados → Plazos pagados o pendientes → filtros → salida.

**Mejoras para Factora.** Previsión de tesorería (cobros vs pagos por semana/mes); avisos de
vencidos; enlace a conciliación bancaria.

**Dudas abiertas.** Igual que en recibos: cómo se distingue un plazo pagado.
