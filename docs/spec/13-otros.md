# 13 — Menú Otros: etiquetas, suprimir ejercicio, calculadora

Fuente: ayuda cap. «El menú Otros» y «Calculadora» (iconos de acceso rápido). La configuración está en el doc 12; la personalización de códigos de barras con tallas y colores, en el doc 14.

---

## Etiquetas de correspondencia

**Propósito.** Imprimir etiquetas de dirección de clientes o proveedores con un formato de etiquetas, eligiendo los destinatarios mediante búsquedas acumulativas.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| fichero | clientes / proveedores | dónde se busca | — |
| copias | entero | copias por defecto de cada etiqueta añadida | — |
| código | texto | código del titular | `Cliente._bf`/`Proveedo._bf` CODIGO |
| nombre | texto | nombre | NOMBRE |
| contacto | texto | persona de contacto | CONTACTO |
| dirección | texto | | DIRECCION |
| ciudad | texto | CP y población | CIUDAD |
| etq | entero | nº de etiquetas de ese titular | columna «Etq» |

**Reglas de negocio**
1. Métodos de búsqueda (pestañas):
   - **Uno**: se teclea un titular, exista o no en el fichero; va directamente a Seleccionados.
   - **Rango**: código desde–hasta; en clientes, además filtro por Ruta o Agente.
   - **Código postal**: por los primeros dígitos del CP (mínimo 2), para envíos por provincia o población.
   - **Recientes** (solo clientes): clientes con algún documento (facturas, albaranes o presupuestos) desde una fecha dada.
2. El resultado de la búsqueda va a **Disponibles**; se marcan y con Añadir pasan a **Seleccionados**. Se puede repetir con otras búsquedas.
3. Seleccionar dos veces el mismo titular incrementa su nº de etiquetas en vez de duplicarlo.
4. El nº de etiquetas (Etq) se puede editar a mano en ambas rejillas.
5. Eliminar quita una etiqueta de Seleccionados.
6. Imprimir usa el formato de etiquetas de correspondencia; Configurar abre el editor de formatos.
7. Se puede empezar en cualquier fila/columna de la hoja si el formato lo pide (doc 10), aprovechando hojas empezadas.
8. Al agrupar todo en una impresión se reduce el desperdicio de la última fila.

**Flujos**: Otros → Etiquetas de correspondencia → elegir fichero y copias → pestaña de búsqueda → buscar → marcar → Añadir → (repetir) → Imprimir.

**Atajos y UI**: rejillas Disponibles/Seleccionados con columna Etq editable con clic; botones Añadir, Eliminar, Seleccionar, Imprimir, Configurar.

**Mejoras para Factora**: elegir dirección fiscal o comercial; exportar a CSV para combinación de correspondencia; filtrar por provincia derivada del CP; respetar marcas de «no enviar publicidad».

**Dudas abiertas**: si se usa dirección comercial (DIRECCION) o fiscal (DIRECCIONF); si «Recientes» incluye ventas en mostrador o pedidos.

---

## Etiquetas de artículos

**Propósito.** Imprimir etiquetas de precio/código de barras para artículos, típicamente para la mercancía recién recibida.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| tarifa | 1..3 | tarifa de venta de la que se toma el PVP | `Articulo._bf` VENTA1..3 |
| código | texto | | CODIGO |
| descripción | texto | | DESCRIPCIO |
| pvp | importe | según tarifa (con IVA según IVAINCL) | VENTA1..3, IVAINCL |
| etq | entero | nº de etiquetas | — |
| talla, color | texto | si la empresa usa tallas/colores | `Tallasyc._bf` CTC |
| lote, caducidad | texto, fecha | si la empresa usa trazabilidad | `Trazabil._bf` LOTE, CADUCIDAD |

**Reglas de negocio**
1. Antes de buscar se elige la Tarifa (de las tres de venta); cada búsqueda toma el PVP de la tarifa vigente en ese momento.
2. Métodos: **Uno**, **Rango** (con nº de copias elegido por el usuario) y **Recientes**.
3. Recientes = artículos que han entrado en almacén por facturas de gastos o por pedidos desde una fecha; el nº de etiquetas es la cantidad que entró. Se ignoran los pedidos ya facturados (para no contar dos veces).
4. Seleccionar dos veces un artículo incrementa sus etiquetas; Etq editable a mano.
5. Con tallas/colores: rejillas con columnas talla/color; en «Uno» hay que elegirlas; en «Rango» quedan en blanco; en «Recientes» se toman de los documentos de compra.
6. Con trazabilidad: columna lote/caducidad; mismas reglas que el punto anterior.
7. Talla/color genéricos o en blanco no imprimen nada.
8. Configurar abre el editor de formatos de etiqueta; se puede empezar en cualquier fila/columna.

**Flujos**: Otros → Etiquetas de artículos → Tarifa → buscar → Añadir → Imprimir.

**Mejoras para Factora**: elegir tarifa por línea; incluir precio por unidad de medida (obligatorio en comercio minorista); vista previa en PDF; impresoras térmicas de etiquetas (ZPL/EPL).

**Dudas abiertas**: si el PVP impreso incluye IVA siempre o depende de IVAINCL; si «Recientes» incluye gastos sin contenido (no debería).

---

## Suprimir un ejercicio

**Propósito.** Borrar de los ficheros documentales todos los documentos de un ejercicio para reducir tamaño.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| ejercicio | año | ejercicio a suprimir | FECHA de los documentos |

**Reglas de negocio**
1. Afecta a Ingresos, Albaranes, Presupuestos, Ventas en mostrador, Gastos y Pedidos a proveedores, con sus líneas (`Conteni`) y plazos (`Plazos`).
2. No se suprimen documentos no pagados del todo ni los pendientes de facturar.
3. No repone existencias (el stock queda como está).
4. Operación irreversible; se recomienda copia de seguridad previa.
5. Desde la ventana hay un enlace a «Borrar un rango de documentos», que sí revierte efectos en existencias.
6. Desaconsejado salvo necesidad (útil sobre todo en red con ficheros grandes).

**Flujos**: Otros → Suprimir un ejercicio → elegir ejercicio → confirmar.

**Mejoras para Factora**
- **No ofrecer el borrado** de facturas emitidas: la normativa obliga a conservarlas (4 años fiscal, 6 mercantil) y Veri\*factu exige integridad de registros. En su lugar: **archivar ejercicio** (copia a fichero de archivo de solo lectura, consultable) y compactar la base activa.
- Permitir purgar presupuestos/pedidos antiguos no convertidos.

**Dudas abiertas**: si también limpia Bancos y Bienes de inversión; si «pendiente de facturar» se refiere a FACTURADO=falso en albaranes/presupuestos/pedidos.

---

## Calculadora

**Propósito.** Calculadora accesible desde el menú y desde el icono de acceso rápido de cualquier campo numérico; puede volcar el resultado en el campo.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| pantalla | decimal | número actual | — |
| memoria | decimal | valor guardado | — |
| expresión | texto | operación en curso con paréntesis | — |

**Reglas de negocio**
1. Operaciones + − × ÷ con expresiones anidadas entre paréntesis.
2. El separador decimal es la coma; se aceptan tanto `.` como `,` al teclear.
3. `=` o `Intro` calcula el resultado aunque haya paréntesis sin cerrar.
4. `Ctrl Intro` calcula, cierra y vuelca el resultado en el campo asociado.
5. `Esc` cierra sin volcar.
6. `C` borra el número en pantalla; `Inicio` borra toda la operación (AC); `Retroceso` borra el último dígito.
7. `S` cambia el signo (±); el signo menos siempre es resta.
8. `E` introduce el cambio euro/peseta (166,386).
9. Memoria: `I` guarda (Min), `R` recupera (MR), `Ctrl +` suma a memoria (M+), `Ctrl −` resta de memoria (M−) (con las teclas del teclado numérico).
10. Los campos numéricos solo admiten dígitos y un separador decimal (si admiten decimales).

**Flujos**: icono de acceso rápido del campo numérico (u Otros → Calculadora) → operar → `Ctrl Intro`.

**Atajos y UI**: los indicados; botones equivalentes en pantalla (C, AC, ±, Min, MR, M+, M−, =).

**Mejoras para Factora**: permitir escribir expresiones directamente en cualquier campo numérico (p. ej. `12*3,5+2`) evaluadas al salir del campo, con aritmética decimal exacta; eliminar la tecla del cambio a pesetas o mantenerla solo como constante.

**Dudas abiertas**: precisión/decimales de la calculadora y redondeo al volcar en un campo con menos decimales; si `Ctrl Intro` está disponible al abrirla desde el menú (sin campo asociado).
