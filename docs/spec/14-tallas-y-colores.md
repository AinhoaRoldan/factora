# 14 — Tallas y colores

Fuente: ayuda cap. «Tallas y colores» y apartado de configuración correspondiente. Tabla: `Tallasyc._bf` (CTC C25, STOCK F11,3, STOCKMIN F11,3).

---

## Activación y catálogo de tallas y colores

**Propósito.** Permitir que una empresa controle existencias por combinación de talla y/o color de cada artículo.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| usar_tallas | bool | | configuración de empresa |
| usar_colores | bool | | configuración de empresa |
| talla.nombre | texto ≤ 4 | p. ej. S, M, XL, 38 | configuración |
| color.nombre | texto | p. ej. Azul, Marengo | configuración |
| color.principal | RGB | color principal | configuración |
| color.secundario | RGB | segundo color opcional | configuración |
| color.patrón | enum | liso, listas horizontales, listas verticales, cuadros, estampado | configuración |
| color.código_recuperación | texto | código que identifica el color (p. ej. tipo `00505DA`) | derivado |

**Reglas de negocio**
1. Por omisión una empresa nueva no usa tallas ni colores.
2. Tallas y colores se activan independientemente (solo tallas, solo colores o ambos).
3. Incompatible con trazabilidad en la misma empresa.
4. El programa trae listas predefinidas de tallas y colores que se pueden editar (añadir, modificar, eliminar).
5. Una talla tiene como máximo 4 caracteres.
6. Un color tiene nombre y muestra: lisa (un color) o bicolor con patrón; se pueden intercambiar principal y secundario.
7. Activar/desactivar se aplica al pulsar Aceptar y reestructura la base de datos; es irreversible, se recomienda copia previa y un fallo durante el proceso puede perder datos.
8. Al desactivar, las existencias de todas las combinaciones de un artículo se suman en su existencia total; la información por talla/color se pierde.
9. Solo accesible con empresa abierta; en red, solo desde el servidor.
10. Si se borra un color que usan artículos, el editor de artículos muestra su código de recuperación en lugar del nombre; con ese código se puede volver a crear el color en la configuración y recuperar la asociación. En listados se muestra como «Sin nombre».

**Flujos**: Otros → Configurar → Tallas y colores / Trazabilidad → marcar Tallas/Colores → editar listas → Aceptar → aviso de copia de seguridad → reestructuración.

**Atajos y UI**: Insertar `Insert`; modificar `Intro`; eliminar `Ctrl Retroceso`; definir color `Ctrl Intro` o clic en la muestra (abre ventana de color con Seleccionar principal/secundario, Liso, Listas horizontales/verticales, Cuadros, Estampado, Intercambiar).

**Mejoras para Factora**
- Modelo genérico de **variantes**: atributos (talla, color, y otros como material) con valores; activación sin reestructurar la base (tablas separadas), reversible.
- Tallas con orden explícito y grupos de tallas (numéricas calzado, letras ropa).
- Colores con id estable; borrar = desactivar (sin necesidad de códigos de recuperación).

**Dudas abiertas**
- Cómo se forma el código de recuperación (¿índice + RGB?).
- Cómo se codifican talla y color dentro de `CTC` (C25: ¿código artículo 14 + talla 4 + color ~7?).
- Límite de nº de tallas/colores.

---

## Artículos con tallas y colores

**Propósito.** Definir qué combinaciones existen para un artículo y sus existencias por combinación.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| tiene_tallas_colores | bool | el artículo usa combinaciones | — |
| tallas_en_uso | lista | subconjunto de tallas de la empresa | — |
| colores_en_uso | lista | subconjunto de colores | — |
| combinación.existencias | decimal 11,3 | stock de la combinación | `Tallasyc._bf` STOCK |
| combinación.mínimo | decimal 11,3 | stock mínimo | `Tallasyc._bf` STOCKMIN |
| clave | texto 25 | artículo + talla + color | `Tallasyc._bf` CTC |
| existencias_total | decimal | suma (solo lectura) | `Articulo._bf` STOCK |
| combinación_guardada | nombre + conjunto | plantilla reutilizable de tallas/colores | — |

**Reglas de negocio**
1. Aunque la empresa use tallas y colores, cada artículo puede no usarlos (casilla, `F8`): útil para portes, arreglos, etc.
2. Si el artículo los usa, el campo Existencias general queda deshabilitado y se gestiona en la rejilla talla×color; los totales de existencias y mínimo arriba se recalculan como suma.
3. La combinación se configura pasando tallas/colores de Disponibles a En uso.
4. Siempre existe una talla genérica y un color genérico; un artículo solo con la genérica equivale a uno sin tallas/colores. Toda combinación tiene al menos una talla y un color; si no se elige ninguno, se usa el genérico. Se puede combinar genérico de un eje con valores concretos del otro (zapatillas: tallas + color genérico; bufanda: colores + talla genérica).
5. Las genéricas se muestran como tales en pantalla y listados internos, pero en documentos y etiquetas se imprimen en blanco.
6. Combinaciones guardadas: Guardar combinación (con nombre) y Usar combinación (opción por omisión del botón). Son solo una ayuda; cada artículo guarda su propia combinación.

**Flujos**: Editor de artículos → activar Tallas y colores (`F8`) → Configurar → mover tallas/colores → Aceptar → rellenar existencias y mínimos en la rejilla. Alternativa: Combinaciones → Usar combinación → doble clic.

**Atajos y UI**: `F8` activa/desactiva; en la ventana de combinación `Insert` (a En uso), `Supr` (a Disponibles), doble clic, multiselección con `Mayús`+flechas o `Ctrl`+clic.

**Mejoras para Factora**: precio y código de barras (EAN propio) por variante; SKU por variante; creación masiva de variantes.

**Dudas abiertas**: qué pasa con existencias de una combinación al quitar una talla de «En uso» (¿se pierden?, ¿se impide si hay stock?).

---

## Documentos con tallas y colores

**Propósito.** Indicar talla y color en cada línea para que las entradas y salidas afecten a la combinación correcta.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| línea.talla | texto | talla de la línea | `Conteni._bf` (estructura ampliada al activar) |
| línea.color | texto | color de la línea | ídem |

**Reglas de negocio**
1. Aplica a Ingresos, Albaranes, Presupuestos, Ventas en mostrador, Gastos y Pedidos a proveedores: columnas Talla y/o Color según configuración.
2. Las listas de la línea solo ofrecen las tallas/colores en uso del artículo.
3. Si el artículo no usa tallas/colores, las columnas quedan vacías y no editables.
4. Si el código no existe en el fichero de artículos, se ofrecen todas las tallas/colores de la empresa.
5. Si la línea acaba siendo un comentario, se borran talla y color.
6. Las altas y bajas de existencias se aplican a la combinación indicada.
7. Lector de códigos: con patrones definidos (siguiente módulo) un código leído rellena código, talla y color.

**Flujos**: en la rejilla Contenido, foco en Talla/Color → teclear iniciales (la lista se despliega y selecciona) o `Intro`/`Alt ↓` → flechas → `Intro`.

**Mejoras para Factora**: selector de matriz talla×color para introducir cantidades de muchas combinaciones de una vez (pedidos a proveedor).

**Dudas abiertas**: comportamiento si se cambia el código de artículo tras elegir talla/color.

---

## Listados, estadística y etiquetas con tallas y colores

**Reglas de negocio**
1. Listado de existencias e Inventario ofrecen «Desglose» (ninguno, por tallas, por colores, por ambos); Tarifas de precios no.
2. Con desglose, cada combinación se trata como un artículo independiente (p. ej. un artículo puede no estar bajo mínimos en total y tener combinaciones bajo mínimos).
3. Consumo de artículos (Estadística) admite desglose en el listado (entradas, salidas, balance por combinación); la gráfica siempre es por artículo sin desglose.
4. Etiquetas de artículos: columnas talla/color; campos de formato Talla y Color imprimen el nombre (no la muestra); el campo Código de barras imprime un código compuesto según el patrón Estándar; si no se puede usar, solo el código del artículo.

**Mejoras para Factora**: informe de bajo mínimos por variante; vista matriz de stock.

---

## Personalizar códigos de barras con tallas y colores

**Propósito.** Definir patrones que codifican artículo + talla + color en un único código de barras, para imprimirlos en etiquetas y reconocerlos al leerlos con el lector.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| patrón.nombre | texto | «Estándar» siempre existe | — |
| patrón.orden | entero | orden de evaluación | — |
| patrón.plantilla | texto | máscara con posiciones para artículo (A), talla (T), color (C), p. ej. `AAAAAAAATTCC` | — |
| equivalencia_talla | talla → código | código numérico o alfanumérico de cada talla | — |
| equivalencia_color | color → código | código de cada color | — |
| incidencias | texto | problemas detectados por fila | calculado |

**Reglas de negocio**
1. Solo visible con empresa abierta que use tallas/colores (en red, solo servidor).
2. El patrón **Estándar** no se puede borrar ni renombrar ni mover hacia abajo; sí editar. Siempre es el primero en evaluarse.
3. Al imprimir se usa el patrón Estándar; si no es aplicable al artículo, se imprime solo el código del artículo.
4. Al leer, se prueban los patrones en orden; la combinación artículo/talla/color resultante debe existir. Si ningún patrón encaja, se busca como código sin tallas/colores (reglas EAN13 del doc 16).
5. Ejemplo de composición: artículo `826710` relleno a 8 posiciones (`00826710`) + talla `38` + color `25` → `008267103825`.
6. Se pueden usar letras en las equivalencias, pero obliga a Code39 (se recomienda solo dígitos y longitud total ≤ 12 para usar EAN-13 con dígito de control).
7. Las incidencias graves (p. ej. códigos duplicados o que no caben) bloquean Anterior/Siguiente hasta resolverlas.
8. Último paso: prueba en ambos sentidos (código+talla+color → código de barras; código de barras → código+talla+color).
9. Solo Guardar conserva los cambios; Cancelar descarta toda la edición de patrones.

**Flujos**: Otros → Personalizar códigos de barras con tallas y colores → (texto explicativo) Siguiente → lista de patrones (Nuevo/Borrar/seleccionar) → Siguiente → plantilla → Siguiente → equivalencias de tallas → Siguiente → equivalencias de colores → Siguiente → prueba → Guardar.

**Atajos y UI**: asistente con Anterior/Siguiente; barra de estado con teclas disponibles en las rejillas de equivalencias.

**Mejoras para Factora**: además de patrones, permitir asignar un EAN-13 real (de fabricante) a cada variante y buscar por él primero; soporte GS1-128 con identificadores de aplicación.

**Dudas abiertas**
- Sintaxis exacta de la plantilla (letras admitidas, relleno, posiciones fijas o literales).
- Qué incidencias se consideran graves.
- Cómo se rellena el código de artículo si es más corto/largo que las A del patrón.
