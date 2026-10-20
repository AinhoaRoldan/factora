# 10 — Formatos de impresión

Fuente: ayuda cap. «El Editor de Formatos», «Los botones Imprimir y Configurar», «Impresión de documentos: original, copias y duplicados», «Reimprimir documentos»; plantillas predefinidas `re/prog2/*._mt` (solo para conocer nombres de campo y propiedades, no se reutilizan).

En Factora el editor visual se **sustituye por plantillas Typst**. Este documento fija el modelo conceptual del original, qué capacidades conservar y qué variables deben recibir las plantillas.

---

## Formato (fichero de formato y asignación a documentos)

**Propósito.** Un formato describe cómo se imprime un tipo de documento: impresora de destino, papel y qué objetos aparecen en cada posición. Cada documento imprimible tiene en cada momento un único formato asignado.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| nombre | texto libre | nombre del fichero de formato (largo, descriptivo) | nombre de fichero `.fmt` / `._mt` |
| versión | texto | versión del formato | `[Documento] Versión` |
| es_etiqueta | bool | formato de etiquetas (sin encabezado/pie) | `[Documento] Etiquetas` |
| modo_texto | bool | modo texto (matricial/TPV) frente a modo Windows (gráfico) | `[Documento] Texto` |
| copias | entero | nº de copias por omisión | `[Documento] NumCopias` |
| impresora | texto | impresora de destino | `[Documento] Impresora` |
| papel | código | tamaño de papel (A4, A5, definido por el usuario…) | `[Documento] Papel` |
| papel_ancho / papel_alto | mm | tamaño real del papel | `PapelAncho`, `PapelAlto` |
| orientación | enum | vertical / apaisada | `Orientación` |
| márgenes | mm (o caracteres en modo texto) | superior, inferior, izquierdo, derecho | `Superior`, `Inferior`, `Izquierdo`, `Derecho` |
| calidad, color, origen papel | enum | parámetros del controlador | `Calidad`, `Color`, `Origen` |
| bandas | lista | alto de Encabezado, Contenido, Pie | `[Banda0..2] Alto` |
| objetos | lista | objetos colocados | `[ObjetoN]` |
| asignación | por documento y puesto | qué formato usa cada tipo de documento | configuración local del puesto |

**Reglas de negocio**
1. Tipos de documento con formato propio: facturas de ingresos, albaranes, presupuestos, ventas en mostrador (tiques), pedidos a proveedores. También usan formato: recibos, etiquetas de artículos, etiquetas de correspondencia, modelos oficiales de Hacienda sobre papel oficial y la versión electrónica (correo-e) de los documentos.
2. Cada documento usa exactamente un formato a la vez; ese es el que usa el botón Imprimir.
3. Varios tipos de documento pueden compartir un formato si son compatibles (facturas, albaranes, presupuestos y tiques). Al imprimir, el programa pone automáticamente el título que corresponde (FACTURA, ALBARÁN, PRESUPUESTO, TIQUE).
4. Cambiar un formato compartido afecta a todos los documentos que lo usan.
5. Los formatos se guardan en la carpeta de datos de la empresa, por lo que entran en la copia de seguridad y son independientes entre empresas.
6. Se instala un juego de formatos predefinidos en una carpeta común; para usarlos se cargan, y al salir del editor se copian a la carpeta de la empresa.
7. Cargar un formato lo convierte en el formato por omisión de ese documento a partir de ese momento. Cambiar de impresora desde el menú rápido modifica el formato para recordar la nueva impresora.
8. Al salir del editor, si hay cambios sin guardar, se pregunta si se guardan. Si el formato no estaba en la carpeta de la empresa, se guarda allí automáticamente (equivale a «Guardar como»).
9. En la versión en red, la asignación documento→formato es por puesto (cada puesto puede usar formatos distintos para el mismo documento).
10. La primera vez que se entra al editor se avisa de la existencia de formatos predefinidos; el aviso se repite hasta marcar «no volver a mostrar».

**Flujos**
- Editor del documento → botón **Configurar** → abre el editor de formatos con el formato actual.
- Flecha del botón Configurar (en editor o barra de herramientas) → menú rápido: cambiar de formato o de impresora sin abrir el editor.
- Editor de formatos → Cargar formato (con accesos directos a «Formatos predefinidos» y a la carpeta de la empresa) → Guardar / Guardar como → Salir.

**Atajos y UI**: Cargar `Ctrl A`; Guardar `Ctrl G`; Guardar como `Mayús Ctrl G`; Configurar papel e impresora `Ctrl O`; Salir `Alt F4`. Barra de título con el nombre del formato. Barra de estado siempre muestra objeto(s) seleccionado(s), tipo y posición, y si se está en modo INSERCIÓN.

**Mejoras para Factora**
- Plantilla Typst por tipo de documento, guardada en la base de datos de la empresa (o carpeta de la empresa) con historial de versiones.
- Asignación plantilla↔(tipo de documento, serie) y opcionalmente por puesto; impresora asociada por puesto, no dentro de la plantilla.
- Galería de plantillas predefinidas copiables y vista previa en vivo con un documento real.

**Dudas abiertas**
- Si la asignación por puesto existe también en monopuesto (fichero de configuración local) y dónde se guarda.
- Significado de `PagImpresión` en `[Banda2]` (¿altura reservada, número de páginas?).

---

## Bandas y paginación

**Propósito.** Dividir la página en tres zonas para que la cabecera y el pie se repitan en cada página y las líneas del documento fluyan entre ellas.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| alto_encabezado | mm | desde el margen superior hasta la 1ª línea guía | `[Banda0] Alto` |
| alto_contenido | mm | alto de una repetición de línea | `[Banda1] Alto` |
| alto_pie | mm | desde la línea guía hasta el margen inferior | `[Banda2] Alto` |
| banda (objeto) | 0/1/2 | banda a la que pertenece cada objeto, según su posición | `[ObjetoN] Banda` |

**Reglas de negocio**
1. Encabezado: pegado al margen superior. Pie: pegado al margen inferior. Contenido: inmediatamente bajo el encabezado.
2. La banda de Contenido se repite una vez por cada línea del documento, apilándose hacia abajo.
3. Si las repeticiones no caben entre encabezado y pie, se abre una página nueva con su encabezado y pie, y se continúa; tantas páginas como hagan falta.
4. El alto de la banda de Contenido fija el interlineado de las líneas: más alto = más separación y menos líneas por página.
5. Cambiar el alto de una banda no mueve los objetos en el papel; un objeto pertenece a la banda en cuya zona queda su posición.
6. Formatos de etiquetas y recibos no tienen encabezado ni pie; la única banda (Contenido) se calcula sola a partir del papel, márgenes y filas/columnas.
7. No es posible imprimir «Página X de N» (el total no se conoce de antemano), ni imprimir solo una página concreta, ni objetos que solo salgan en una copia determinada.
8. Campos multilínea (desglose de bases, IVA, vencimientos…) necesitan alto suficiente; lo que no cabe se corta y no se imprime.

**Flujos**: arrastrar las líneas guía verdes a la izquierda del papel para cambiar el alto de cada banda; botón «Pegar objeto a la parte superior de su banda» para alinear la fila de contenido.

**Atajos y UI**: Sugerencia al pasar sobre una línea guía; el puntero cambia de forma.

**Mejoras para Factora**
- Con Typst la paginación es nativa: tabla de líneas con cabecera repetida, encabezado/pie de página y **«Página X de N»** (`counter(page)` final) — superamos al original.
- Filas de altura variable según la descripción (sin cortes); campos multilínea crecen solos.
- Marca «COPIA» por ejemplar posible porque cada ejemplar se renderiza con su propia variable.

**Dudas abiertas**
- Si una descripción larga en la banda de Contenido crece en alto o se corta (comprobar en la demo con una línea de 100 caracteres).
- Qué ocurre con objetos que caen entre dos bandas al redimensionar.

---

## Objetos del formato y sus propiedades

**Propósito.** Elementos que se colocan sobre las bandas: textos fijos, figuras, imágenes, campos de datos, códigos de barras y QR.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| tipo | enum | 0 texto fijo, 1 imagen?, 2 campo, 4 figura?, 5 campo (etiquetas/recibos), 6 código de barras, 7 QR | `[ObjetoN] Tipo` (correspondencia exacta por confirmar) |
| pos_x, pos_y | mm/caracteres | posición | `PosX`, `PosY` |
| tam_x, tam_y | mm/caracteres | tamaño | `TamX`, `TamY` |
| texto | texto | contenido de un texto fijo | `Texto` |
| campo | código | variable impresa | `Campo` |
| fuente, tamaño, color, estilo | — | tipografía (negrita, cursiva, subrayado) | `FNombre`, `FTamaño`, `FColor`, `Estilo` |
| alineación | izq/centro/der | alineación del texto dentro de la caja | `Alineación` |
| ancho_auto | bool | la caja se ajusta al texto | `AutoAncho` (`AutoAlto` en etiquetas) |
| ángulo | 0..315 en pasos de 45º | rotación de textos y campos | `Angulo` |
| mostrar_moneda | bool | añade la abreviatura de moneda tras importes | `MostrarMoneda` |
| tipo_figura | enum | rectángulo, rectángulo redondeado, círculo, línea horizontal, línea vertical | `TipoFigura` |
| relleno | color / transparente | relleno de la figura | `RellenoTipo`, `RellenoColor` |
| borde | color, grosor 1..10, sin borde | borde de la figura | `BordeColor`, `BordeGrosor` |
| imagen | fichero BMP | imagen incrustada | — |
| tipo_código | EAN13 / Code39 / Óptimo | simbología del código de barras | `TipoCodigo` |
| transparente, color de fondo | — | fondo de objetos en etiquetas | `Transparente`, `Color` |

**Reglas de negocio**
1. Texto fijo: siempre imprime el mismo texto; admite fuente, tamaño, color, negrita, cursiva, subrayado (el tachado no tiene efecto). El estilo se aplica a todo el objeto, nunca a una parte.
2. Figuras: rectángulo, rectángulo redondeado, círculo, línea horizontal, línea vertical; color de relleno, relleno transparente, color de borde, sin borde, grosor de borde de 1 a 10 puntos (al pasar de 10 vuelve a 1; por omisión 1).
3. Imágenes: solo BMP. Se pueden restaurar proporciones o tamaño original. Una imagen siempre pertenece al encabezado o al pie, aunque se coloque a la altura del contenido. No se puede aclarar una imagen desde el editor.
4. Campos: como un texto pero con contenido dependiente del documento. Los campos de línea (marcados con «ángulos dobles») solo pueden estar en la banda de Contenido; los de cabecera/totales («ángulos simples») solo en encabezado o pie.
5. Campos monetarios pueden mostrar u ocultar la abreviatura de moneda.
6. Campos que pueden imprimirse como código de barras: Código artículo y Código cliente (y en etiquetas, el campo Código de barras). Se elige EAN-13, Code-39 u Óptimo (el más estrecho de los dos para cada código). Ver doc 16.
7. El código de barras nunca imprime el número legible debajo; para mostrarlo se añade el campo de código bajo él.
8. Rotación en saltos de 45º (desde la v5.3.0). Un texto rotado no puede tener «ancho ajustado al texto».
9. Con «ancho ajustado al texto» activo no se puede redimensionar la caja a mano; sin él, el texto que no cabe se recorta.
10. La alineación sirve para decidir hacia dónde crece un campo de longitud variable.
11. Orden Z: los objetos se apilan; se puede enviar al fondo o traer al frente. Marca de agua = texto pálido enviado al fondo.
12. Solo se muestran los botones de propiedades comunes a todos los objetos seleccionados.
13. Se pueden eliminar de golpe todos los objetos que no sean campos (para papel preimpreso).
14. No hay copiar/cortar/pegar: solo duplicar, que coloca la copia junto al original.

**Flujos**
- Insertar: pulsar el botón del tipo → modo INSERCIÓN → clic en el papel → (texto: pedir texto; imagen: pedir BMP; campo: lista de campos disponibles, con colores para usados/no usados) → objeto creado.
- Seleccionar: clic; `Mayús`+clic para varios; recuadro de selección arrastrando sobre zona vacía; «Seleccionar de lista» agrupada por tipos.
- Mover arrastrando o con flechas; redimensionar con los 8 tiradores (en multiselección hay 4 puntos grises no redimensionables y se mueven todos juntos).
- Posición y tamaño numéricos (mm en modo Windows, caracteres en modo texto).
- Alinear bordes (izq/der/arriba/abajo/centros) respecto al rectángulo que engloba la selección (≥2 objetos); equidistar horizontal/vertical (≥3 objetos); reescalar respecto a uno de ellos (p. ej. todos tan anchos como el mayor).

**Atajos y UI**: Borrar `Supr`; Duplicar `Ctrl D`; Posición numérica `Ctrl P`; Tamaño numérico `Ctrl R`; Texto a mostrar `Ctrl T` o doble clic; Color `Ctrl C`; Fuente `Ctrl F`; Tamaño ±1 `Ctrl >` / `Ctrl <`; Negrita `Ctrl N`; Cursiva `Ctrl I`; Subrayado `Ctrl S`; Zoom 100% y ±25%; Redibujar `Ctrl W`. Tooltip con tipo y nombre del objeto. Barra de botones en paneles movibles: Formato, Editar, Zoom, Objetos, Propiedades.

**Mejoras para Factora**
- No construir un editor WYSIWYG en la fase 2: plantillas Typst con parámetros expuestos (logo, colores, fuente, textos legales, posición de bloques, columnas visibles) editables desde un formulario; edición avanzada del `.typ` para usuarios expertos.
- Imágenes PNG/JPG/SVG. Textos con estilo parcial (negrita en parte del texto). Rotación libre.
- Código de barras y QR generados como vectoriales.
- Más adelante, si hace falta, un editor visual que genere Typst.

**Dudas abiertas**
- Correspondencia exacta de los códigos `Tipo` 1, 4 y 5 (imagen/figura/campo de etiqueta). Verificar en la demo creando un objeto de cada tipo.
- Lista completa de campos disponibles por tipo de documento (la ayuda no la publica; capturarla del diálogo «Campo de datos» en la demo).

---

## Modo Windows y modo texto (papel e impresora)

**Propósito.** Elegir entre impresión gráfica mediante el controlador del sistema (fuentes, imágenes, colores) o impresión directa de caracteres a un puerto (rápida, para matriciales e impresoras de tiques).

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| modo | Windows / texto | modo del formato | `Texto` |
| impresora, calidad, origen papel, color | — | solo modo Windows | `Impresora`, `Calidad`, `Origen`, `Color` |
| papel, ancho, alto, orientación, márgenes (mm) | — | modo Windows; «tamaño definido por el usuario» habilita ancho/alto | `Papel`, `PapelAncho`, `PapelAlto` |
| copias | entero | copias por omisión | `NumCopias` |
| puerto | LPT/COM | solo modo texto | — |
| comandos de impresora | tabla | secuencias para negrita inicio/fin, comprimida, extendida, salto de página, etc. | — |
| ancho/alto en caracteres, márgenes en caracteres | — | solo modo texto | — |
| papel_de_rollo | bool | modo texto; inhabilita el alto | — |
| fin_de_página | salto de página / N líneas en blanco | acción al terminar | — |
| filas, columnas, preguntar inicio | — | solo etiquetas/recibos | `NumFilas`, `NumColumnas`, `Separación` |

**Reglas de negocio**
1. En modo Windows se puede usar cualquier fuente instalada, imágenes, figuras, colores y rotación.
2. En modo texto solo existe la fuente de la impresora en tamaños normal, comprimido y extendido; no hay figuras, imágenes ni textos rotados (esos botones se desactivan). Posiciones y tamaños en caracteres.
3. Modo texto escribe directamente al puerto (paralelo o serie) y necesita la tabla de comandos de la impresora; hay botones para rellenarla con valores estándar «Matricial/TPV» (ESC/POS) o «Chorro de tinta/Láser».
4. Los comandos se escriben como suma de códigos y caracteres (p. ej. código 27 + letra + número).
5. Papel de rollo: el alto no aplica; el tique ocupa lo que necesite.
6. Al final de página se envía o el comando de salto de página o N líneas en blanco (útil para que el tique supere la cuchilla). Corte automático = poner en «salto de página» la secuencia de avance + corte.
7. Hay un botón para imprimir una trama de referencia que ayuda a medir el papel en caracteres.
8. El nº de copias del formato es el valor por omisión del campo Copias del editor; el botón Imprimir de la barra de herramientas siempre imprime una sola copia.
9. Orientación apaisada: el papel se introduce igualmente en vertical.
10. Papel continuo: en modo Windows el salto lo marca el alto del papel del formato; en modo texto hay que fijar el nº de líneas por página y preferir «líneas en blanco» al salto de página.
11. La apertura del cajón portamonedas no se configura en el formato sino en la configuración del programa (doc 12).
12. Un formato en modo texto no puede enviarse por correo-e; requiere un formato electrónico correspondiente (doc 11).
13. Etiquetas: el tamaño de cada etiqueta se calcula de papel, márgenes, filas y columnas; el hueco entre etiquetas no se considera (forma parte de la etiqueta). Opción «preguntar fila y columna de inicio» antes de imprimir (salvo 1×1). Copias = número de hojas completas, no de etiquetas (se recomienda 1).

**Flujos**: Editor → Configurar papel e impresora (`Ctrl O`) → pestañas Impresora, Papel y (etiquetas/recibos) Filas y columnas → Aceptar.

**Atajos y UI**: el mismo editor sirve para ambos modos; solo cambian los botones habilitados.

**Mejoras para Factora**
- Salida principal: PDF vía Typst e impresión con el diálogo del sistema (Windows y Linux/CUPS).
- Impresoras de tiques: driver ESC/POS propio (USB/serie/red TCP 9100) con plantilla de tique en texto plano o raster; corte, avance, apertura de cajón como acciones nombradas, no como cadenas de códigos.
- Plantillas de etiquetas con presets de hojas comerciales (filas, columnas, márgenes, separaciones horizontal y vertical) y selección de etiqueta de inicio.

**Dudas abiertas**
- Lista exacta de comandos de la tabla del modo texto (filas de la tabla) y valores que rellenan los botones estándar.
- Si `Separación` en `[Etiquetas]` es realmente el espacio entre etiquetas pese a lo que dice la ayuda.

---

## Original, copia y duplicado

**Propósito.** Distinguir los ejemplares de un documento de venta conforme al Reglamento de facturación.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| tipo_ejemplar | original / copia / duplicado | calculado al imprimir | campo de formato `COPDUP` |
| texto_copia, texto_duplicado | texto | textos configurables | Configurar → Funcionamiento (empresa) |

**Reglas de negocio**
1. Desde el editor, con N copias, el primer ejemplar es original y los demás copias.
2. «Reimprimir documentos» genera por omisión copias; con 1 copia se elige original/copia/duplicado; con 2+ copias se elige «original y copias» o «duplicados». Nº de copias por omisión 1, independientemente del formato.
3. El botón Imprimir de la barra de herramientas imprime 1 ejemplar, por omisión duplicado; su menú permite original, copia o duplicado.
4. El campo COPIA/DUPLICADO queda en blanco en el original. Si el formato no lo incluye, no hay diferencia visible.
5. En el envío por correo-e el campo nunca se imprime (se considera original).

**Flujos**: ver doc de facturación (Reimprimir) y barra de herramientas.

**Mejoras para Factora**: registrar en la base de datos cada impresión/envío (ejemplar, fecha, usuario) para trazabilidad Veri\*factu.

**Dudas abiertas**: qué ejemplar se considera al «Imprimir» desde el editor una factura ya existente que se modifica.

---

## Capacidades a conservar en las plantillas Typst

1. Una plantilla por tipo de documento (factura, albarán, presupuesto, tique, pedido, factura rectificativa), con opción de compartir plantilla y título automático según tipo.
2. Plantilla distinta para impresión y para PDF/correo-e (correspondencia de formatos, doc 11).
3. Cabecera y pie repetidos en cada página; tabla de líneas paginada; espaciado de filas configurable.
4. Campos multilínea: desglose de bases/IVA/RE por tipo, vencimientos.
5. Logotipo, textos fijos, recuadros, líneas, colores, marca de agua, texto vertical (Registro Mercantil).
6. Importes con o sin símbolo de moneda; importe en letra (castellano, catalán, euskera, gallego).
7. Códigos de barras EAN-13/Code39/óptimo y QR Veri\*factu.
8. Marca de ejemplar (COPIA/DUPLICADO), vacía en original y en correo-e.
9. Modo «papel preimpreso»: ocultar todo excepto los datos y posicionar en mm absolutos.
10. Tamaños de papel A4, A5 (apaisado para tiques en hoja), personalizados; márgenes; nº de copias por omisión.
11. Etiquetas: rejilla filas×columnas, etiqueta de inicio, copias por etiqueta.
12. Recibos (plantilla propia) y tique en texto/ESC/POS para impresora de 40+ columnas.
13. Plantillas por empresa, incluidas en la copia de seguridad.

## Variables que deben exponer las plantillas de documento

Prefijos observados en los formatos originales: `E>` empresa, `F>` cabecera del documento, `C>` cliente, `P>`/`D>` proveedor, sin prefijo = línea; sufijos `_DOC` totales, `_PLAZ` vencimientos.

**Empresa (`empresa.*`)**: nombre, dirección, ciudad (CP + población), CIF, teléfono/correo/web (si se añaden), IBAN/BIC de la empresa, texto legal / Registro Mercantil, logo. Origen: `Empresa._bf` NOMBRE, DIRECCION, CIUDAD, CIF, CCC, BIC.

**Documento (`doc.*`)**: tipo y título (FACTURA/ALBARÁN/PRESUPUESTO/TIQUE/PEDIDO/RECTIFICATIVA), serie, número (NUMERO), fecha (FECHA), fecha de operación (FECHAOPERA), forma de pago (FORMAPAGO), días de pago (DIASPAGO), agente/vendedor (AGENTE; «le atendió» en tiques), descuento general % (DESCUENTO), IVA incluido (IVAINCL), exento (EXENTO), domiciliación (DOMICILIA), IBAN/CCC (CCC), BIC (BIC), factura rectificada (RECTIFICA), estado Veri\*factu (VF_ESTADO), pendiente (PENDIENTE), ejemplar (COPDUP), página actual y total, observaciones.

**Titular (`cliente.*` / `proveedor.*`)**: código (C>CODIGO / P>CODIGO, imprimible como código de barras), nombre fiscal (NOMBREF), dirección fiscal (DIRECCIONF), ciudad fiscal (CIUDADF), CIF, nombre comercial, contacto, teléfono, correo-e, campos libres (LIBRE1..3).

**Líneas (`lineas[]`)**: código (CODIGO, imprimible como código de barras), concepto/descripción (CONCEPTO), cantidad (CANTIDAD), precio unitario (PRECIO), descuento % (DESCUENTO), % IVA (IVA), importe (IMPORTE calculado), es comentario (COMENTARIO), talla, color (doc 14), lote, caducidad (doc 15), referencia de albarán/cabecera de agrupación al facturar. Origen: `Conteni._bf`.

**Totales (`totales.*`)**: desglose por tipo (lista de {base, %IVA, cuota IVA, %RE, cuota RE}) — BASE_DOC, %IVA_DOC, IVA_DOC, %RE_DOC, RE_DOC (de BASE1..5, IVA1..5, RE1..5); suma de bases; total documento (bases + IVA + RE) — TOTAL_DOC; % retención (RETENCION) y retenido (RETENIDO); total a pagar (total documento − retención); importe en letra; total en otra moneda (histórico pesetas; incluye siempre la retención).

**Vencimientos (`vencimientos[]`)**: fecha (FECH_PLAZ), concepto (CONC_PLAZ, con plantilla %1/%2 de doc 12), importe (IMPO_PLAZ). Origen: `Plazos._bf`.

**Veri\*factu**: QR de registro (QRREGISTRO), leyenda «VERI\*FACTU», huella/identificador.

**Recibos (`recibo.*`)**: nº de recibo (NRE), fecha de libramiento/emisión (EMI), lugar de libramiento, vencimiento (VTO), importe en cifra (IMP) y en letra (IML), concepto (CON), librado = cliente (CLI, dirección fiscal Z>DIRECCIONF, Z>CIUDADF), domicilio de pago (Y>DOMICILIA), cuenta en 4 partes (X>1..X>4: entidad, oficina, DC, cuenta) / IBAN, empresa emisora (EMP).

**Etiqueta de artículo (`etiqueta.*`)**: código (COD), descripción (DES), PVP según tarifa elegida (PVP), PVP en otra moneda (PVPO), código de barras (CB), talla, color, lote, caducidad, código de barras de lote+caducidad.

**Etiqueta de correspondencia (`etiqueta.*`)**: código (CODI), nombre (NOM), contacto (CON), dirección (DIR), ciudad/CP (CIU).

**Dudas abiertas (variables)**
- Qué representan los objetos `Campo=` vacíos (probablemente el título automático del tipo de documento, tamaño 26) — confirmar.
- Qué indica el prefijo `D>` en pedidos frente a `P>`.
- Si existe un campo de número de página (hay un texto «Pág.» en todos los formatos predefinidos).
