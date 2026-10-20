# 00 — Interfaz general

Especificación funcional de los elementos comunes a toda la aplicación: ventanas de
fichero, búsqueda, editores, diálogos, selectores con acceso rápido, barra de
herramientas, listados, menú Editar (operaciones masivas), menús Ventana/Ayuda/Extras
y el modelo multiempresa.

Fuentes: ayuda de FactuCont 5 (capítulos Introducción, Ficheros y editores,
Características de los listados, menú Editar, menú Ventana y Ayuda, menú Extras,
Apéndice A) y `re/esquema_tablas.txt`. Redacción propia (sala limpia).

Convenciones:
- "Fichero" = tabla/maestro o libro de documentos (Clientes, Ingresos…).
- "Registro" = fila. "Campo primario" = clave visible para el usuario.
- Nombres de tecla en castellano tal como los usa el original (Intro, Supr, Insert, RePág…).

---

## 1. Ventana principal y menús

**Propósito**
Contenedor de la aplicación: barra de título, barra de menús, barra de herramientas y un
área donde se abren las ventanas de fichero (interfaz MDI).

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| título de ventana | texto | nombre del programa + código y nombre de la empresa activa | — |
| menús | — | Ficheros, Editar, Contabilidad, Operaciones, Listados, Estadística, Bancos, Correo-e, Otros, Extras, Ventana, Ayuda | índice de la ayuda |
| estado de paneles de la barra | preferencia | visible/oculto, etiquetas, fondo | configuración local |

**Reglas de negocio**
1. Al arrancar, tras la pantalla de bienvenida, se abre siempre la ventana del fichero de Empresas.
2. Mientras no haya empresa activa, solo están disponibles: Empresas, configuración general del programa, Seleccionar impresora, copias de seguridad, Ayuda y Salir. Las opciones que actúan sobre "la empresa actual" (p. ej. Ficheros › Optimizar) están deshabilitadas.
3. Con empresa activa, la barra de título muestra su código y nombre.
4. El menú Correo-e solo existe si el módulo de correo está instalado/activado.
5. Salir (Alt+F4) cierra solo la sesión local; en multipuesto no afecta a otros usuarios.
6. Cada ventana muestra una barra de estado inferior que enumera las teclas válidas para el control con el foco (y, en diálogos con importes, la moneda en uso).

**Flujos**
1. Arranque → Empresas → seleccionar empresa (ver 01) → se abren automáticamente las ventanas marcadas como "siempre visibles".
2. Abrir un fichero: menú Ficheros o botón del panel de ficheros de la barra de herramientas.

**Atajos y comportamiento de UI**
- F10 o Alt (pulsar y soltar): activar barra de menús. Alt+letra subrayada: abrir menú (Alt+F Ficheros, Alt+E Editar, Alt+C Contabilidad…). Dentro de un menú, la letra sola.
- Ctrl+F4: cerrar ventana de fichero activa. Alt+F4: salir.
- F1: ayuda contextual en cualquier ventana.

**Mejoras para Factora**
- Pestañas o paneles acoplables en vez de MDI clásico; paleta de comandos (Ctrl+K) que indexe todas las opciones de menú.
- Barra de estado con atajos generada automáticamente desde el registro de comandos.

**Dudas abiertas**
- Lista exacta de opciones habilitadas sin empresa activa (comprobar en la demo).

---

## 2. Ventanas de fichero (patrón lista + editor)

**Propósito**
Patrón único para todos los ficheros: una rejilla con todos los registros, dos campos de
búsqueda/orden, una barra de botones con las operaciones y un editor modal asociado.
Es el componente reutilizable central de Factora.

**Datos** (preferencias persistidas por ventana y por usuario/equipo)

| campo | tipo | descripción | origen |
|---|---|---|---|
| campo de orden activo | enum (2 valores) | cuál de los dos campos de cabecera tiene el foco/orden | — |
| orden de columnas | lista | posición de cada columna tras arrastrar cabeceras | — |
| ancho de columnas | lista de enteros | ancho por columna | — |
| paneles de la barra de botones | lista | posición, tamaño, visibilidad de los 4 paneles | — |
| mostrar etiquetas | booleano | rótulos de los botones | — |
| siempre visible | booleano | la ventana no se cierra (se minimiza) y se reabre al seleccionar empresa | config. Estética |

**Reglas de negocio**
1. La rejilla muestra todos los registros del fichero, uno por fila; cada campo es una columna.
2. Existe siempre exactamente un **registro seleccionado** (resaltado). Modificar y Borrar actúan sobre él.
3. Cada fichero expone exactamente **dos campos de orden/búsqueda** fijos (no configurables). Uno de ellos es siempre el campo primario. Ej.: Empresas → Código y Nombre; Clientes → Código y Nombre (postal).
4. El orden de la rejilla lo determina el campo de cabecera que tiene el foco; cambiar de campo (Tab o clic) reordena la vista sin alterar el almacenamiento y **sin cambiar el registro seleccionado**. La cabecera de la columna de orden se resalta.
5. **Búsqueda incremental**: al teclear en el campo de orden activo, la selección salta al primer registro cuyo valor empieza por lo tecleado (comparación por prefijo según el orden de ese campo).
6. Operaciones: Insertar, Modificar, Borrar, Buscar, Seleccionar.
   1. Insertar abre el editor vacío (con el campo primario propuesto, ver §4). Tras aceptar, el nuevo registro pasa a ser el seleccionado.
   2. Modificar solo está disponible si hay registros. Abre el editor con el registro seleccionado. Cancelar deja el registro intacto.
   3. Borrar solo está disponible si hay registros. Abre el editor en **modo borrado** mostrando el registro para confirmar. El borrado es irreversible y afecta a un solo registro.
   4. Buscar abre la ventana Buscar (§3).
   5. Seleccionar: en Empresas significa "abrir la empresa"; en el resto solo está habilitado cuando la ventana se ha abierto desde un selector de acceso rápido (§6) y devuelve el registro al campo que lo pidió.
7. Si el fichero está vacío, Intro equivale a Insertar. Si no, Intro equivale a Modificar, salvo que Seleccionar esté habilitado, en cuyo caso Intro/doble clic = Seleccionar.
8. Menú contextual de la rejilla (clic derecho o Editar › "Menú emergente de <fichero>"): contiene siempre Siempre visible, Cuenta registros (muestra el nº de registros del fichero), Insertar, Modificar, Borrar, Buscar, Seleccionar, más opciones propias de cada fichero (Listado, Estadística, Enviar correo-e…).
9. Cortar/Copiar/Pegar trabajan con **registros completos**:
   1. Copiar (Ctrl+C) envía el registro al portapapeles del sistema (también como texto legible pegable en otras aplicaciones).
   2. Cortar (Ctrl+X) = copiar + abrir el editor en modo borrado para confirmar.
   3. Pegar (Ctrl+V) inserta un registro nuevo con los mismos datos, salvo número y fecha en documentos (se proponen nuevos). Para maestros, el campo primario se renumera (ver dudas).
10. **Arrastrar y soltar**: un registro puede soltarse sobre botones de la barra de herramientas (Listados, Imprimir, Correo-e, Convertir, Gráfica) o de la propia barra de la ventana; la acción se ejecuta preconfigurada para ese registro (p. ej. Convertir con el albarán ya incluido en la selección). El cursor indica si el destino admite el registro.
11. Sugerencias emergentes en la rejilla: texto completo de una celda truncada; importe convertido a la otra moneda (euros/pesetas). Ambas desactivables en configuración.
12. Una ventana "siempre visible" no puede cerrarse (el botón cerrar la minimiza) hasta desactivar la opción.
13. En multipuesto, Ctrl+A refresca el contenido desde el servidor (el navegador tiene un 5.º botón "refrescar").

**Flujos**
1. Consultar: abrir fichero → teclear inicio del código o nombre → Intro → ver en editor → Esc.
2. Alta rápida: Insert → rellenar → Intro (Aceptar).
3. Duplicar: seleccionar → Ctrl+C → Ctrl+V → ajustar → Aceptar.
4. Baja: seleccionar → Supr → revisar en editor → Aceptar.

**Atajos y comportamiento de UI**

| tecla | efecto |
|---|---|
| ↑ / ↓ | registro anterior / siguiente |
| Inicio / Fin | primer / último registro |
| RePág / AvPág | página anterior / siguiente |
| Tab | alternar campo de orden/búsqueda |
| Insert | Insertar (Intro si vacío) |
| Intro / doble clic | Modificar (o Seleccionar si está habilitado) |
| Supr | Borrar |
| Ctrl+X / Ctrl+C / Ctrl+V | cortar / copiar / pegar registro |
| Ctrl+A | refrescar (solo multipuesto) |
| Ctrl+F4 | cerrar ventana |

- Navegador de 4 botones (primero, anterior, siguiente, último) + refrescar en red.
- Columnas reordenables y redimensionables con el ratón; se recuerdan por fichero.
- Barra de botones con 4 paneles arrastrables; menú contextual para ocultarlos, ocultar etiquetas y marcar siempre visible.

**Mejoras para Factora**
- Rejilla virtualizada (TanStack Table) que permita ordenar por **cualquier** columna, no solo dos; mantener los dos campos de búsqueda rápida como atajo.
- Búsqueda incremental insensible a mayúsculas y acentos; búsqueda por "contiene" opcional.
- Borrado lógico + papelera / deshacer para maestros; para documentos emitidos, prohibir borrado y forzar rectificativa (Veri\*factu).
- Copiar como JSON/TSV estructurado; pegar varios registros.
- Contador de registros siempre visible en la barra de estado.

**Dudas abiertas**
- Al pegar un maestro (cliente, artículo), ¿se propone nuevo código o se exige teclearlo? En Artículos no hay autonumeración.
- Formato de texto exacto que deja Copiar en el portapapeles (separador, cabeceras).
- ¿La búsqueda incremental distingue mayúsculas/acentos?

---

## 3. Ventana Buscar (búsqueda por condición)

**Propósito**
Buscar registros cuyo contenido coincide con un texto en uno o varios campos, con
comodines y refinamiento sucesivo.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| Campos en los que se busca | lista multiselección | campos del fichero donde buscar | — |
| Texto | texto | condición | — |
| Usar comodines | booleano | habilita `*` y `?` | — |
| Buscar en resultados | booleano | restringe a los resultados anteriores | — |
| resultados | lista de registros | coincidencias | — |

**Reglas de negocio**
1. Se puede elegir uno o varios campos (Ctrl+clic individual, Mayús+clic rango).
2. Con comodines: `*` = cualquier secuencia (incluida vacía); `?` = exactamente un carácter. Ej.: `Al?` encuentra "Ala" pero no "Al".
3. Números: se buscan sin separador de miles. Fechas: formato completo `dd/mm/aaaa`.
4. "Buscar en resultados" está deshabilitado al abrir la ventana y se habilita solo cuando la última búsqueda devolvió al menos un registro; con ella marcada, la nueva búsqueda (con otro texto y otros campos) se aplica solo sobre esos resultados (AND sucesivo).
5. La búsqueda recorre todo el fichero mostrando resultados a medida que aparecen; puede interrumpirse con Detener.
6. Doble clic en un resultado abre el editor del registro (Esc para solo consultar).

**Flujos**
1. Buscar → marcar campos → teclear texto → Buscar → (opcional) marcar Buscar en resultados → nueva condición → Buscar → doble clic en resultado.

**Atajos y comportamiento de UI**
- Intro = Buscar (botón por omisión); Esc = cerrar; F1 = ayuda.

**Mejoras para Factora**
- Búsqueda de texto completo (SQLite FTS5) sobre todos los campos de texto, con resaltado.
- Filtros guardados y operadores por tipo (rango de fechas/importes, mayor que…).
- Resultados como vista filtrada de la propia rejilla en vez de ventana aparte.

**Dudas abiertas**
- Sin comodines, ¿la coincidencia es exacta, por prefijo o "contiene"? ¿Insensible a mayúsculas?
- Con comodines, ¿el patrón debe cubrir el campo entero (anclado) o basta coincidencia parcial?

---

## 4. Editores y campo primario

**Propósito**
Ventana modal para insertar, modificar, consultar o confirmar el borrado de un registro.
Todos comparten mecánica de teclado y la regla del campo primario.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| modo | enum Insertar/Modificar/Borrar | indicado con un símbolo en la barra de título | — |
| campo primario | según fichero | clave única visible; primer campo del editor | p. ej. `CODIGO`, `NUMERO` |

**Reglas de negocio**
1. Aceptar (Intro, botón por omisión) valida y guarda; Cancelar (Esc) descarta cambios o aborta la inserción.
2. Opción configurable: pedir confirmación al cancelar con Esc.
3. El campo primario es único en el fichero (o dentro de la serie, en documentos) y es siempre el primero del editor y de la rejilla.
4. **Salto por campo primario**: si en modo Insertar o Modificar el usuario teclea en el campo primario un valor que **ya existe** en otro registro, se cancela la edición en curso y se abre ese otro registro en modo Modificar. Si el valor no existe, en Modificar es un simple cambio de clave.
5. **Autonumeración al insertar** (todos los ficheros salvo Artículos, Bienes de inversión y Bancos):
   1. Se toma el **mayor** valor del campo primario según orden alfanumérico (no el último insertado). En ficheros con series, la búsqueda se limita a la serie activa.
   2. Se incrementa el bloque final de dígitos de derecha a izquierda con acarreo, deteniéndose en el primer carácter no numérico o en el inicio. Ej.: `F0345`→`F0346`, `F1999`→`F2000`.
   3. Si el acarreo desborda (todos los dígitos son 9, p. ej. `F9999`), no se propone valor: el campo queda en blanco.
   4. El orden es alfanumérico: `0010, 0105, 015, 100, 90` → el siguiente a `90` es `91`.
   5. Fichero vacío: campo numérico → `1` rellenado con ceros a todo el ancho (Clientes: `000001`); documentos → `AA00001` donde `AA` son las dos últimas cifras del año actual.
   6. Campos primarios numéricos (clientes, proveedores, agentes) admiten teclear sin ceros a la izquierda: `5` ⇒ `000005`.
6. **Cambio de año**: no existe cierre. El usuario teclea manualmente el primer número del año nuevo (p. ej. `2600001`); al ser mayor alfanuméricamente, la autonumeración continúa desde él.
7. Opción configurable: al abrir un editor de documentos el foco va al primer campo o al primer campo no rellenado automáticamente.
8. Los editores son diálogos modales: bloquean el resto de la aplicación hasta cerrarse.

**Flujos**
1. Insertar documento: Insert → número propuesto → Tab → campos → Intro.
2. Saltar a otro registro sin salir: en el campo primario teclear un código existente → Tab → se carga ese registro.

**Atajos y comportamiento de UI**
- Tab / Mayús+Tab: siguiente / anterior campo. Intro: Aceptar. Esc: Cancelar. F1: Ayuda.
- Alt+letra subrayada: saltar al campo de esa etiqueta (en casillas, además conmuta).
- Ctrl+Tab: siguiente pestaña en editores con pestañas.
- Espacio/Intro sobre un botón con foco lo acciona; el botón con foco pasa a ser el botón por omisión.

**Mejoras para Factora**
- Numeración por serie y ejercicio explícitos (prefijo de serie + año + contador) en vez de deducirla del máximo alfanumérico; evita saltos y huecos (requisito Veri\*factu).
- Ordenación "natural" (numérica) para códigos.
- El salto por campo primario debe pedir confirmación si hay cambios sin guardar.
- Validación en línea con mensajes junto al campo.

**Dudas abiertas**
- ¿Cómo se guarda la serie en `NUMERO` (C10)? ¿Prefijo dentro del número o ficheros separados por serie? Crítico para el importador.
- Ancho exacto del número inicial de documentos (`AA00001`, 7 caracteres) frente a los 10 de `NUMERO`.

---

## 5. Ventanas de diálogo

**Propósito**
Cualquier ventana distinta de las de fichero (editores, parámetros de listados, opciones).

**Reglas de negocio**
1. Son modales.
2. Todas tienen: barra de estado con teclas válidas (y moneda si procede), botón por omisión (Aceptar o equivalente, p. ej. Visualizar) accionable con Intro, Cancelar/Cerrar con Esc, Ayuda con F1.
3. Solo puede haber un botón por omisión por diálogo.

**Mejoras para Factora**
- Diálogos de parámetros no modales (paneles laterales) cuando no comprometan la integridad.

---

## 6. Iconos de acceso rápido (selectores)

**Propósito**
Botón acoplado a un campo que abre el fichero relacionado (o un calendario/calculadora)
para elegir un valor sin escribirlo.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| fichero destino | referencia | Clientes, Proveedores, Artículos, Agentes… | — |
| campos volcados | lista | campos que se rellenan al seleccionar (p. ej. nombre, dirección, NIF del cliente) | — |

**Reglas de negocio**
1. Ctrl+Intro (o clic en el icono) abre la ventana del fichero destino con Seleccionar habilitado.
2. En esa ventana el usuario puede además insertar, modificar, borrar o buscar (p. ej. dar de alta un cliente sin abandonar la factura).
3. Intro, doble clic o botón Selección devuelve el registro y rellena el/los campos asociados.
4. Si se teclea un código existente y se sale con Tab, el código se sustituye por el valor descriptivo (p. ej. código de cliente → nombre).
5. Autocompletado: al teclear, si el texto identifica un único registro se ofrece una sugerencia; Alt+Intro la acepta.
6. Alt+Intro sin sugerencia vuelca el **registro actualmente seleccionado** en el fichero destino.
7. Códigos numéricos no requieren ceros a la izquierda.
8. La barra de estado indica si el campo admite Ctrl+Intro, Alt+Intro o ambos.
9. La sugerencia de autocompletado puede desactivarse en configuración.

**Calendario** (campos de fecha)
1. Entrada abreviada: `d` ⇒ día del mes y año actuales; `d/m` ⇒ año actual; `d/m/a` completa.
2. Separadores admitidos: `/`, `.`, `-`.

| tecla | en el campo | en el calendario |
|---|---|---|
| H | hoy | hoy |
| ↑ / ↓ | día siguiente / anterior | semana anterior / siguiente |
| Ctrl+↑ / Ctrl+↓ | mes siguiente / anterior | — |
| ← / → | — | día anterior / siguiente |
| RePág / AvPág | — | mes anterior / siguiente |
| Ctrl+RePág / Ctrl+AvPág | — | año anterior / siguiente |
| Inicio / Fin | — | inicio / fin de semana |
| Ctrl+Inicio / Ctrl+Fin | primer / último día del mes | — |
| Ctrl+Mayús+Inicio / Fin | primer / último día del año | — |
| Ctrl+Intro | abrir calendario | — |
| Intro | — | volcar fecha al campo |

**Calculadora** (campos numéricos)
1. Los campos numéricos solo aceptan dígitos y separador decimal; punto y coma se aceptan ambos como decimal.
2. Operaciones + − × ÷, paréntesis anidados, memoria.

| tecla | efecto |
|---|---|
| + - * / | operaciones |
| , . | separador decimal |
| = / Intro | resultado (cierra paréntesis pendientes) |
| Ctrl+Intro | resultado y volcar al campo, cerrando |
| C | borrar número en pantalla |
| Inicio | borrar todo (AC) |
| Retroceso | borrar último dígito |
| S | cambiar signo |
| E | introducir 166,386 (cambio peseta/euro) |
| I / R | guardar en memoria / recuperar |
| Ctrl+(+) / Ctrl+(−) teclado numérico | M+ / M− |
| Esc | cerrar sin volcar |

**Mejoras para Factora**
- Combobox con búsqueda difusa y lista desplegable de resultados (código, nombre, NIF) en lugar de ventana completa; mantener Ctrl+Intro para abrir la ficha completa y "+ Nuevo" inline.
- Evaluar expresiones aritméticas directamente en cualquier campo numérico (`=12*3,5`). Suprimir la tecla E (pesetas).
- Fechas: aceptar también `+3`, `-1` (días relativos).

**Dudas abiertas**
- En la búsqueda por nombre del autocompletado, ¿prefijo o subcadena?

---

## 7. Barra de herramientas

**Propósito**
Acceso con ratón a las acciones más frecuentes y a todos los ficheros.

**Reglas de negocio**
1. Dos paneles: **acciones** y **ficheros** (acceso directo a todas las ventanas de fichero excepto Bancos). Ocultables, igual que el dibujo de fondo y las etiquetas.
2. Los botones de acción actúan según la ventana de fichero activa:
   1. **Listados**: abre el listado propio del fichero (Ingresos → Listado de documentos; Bienes → Libro de bienes de inversión; Agentes → Liquidación de agentes; Artículos/Clientes → sus listados).
   2. **Imprimir**: solo en Ingresos, Albaranes, Presupuestos, Ventas en mostrador y Pedidos. Imprime **una** copia del documento seleccionado ignorando el nº de copias del formato. Por defecto como **duplicado**; un desplegable permite elegir original, copia o duplicado.
   3. **Correo-e**: abre el editor de mensaje.
   4. **Convertir**: en ficheros convertibles, abre la opción de facturación/conversión que corresponda.
   5. **Gráfica**: Artículos → estadística de artículos; Clientes → estadística de clientes; Ingresos y Gastos → estadística de beneficio. Deshabilitado en el resto.
   6. **Configurar**: solo en ficheros imprimibles; abre el Editor de formatos. Su desplegable permite cambiar formato o impresora sin entrar en el editor.
   7. **FACe**: exporta un borrador de factura electrónica para Administraciones Públicas.
   8. **Repetir** (F3): repite la última opción de menú con diálogo (ver §9).
3. Admiten soltar registros: Listados, Imprimir, Correo-e, Convertir, Gráfica.

**Mejoras para Factora**
- Barra contextual que solo muestra acciones válidas; FACe/Facturae como exportación real (fase posterior).

---

## 8. Listados: visualizar, imprimir, publicar

**Propósito**
Todo informe se puede ver en pantalla, imprimir o exportar a HTML (guardar o enviar por
correo), con aspecto idéntico en todos los destinos.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| Líneas resaltadas | booleano | filas alternas blanco/gris (papel pautado); valor por defecto en configuración | — |
| moneda | enum EUR/PTA | moneda de los importes del listado | — |
| impresora de listados | texto | impresora global para listados (persistida) | Seleccionar impresora |
| origen del papel | enum | bandeja | Seleccionar impresora |
| calidad | enum | por defecto media | Seleccionar impresora |
| color | booleano | color o B/N | Seleccionar impresora |
| margen extra inferior | mm | se suma a los 10 mm por defecto | config. Estética |
| acción por defecto de Publicar | enum guardar/enviar | | config. Correo-e |

**Reglas de negocio**
1. Todo diálogo de listado tiene tres botones: Imprimir, Visualizar (por omisión) y Publicar.
2. Los listados se generan siempre en **A4** con **1 cm** de margen en los cuatro lados; el usuario no puede cambiar tamaño ni diseño (a diferencia de los documentos, que usan formatos editables).
3. El margen inferior puede ampliarse con un valor de configuración (impresoras que no llegan al borde).
4. F5 o clic en la barra de estado alterna la moneda del listado (euros/pesetas) cuando contiene importes.
5. **Seleccionar impresora** (menú Ficheros) fija la impresora **solo para listados**; los documentos (facturas, modelos…) usan la impresora indicada en su formato. La selección se recuerda entre sesiones. Cambiarla desde el visualizador también la cambia de forma permanente.
6. **Visualizador**: navegar páginas; imprimir todas, la actual o un rango; zoom.
7. **Publicar** genera HTML: guardar en un fichero `.htm` o enviar por correo como cuerpo del mensaje (no adjunto). Un desplegable ofrece ambas; la opción por defecto (en negrita) es configurable.
8. El correo no se envía al momento: queda en la bandeja de salida del gestor de correo interno.
9. Enviar a fax = elegir la impresora de fax del sistema en Seleccionar impresora.

**Flujos**
1. Menú Listados › X → fijar filtros (fechas…) → Intro (Visualizar) → revisar → Ctrl+I → Todas las páginas.
2. Publicar → guardar `.htm` o enviar.

**Atajos y comportamiento de UI** (visualizador)

| tecla | efecto |
|---|---|
| Esc | cerrar |
| RePág / AvPág | pantalla anterior / siguiente |
| Inicio / Fin | primera / última página |
| Ctrl+P | ir a página |
| Ctrl+1 | zoom 100 % |
| Ctrl+A | ajustar al ancho (por defecto) |
| Ctrl+I | menú imprimir (todas, esta, rango, seleccionar impresora) |
| Ctrl++ / Ctrl+− | zoom ±25 % |
| F5 (en el diálogo) | alternar moneda |

**Mejoras para Factora**
- Generación con Typst → PDF; vista previa = PDF; exportar también a CSV/XLSX además de HTML.
- Eliminar pesetas (solo euros); el importador convierte registros antiguos.
- Impresora por informe opcional; uso del diálogo de impresión del sistema.
- Envío por correo con PDF adjunto vía SMTP configurado.

**Dudas abiertas**
- Atajo exacto de Imprimir y Publicar en los diálogos de listados (¿Alt+letra?).

---

## 9. Menú Editar

**Propósito**
Portapapeles de registros, repetición de la última opción y operaciones masivas sobre
artículos, clientes y documentos.

### 9.1 Repetir la última opción (F3)

**Reglas de negocio**
1. F3 (o botón Repetir) vuelve a abrir el diálogo de la última opción de menú ejecutada.
2. Solo se repiten opciones que abren diálogo (listados, etiquetas…); nunca altas, modificaciones o borrados.
3. El texto de la entrada del menú Editar indica qué opción se repetirá.

### 9.2 Cortar, copiar y pegar
Ver §2, regla 9.

### 9.3 Modificación automática de precios

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| Porcentaje | decimal con signo | >0 subida, <0 bajada | — |
| Proveedor | Todos / Uno (selector) | filtro sobre `Articulo.PROVEEDOR` | `PROVEEDOR` |
| Familia | Todas / Una | filtro sobre `Articulo.FAMILIA` | `FAMILIA` |
| Tarifa | enum Compra / Venta 1 / Venta 2 / Venta 3 | precio afectado | `COMPRA`, `VENTA1..3` |
| Líneas resaltadas | booleano | para la simulación | — |

**Reglas de negocio**
1. Solo por porcentaje; no admite importe fijo.
2. Precio nuevo = precio actual × (1 + porcentaje/100).
3. Afecta a los artículos que cumplen a la vez el filtro de proveedor y el de familia.
4. Se afecta una tarifa por ejecución.
5. Simulación previa en pantalla o impresora (listado con precios antes/después) sin modificar datos; botón **Fijar** aplica los cambios.

**Flujos**: Editar › Modificación automática de precios → filtros → % → Visualizar (simular) → Fijar.

**Dudas abiertas**
- Redondeo aplicado (¿a los decimales del precio, como en márgenes?).
- Si se modifica el precio de compra de artículos con márgenes, ¿se recalculan sus precios de venta? Si se modifica una venta con margen, ¿se recalcula el margen o se borra?

### 9.4 Asignar comisiones a artículos

**Datos**: Comisión (%) → `Articulo.COMISION`; Proveedor (Todos/Uno); Familia (Todas/Una).

**Reglas de negocio**
1. Escribe la comisión indicada en todos los artículos que cumplan ambos filtros, sobrescribiendo la anterior.
2. Esta comisión solo se usa en la liquidación de agentes **por artículos**.

### 9.5 Asignar agentes a clientes por rutas

**Datos**: Ruta (texto o lista configurable) → filtro `Cliente.RUTA`; Agente (código, selector) → `Cliente.AGENTE`; casilla "Asignar la comisión del agente en cada cliente" → `Cliente.COMISION`.

**Reglas de negocio**
1. Asigna el agente a todos los clientes cuya ruta coincide.
2. Si la casilla está marcada, copia también `Agente.COMISION` en `Cliente.COMISION`; si no, la comisión del cliente no cambia.
3. La comisión del cliente puede diferir de la del agente (comisión específica por cliente).

**Dudas abiertas**: ¿La coincidencia de ruta es exacta o insensible a mayúsculas/espacios?

### 9.6 Poner las existencias a cero

**Reglas de negocio**
1. Pone `Articulo.STOCK = 0` en **todos** los artículos, sin filtros.
2. Irreversible; requiere confirmación explícita.
3. Uso típico: productos fabricados o servicios cuyas existencias solo decrecen.

**Dudas abiertas**: ¿Pone también a cero las existencias por talla/color y por lote? ¿Toca `STOCKMIN`?

### 9.7 Borrar un rango de documentos

**Datos**: Tipo de documento (Ingresos, Albaranes, Presupuestos, Ventas en mostrador, Gastos, Pedidos); Serie; Número inicial; Número final.

**Reglas de negocio**
1. Borra todos los documentos de la serie con número entre inicial y final, ambos inclusive (orden alfanumérico).
2. Revierte el efecto en existencias de cada documento borrado cuando proceda: borrar ventas (facturas, albaranes no facturados, tiques) incrementa stock; borrar gastos y pedidos recibidos lo decrementa; presupuestos y albaranes ya facturados no tocan stock.
3. Para eliminar un año entero sin reponer existencias se usa "Suprimir un ejercicio" (ver 01).

**Dudas abiertas**: ¿Borra también líneas (`Conteni`) y plazos (`Plazos`) asociados? Se supone que sí. ¿Pide confirmación con el recuento?

### 9.8 Menú emergente de <fichero>
1. Solo habilitado con alguna ventana de fichero abierta; su título incluye el nombre del fichero activo y contiene las mismas opciones que su menú contextual.
2. Accesible por teclado: Alt+E, E.

**Resolución en Factora** (`factora-core/src/edicion.rs`, `factora-app/src/edicion.rs`)
- Precios: por porcentaje **o importe fijo**; filtros por familia, proveedor y rango de códigos; el
  precio nuevo se redondea a los decimales del precio actual (mín. 2, máx. 5); si cambia la compra,
  las tarifas con margen la siguen; si cambia una tarifa con margen, se recalcula su margen. Simular
  no guarda; aplicar guarda todo en una transacción y falla entera si algún precio quedaría negativo.
- Rutas: se comparan sin distinguir mayúsculas ni espacios sobrantes. Cada agente tiene además sus
  rutas, y el diálogo propone el agente de la ruta elegida.
- Existencias a cero: no hay tabla de movimientos, así que se ajustan las **existencias iniciales**
  de cada artículo para que la existencia actual sea 0; los documentos posteriores vuelven a
  moverla. Admite los mismos filtros que las demás operaciones (sin filtros, todos los artículos).

**Mejoras para Factora (menú Editar)**
- Todas las operaciones masivas con vista previa de diferencias, transacción única y registro en un log de auditoría con opción de deshacer.
- Filtros más ricos (varias familias, rango de códigos) y modificación por importe fijo o redondeo a precios psicológicos (x,99).
- En Factora, el borrado por rango solo para borradores/no emitidos; documentos con registro Veri\*factu no se borran.

---

## 10. Menú Ventana y menú Ayuda

**Reglas de negocio**
1. Ventana › Cascada: reorganiza las ventanas abiertas escalonadas.
2. Ventana › Organizar iconos: recoloca las ventanas minimizadas en la parte inferior.
3. Ayuda › Ayuda de FactuCont: índice de la ayuda. F1 en cualquier ventana abre la ayuda del contexto.
4. Ayuda › Asistencia remota: abre la web del servicio de soporte remoto.
5. Ayuda › Acerca de: muestra versión en formato `versión.subversión.revisión` (p. ej. 5.11.0) y datos de contacto; es la misma ventana de bienvenida del arranque.

**Mejoras para Factora**
- Ayuda integrada en Markdown con búsqueda; enlace "¿Qué es esto?" por pantalla; comprobación de actualizaciones.

---

## 11. Multiempresa y ejercicios (resumen)

Detalle en `01-empresas-y-ejercicios.md`.

**Reglas de negocio**
1. Número ilimitado de empresas; cada una guarda sus datos en un almacenamiento independiente identificado por su código.
2. Una empresa contiene **todos los años**: no hay ejercicios separados ni cierre anual. Los listados y modelos filtran por rango de fechas/periodo.
3. El cambio de año se reduce a reiniciar manualmente la numeración de documentos (ver §4 regla 6).
4. Documentos de cada fichero pueden pertenecer a **series** (hasta 3 caracteres; la serie general es en blanco), con numeración independiente.

---

## 12. Módulos extra (menú Extras)

**Propósito**
Ampliar la aplicación con módulos opcionales que añaden entradas al menú Extras.

**Reglas de negocio**
1. Sin módulos, el menú Extras solo contiene un enlace informativo a la web del fabricante.
2. Cada módulo instalado añade una o más opciones al menú Extras a partir del siguiente arranque.
3. La instalación de un módulo no requiere configuración.

**Mejoras para Factora**
- Sistema de "funciones opcionales" activables en configuración (tallas/colores, trazabilidad, TPV, Veri\*factu…) en vez de módulos de pago descargables; arquitectura preparada para extensiones.

**Dudas abiertas**
- Qué módulos extra existían en la práctica (ver web/demo) y si alguno es imprescindible para usuarios actuales.

---

## 13. Tabla resumen de atajos globales

| tecla | contexto | efecto |
|---|---|---|
| F1 | global | ayuda contextual |
| F3 | global | repetir última opción |
| F5 | diálogos de listado | alternar moneda |
| F8 | editor de artículos | activar/desactivar tallas-colores o trazabilidad del artículo |
| F10 / Alt | global | activar menú |
| Alt+F4 | global | salir |
| Ctrl+F4 | ventana de fichero | cerrar |
| Insert / Intro / Supr | ventana de fichero | insertar / modificar o seleccionar / borrar |
| Ctrl+X / C / V | ventana de fichero | cortar / copiar / pegar registro |
| Ctrl+A | ventana de fichero (red) | refrescar |
| Tab / Mayús+Tab | editores | campo siguiente / anterior |
| Ctrl+Tab | editores con pestañas | pestaña siguiente |
| Ctrl+Intro | campo con selector | abrir fichero/calendario/calculadora |
| Alt+Intro | campo con selector | aceptar sugerencia o volcar registro actual |
| Esc | diálogos | cancelar / cerrar |
| Alt+E, E | global | menú emergente del fichero activo |
