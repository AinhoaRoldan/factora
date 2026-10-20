# 16 — Códigos de barras

Fuente: ayuda «Apéndice B: Códigos de barras», propiedades de campo del editor de formatos, «Funcionamiento como TPV» y «Personalizar códigos de barras con tallas y colores». Campos: `Articulo._bf` CODIGO C14, RFAPROV C14; `Cliente._bf` CODIGO C6.

---

## Lectura con lector de códigos de barras

**Propósito.** Introducir artículos en documentos (sobre todo ventas en mostrador) leyendo su código.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| código_leído | texto | cadena enviada por el lector | — |
| sensibilidad | tiempo | umbral para distinguir lector de tecleo | Configurar → TPV |

**Reglas de negocio**
1. El lector se conecta como teclado; el programa lo distingue por la velocidad de entrada (décimas de segundo); los de puerto serie no se admiten.
2. Con el foco en la columna Código de la rejilla, se busca un artículo cuyo **Código** o **Referencia del proveedor** coincida con lo leído y se rellena la línea.
3. Lectura detectada como lector: crea la línea y pasa a una nueva automáticamente; si el artículo ya está en el documento, incrementa la cantidad en lugar de añadir línea.
4. Búsqueda EAN-13: primero se busca el código tal cual (13 dígitos); si no existe, se quitan los ceros a la izquierda y el dígito de control y se busca el resto.
5. Se aceptan lectores que envían 12 dígitos omitiendo el cero inicial de un EAN-13; no se acepta que omitan el dígito de control (configurar el lector para que envíe los 13 dígitos). Que el lector no verifique el control no afecta.
6. Con tallas y colores: se prueban los patrones en orden (Estándar primero); si ninguno da una combinación existente, se aplica la regla 4 (doc 14).
7. Con trazabilidad: el código de lote+caducidad se lee con el foco en la columna Lote (doc 15).
8. Consecuencia de la regla 4: códigos de artículo que empiezan por cero (p. ej. `002937`) pueden no encontrarse nunca, o varios artículos (`2937`, `002937`, `000002937`) imprimen el mismo código y se encuentra siempre el primero. Recomendación: no usar códigos que empiecen por cero, salvo que todos tengan 12 o 13 dígitos.
9. Code39: el lector debe configurarse con el juego de caracteres reducido (ver abajo) o devolverá caracteres distintos.

**Flujos**: Ventas en mostrador → foco en Código → leer → (cantidad +1 si repetido) → siguiente lectura.

**Mejoras para Factora**
- Detección por prefijo/sufijo del lector (configurable) además de por tiempo.
- Tabla de códigos de barras alternativos por artículo/variante (varios EAN por artículo) con índice único: elimina la ambigüedad de los ceros a la izquierda.
- Aviso de colisión al dar de alta un código cuya forma EAN-13 ya existe.
- Soporte UPC-A, EAN-8 y GS1-128/DataMatrix.

**Dudas abiertas**: si la búsqueda por Referencia del proveedor aplica también la regla de eliminar ceros; orden de prioridad Código vs Referencia del proveedor.

---

## EAN-13 (impresión y dígito de control)

**Propósito.** Simbología numérica de 13 dígitos (12 de datos + control), la más común.

**Reglas de negocio**
1. Solo dígitos. Si el código tiene algún carácter no numérico o más de 13 dígitos, **no se puede** imprimir en EAN-13.
2. Con menos de 12 dígitos se rellena con ceros a la izquierda hasta 12.
3. Con 12 dígitos se calcula y añade el dígito de control.
4. Con 13 dígitos se imprime tal cual, sin recalcular ni comprobar el control.
5. Cálculo del dígito de control (estándar GS1): numerando los 12 dígitos de izquierda a derecha, los de posición impar pesan 1 y los de posición par pesan 3; se suman los productos; control = (10 − (suma mod 10)) mod 10.
   - Ejemplo verificable: `2937` → `000000002937`; suma = 2·1 + 9·3 + 3·1 + 7·3 = 53 → control 7 → `0000000029377`.
6. El número legible nunca se imprime bajo las barras; se añade el campo de código como texto si se desea.
7. Ancho fijo: cualquier EAN-13 ocupa lo mismo.

**Mejoras para Factora**: validar el dígito de control de códigos de 13 dígitos (avisar si es incorrecto); imprimir el texto legible estándar bajo las barras como opción; permitir EAN-8.

**Dudas abiertas**: ninguna funcional; verificar en la demo el ejemplo `2937`.

---

## Code39

**Propósito.** Simbología alfanumérica de longitud variable.

**Reglas de negocio**
1. Juego de caracteres admitido: dígitos `0-9`, letras mayúsculas `A-Z`, espacio, `.`, `/`, `+`, `-`, `$`, `%`. Cualquier otro carácter (p. ej. `#`, minúsculas) impide imprimirlo en Code39 (y tampoco en EAN-13).
2. Longitud variable: el ancho crece con el nº de caracteres; en una caja de tamaño fijo, códigos más largos quedan más apretados.
3. Si el código no cabe en el espacio reservado, no se imprime.
4. Un Code39 de 4 caracteres ocupa lo mismo que un EAN-13; con 5 o más ocupa más.

**Mejoras para Factora**: Code128 como alternativa alfanumérica más compacta; aviso en vista previa cuando el módulo resultante sea demasiado fino para la resolución de la impresora.

**Dudas abiertas**: si se incluyen los asteriscos de inicio/fin (estándar) y si se usa dígito de control módulo 43.

---

## Selección de simbología e impresión en formatos

**Propósito.** Decidir cómo se imprime un campo de código como código de barras.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| tipo_código | EAN-13 / Code-39 / Óptimo | propiedad del campo en el formato | `TipoCodigo` en `._mt` |
| caja | mm | ancho y alto reservados | `TamX`, `TamY` |

**Reglas de negocio**
1. Campos imprimibles como código de barras: Código artículo, Código cliente y el campo Código de barras de las etiquetas de artículo (más «Lote y Caducidad (cód. barras)» con trazabilidad).
2. EAN-13 fuerza EAN-13; Code-39 fuerza Code39; **Óptimo** calcula el ancho en ambas y elige la que ocupe menos para cada código, por lo que en una misma tirada pueden mezclarse simbologías (solo usar si el lector lee ambas).
3. Las barras deben conservar proporciones exactas en píxeles de impresora; si el ancho reservado no es múltiplo adecuado, el código se imprime más pequeño que la caja (nunca se deforma).
4. Recomendaciones: usar el máximo ancho disponible; alto mínimo de unos 3 mm.
5. Con tallas y colores, el código impreso en etiquetas se compone según el patrón Estándar (doc 14); si no es aplicable, se imprime solo el código del artículo.

**Mejoras para Factora**: generación vectorial (SVG en Typst), lo que elimina el problema de escalado por píxeles; tamaño por «ancho de módulo» en mm con mínimos legibles; zona de silencio respetada.

**Dudas abiertas**: comportamiento cuando un código no es imprimible con la simbología forzada (¿hueco en blanco, aviso?).

---

## Códigos personalizados con tallas y colores (resumen)

Definidos en el doc 14 («Personalizar códigos de barras con tallas y colores»). Puntos clave para la implementación del codificador/decodificador:

1. Un patrón = plantilla de posiciones (artículo `A`, talla `T`, color `C`) + tabla de equivalencias talla→código y color→código.
2. Codificación: código de artículo ajustado a las posiciones `A` (relleno con ceros a la izquierda), seguido de los códigos de talla y color en sus posiciones; si el resultado es numérico de ≤12 dígitos se imprime en EAN-13 con control; si lleva letras, en Code39.
3. Decodificación: probar patrones por orden (Estándar primero); extraer artículo/talla/color; aceptar solo si la combinación existe; si no, siguiente patrón; si ninguno, búsqueda simple.
4. Las incidencias graves bloquean el asistente; previsiblemente (por confirmar en la demo) son equivalencias repetidas dentro de un mismo eje o más largas que su ancho en la plantilla.

**Mejoras para Factora**: guardar el código compuesto ya calculado por variante en la tabla de códigos alternativos para que la lectura sea una búsqueda indexada y no un intento de patrones.
