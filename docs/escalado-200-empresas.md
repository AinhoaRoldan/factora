# Factora con muchas empresas y muchos certificados: qué falta y cómo se ajusta la ayuda F1

Revisión del 22/10/2026 de todas las pantallas y ventanas de la interfaz pensando en una
**gestoría con 200 clientes** (200 empresas y hasta 200 certificados) y en empresas con **muchos
datos** (miles de facturas, clientes, apuntes o registros).

## Cómo leerlo

- **P1**: sin esto, usar Factora con 200 empresas o certificados es muy incómodo o no cumple la ley.
- **P2**: se puede trabajar, pero cuesta; conviene antes de vender a gestorías.
- **P3**: mejora de comodidad.
- **Tamaño**: S (horas), M (un día), L (varios días).
- **Medido**: dato comprobado. **Por medir**: sospecha sin comprobar.
- Cada punto trae su **cambio de ayuda F1**: el archivo `tutorial.ts` de la pantalla y qué paso se
  añade o se reescribe. Regla de la casa: ninguna pantalla se cambia sin su tutorial, y el test
  `tutoriales.test.ts` comprueba que todos los pasos señalan elementos que existen.

## Medido

Con 200 empresas vacías en una carpeta temporal: listar 0,3 s, abrir una 2 ms, 62 MB en total.
La base de datos aguanta; lo que falla es la interfaz y los procesos que van empresa por empresa.

## Ya resuelto

| Qué | Dónde | Ayuda F1 |
|---|---|---|
| Buscador de empresas (nombre, código, NIF), recientes, ↑↓ y Re Pág/Av Pág | Bienvenida | `empresas/tutorial.ts`: pasos «Buscar una empresa» y «Tus empresas» |
| Cambiar de empresa con Ctrl+K sin pasar por la bienvenida | Barra lateral y cualquier pantalla | `empresas/tutorial.ts`: `tutorialCambiarEmpresa` |

## 1. Certificados (`certificados/PanelCertificados.svelte`)

Hoy: una tabla con todos los certificados, sin buscador, sin filtros y sin orden; solo marca «En uso» el
de la empresa abierta.

| # | Prioridad | Problema con 200 | Qué hacer | Tamaño | Cambio de ayuda F1 (`utilidades/tutorial.ts`, bloque «Certificados») |
|---|---|---|---|---|---|
| C1 ✔ | P1 | Hay que recorrer la lista a ojo | Buscador (titular, NIF, entidad, emisor, nº de serie) con contador «N de M», reutilizando `empresas/busqueda.ts`, y orden por columna (titular, caducidad, estado) | S | Paso nuevo «Buscar un certificado» (`certificados-buscar`); reescribir «Los certificados guardados» para citar el buscador y el orden |
| C2 ✔ | P1 | No se ve cuáles caducan, caducaron o no tienen contraseña recordada | Filtros rápidos: Todos · Vigentes · Caducan pronto · Caducados · Sin contraseña recordada | S | Paso nuevo «Filtros» (`certificados-filtros`) que explique cada uno |
| C3 ✔ | P1 | Nadie se entera de que un certificado caduca hasta que falla el envío | Aviso permanente (como el del envío a la AEAT): «N certificados caducan en 30 días / ya han caducado», con enlace al filtro | M | Paso en el tutorial de Utilidades y en el de Veri\*factu, sección «Cómo va», que mencionen el aviso |
| C4 ✔ | P1 | Para enviar, la empresa debe elegir el suyo entre 200 | En la empresa abierta, filtro «Solo los de esta empresa» (ya existe `certificados_empresa` en el backend) y botón «Usar el que coincide con el NIF» cuando solo hay uno | S | Reescribir el paso `certificados-acciones` («Usar en esta empresa») y añadir el paso del filtro |
| C5 ✔ | P2 | Para saber qué empresas usan un certificado hay que abrirlas una a una | Mostrar «Usado por N empresas» (con la lista al seleccionarlo). Mantener un índice huella → empresas al guardar la configuración, en vez de abrir las 200 bases | M | Reescribir el paso del detalle (`certificados-detalle`) |
| C6 ✔ | P2 | Importar 200 ficheros .p12 de uno en uno | Importar una carpeta: probar una contraseña común y pedir las que fallen, con informe final | M | Paso nuevo tras «Importar…» sobre «Importar una carpeta» |
| C7 ✔ | P3 | Quitar caducados o recordar contraseñas de uno en uno | Acciones en bloque sobre lo filtrado («Eliminar los caducados…») con confirmación | S | Texto en el paso de acciones |
| C8 ✔ | P3 | 200 filas sin virtualizar | Medir; si va lento, virtualizar o paginar | S | Ninguno |
| C9 (hecho) | P1 (gestorías) | El envío exige que el certificado sea de la empresa: **no vale el de la gestoría** | Modo «represento a esta empresa» por empresa, con el campo de representante del mensaje y el aviso de que hace falta apoderamiento | L | Paso nuevo en Veri\*factu → Envío y en Datos de la empresa |

**Hecho el 22/10/2026: C1–C8** (C9 queda aparte). Cómo quedó:

- C1/C2: buscador con «N de M», orden por titular, caducidad y estado, y cinco filtros con su contador (`certificados/lista.ts`, probado en `lista.test.ts`). «Vigentes» incluye los que caducan pronto.
- C3: franja permanente en todas las pantallas con empresa abierta («N certificados ya han caducado y M caducan en 30 días»), con «Ver certificados» al filtro más grave. Lo calcula el backend (`resumir_caducidades` en el núcleo, herramienta MCP `certificados_avisos`) sin consultar el llavero.
- C4: «Solo los de esta empresa» y «Usar el que coincide con el NIF» (solo si hay uno y está vigente).
- C5: índice huella → empresas en `certificados/usos.json`. Se construye una vez, abriendo cada empresa (`certificados_usos`, o «Recalcular»), y después lo mantiene al día el guardado de la configuración de cada empresa. Columna «Usos» y lista en el detalle.
- C6: «Importar carpeta…» (`certificados_importar_carpeta`): una contraseña común, informe y botón «Escribir su contraseña…» para los que fallen.
- C7: menú «Sobre los N que se ven»: comprobar, olvidar contraseñas y eliminar (con confirmación y aviso de cuántas empresas lo tienen elegido). Herramienta `certificados_en_bloque`.
- C8: medido con 200 certificados inventados (190 se importan con la contraseña común y 10 tienen otra). Tabla de 190 filas sin virtualizar, fluida en la ventana real. Importar la carpeta tarda 2 s en una compilación optimizada y unos 110 s en una de desarrollo (el descifrado del .p12); listar 12 ms y el resumen del aviso 17 ms. Buscar, filtrar y ordenar 2000 certificados en la interfaz: unos 25–60 ms. Se limita el alto de la tabla (cabecera fija) para que el detalle se vea sin bajar. La medición se repite con `crates/factora-certificados/tests/escala.rs`.

## 2. Varias empresas a la vez (gestoría)

Factora trabaja con **una empresa abierta**. Lo que sigue va «empresa por empresa» y con 200 es inviable.
La decisión del 22/10/2026 era no hacer nada empresa por empresa de momento; después se pidió
implementar todo el documento, así que **M1 a M8 y C9 están hechos** (ver «Hecho en M3–M8» más abajo).
**M1, M2 y C9 (22/10/2026):** M1 (envío en segundo plano de todas las empresas, con planificación por empresa: la empresa abierta se revisa en cada vuelta y las demás según la espera de la AEAT, los reintentos o, si no hay nada que hacer, cada 1 o 5 minutos; como mucho 25 por vuelta), M2 (Veri\*factu → «Todas las empresas») y C9 (representante por empresa, en Veri\*factu → Envío a la AEAT).**


| # | Prioridad | Problema con 200 | Qué hacer | Tamaño | Cambio de ayuda F1 |
|---|---|---|---|---|---|
| M1 ✔ | P1 | El envío automático a la AEAT solo funciona con la empresa abierta: las otras 199 no envían | Envío en segundo plano que recorra todas las empresas, con el certificado de cada una y respetando la espera de la AEAT | L | `verifactu/tutorial.ts`: reescribir «Envío automático» (hoy dice que va con la empresa abierta) |
| M2 ✔ | P1 | No se ve cómo va el envío de las demás empresas | Pantalla «Todas las empresas» con pendientes, rechazados e incidencias de cada una, con buscador y filtro «solo con problemas» | L | Tutorial nuevo de esa pantalla |
| M3 ✔ | P1 | **Copias de seguridad:** hay que hacerlas empresa por empresa | «Copia de todas las empresas» con progreso y resultado por empresa; copias automáticas programadas (P2) | M | `utilidades/tutorial.ts`, bloque «Copias de seguridad»: paso nuevo |
| M4 ✔ | P1 | **Copias, lista:** muestra las de todas las empresas mezcladas, sin buscador | Buscador y filtro por empresa y fecha (`utilidades/PanelCopias.svelte`) | S | Reescribir «Copias guardadas» |
| M5 ✔ | P2 | Crear 200 empresas a mano | Importar empresas desde un CSV (nombre, NIF…) y «Importar todas las empresas de una carpeta de FactuCont» | M | `empresas/tutorial.ts`, pasos de Importar |
| M6 ✔ | P2 | Modelos fiscales y cierre de ejercicio uno a uno | Vista de impuestos pendientes de todas las empresas y «Cerrar el ejercicio en las que elijas» | L | `contabilidad/tutorial.ts` y `utilidades/tutorial.ts` (Ejercicios) |
| M7 ✔ | P3 | Cambios de configuración repetidos 200 veces | «Copiar la configuración a otras empresas» (series, IVA, formas de pago) | M | `configuracion/tutorial.ts` |
| M8 ✔ | P3 | La pantalla de bienvenida solo ordena por código | Orden por nombre, código o recientes; mostrar ejercicio y últimas pendientes | S | `empresas/tutorial.ts`: paso «Tus empresas» |

### Hecho en M3–M8

Todas estas operaciones recorren las empresas abriendo cada una **bajo demanda** (unos milisegundos) y
soltándola; un fallo en una empresa no detiene a las demás y sale en su fila del informe. Las que
cambian datos de otras empresas (cerrar ejercicio, copiar configuración) **simulan primero y solo
actúan con confirmación expresa**. Cada una tiene herramienta MCP, comando Tauri (con el evento
`avance-multiempresa` para la barra de progreso) y tutorial F1.

| # | Qué hay | Dónde |
|---|---|---|
| M3 | «Copiar todas» con progreso y resultado por empresa. Copias automáticas (diaria o semanal, a partir de una hora, conservando las N últimas de cada empresa): ajuste **global** en `ajustes-copias.json` junto a las empresas, hilo en el escritorio que comprueba cada minuto. Nunca se pisa una copia (el nombre automático añade `-2`, `-3`… si coincide) y solo se podan las marcadas como programadas. MCP: `copias_todas_hacer`, `copias_programadas_*`. | Utilidades → Copias |
| M4 | Buscador (empresa, NIF, fichero), fechas, tipo (manuales, programadas, de ejercicio) y «solo esta empresa» sobre la lista de copias de todas las empresas. | Utilidades → Copias |
| M5 | Importar empresas desde un CSV (nombre y NIF obligatorios; vista previa, duplicados por NIF y por código, informe) e «Importar todas» las empresas de una carpeta de FactuCont (salta las que ya existen por NIF). MCP: `empresas_csv_*`, `importacion_ejecutar_todas`. | Bienvenida |
| M6 | Pestaña «Varias empresas» en Contabilidad (303, 130, 111 y 115 del trimestre elegido; solo consulta) y «Cerrar el ejercicio en varias empresas» (simulación, confirmación, copia previa, informe). MCP: `impuestos_pendientes`, `ejercicios_cerrar_empresas`. | Contabilidad, Utilidades → Ejercicios |
| M7 | «Copiar a otras empresas» (tipos de IVA, epígrafes, formas de pago, familias, rutas, conceptos bancarios, opciones y textos). Las listas solo reciben lo que falta. Las series no se copian: no son un ajuste, existen al grabar un documento. MCP: `configuracion_copiar`. | Configuración |
| M8 | Orden por código, nombre o recientes, y por empresa el ejercicio en curso y la última modificación. | Bienvenida y Ctrl+K |

**Medido** con 200 empresas vacías, en una máquina muy cargada (carga ~50, así que son cotas altas):
crear 200 empresas 35 s (0,17 s cada una), listar 1,9 s, copiar todas 28 s (0,14 s por empresa), impuestos
de un trimestre en las 200 7 s (36 ms por empresa) y copiar la configuración a 199 empresas 2,5 s. Se
repite con `cargo test -p factora-db --test multiempresa -- --ignored --nocapture`.

**Última modificación (M8):** se lee de la fecha del fichero de la empresa (y de su diario WAL), sin abrir
la base, así que es gratis. Es «cuándo se escribió algo», no «fecha del último documento»: calcular esto
exigiría una consulta en cada base y no se ha hecho.

## 3. Muchos datos dentro de una empresa

| # | Prioridad | Dónde | Problema | Qué hacer | Tamaño | Cambio de ayuda F1 |
|---|---|---|---|---|---|---|
| V1 ✔ | P2 | Veri\*factu → Registros (`PantallaVerifactu.svelte`) | Solo filtra por fechas y carga **todo el histórico** en una tabla sin paginar | Buscador (nº de factura, importe), filtro por estado AEAT (Pendiente, Aceptado, Con errores, Rechazado), ejercicio actual por omisión y paginación o virtualización | M | `verifactu/tutorial.ts`: reescribir «Desde y hasta» y «La columna AEAT»; paso nuevo de filtros |
| V2 ✔ | P3 | Veri\*factu → Envíos hechos | Se queda en los 50 últimos y no se pueden ver más | «Ver más» y filtro por estado | S | Texto del paso «Envíos hechos» |
| V3 ✔ | P2 | Bancos → apuntes (`bancos/PantallaBancos.svelte`) | Sin búsqueda por concepto ni importe; la lista de cuentas tampoco tiene buscador | Buscador en el extracto y en las cuentas | S | `bancos/tutorial.ts`: paso nuevo del buscador |
| V4 ✔ | P2 | Clientes, artículos, proveedores y agentes (`componentes/Fichero.svelte`) | Buscan bien, pero pintan **todas** las filas; con varios miles puede ir lento (**por medir**) | Medir con 10.000 filas; si hace falta, virtualizar | M | Ninguno (la ayuda no cambia) |
| V5 ✔ | P2 | Desplegables propios (`componentes/Selector.svelte`) | No se puede teclear para saltar a una opción; hay listas largas (series, agentes, rutas, formas de pago) | Escribir para saltar a la opción (y filtrar si pasa de ~15) | S | Una frase en los tutoriales de Clientes, Artículos y Documentos, donde se usan |
| V6 ✔ | P3 | Correo | Filtra por estado, no busca por texto | Buscador por destinatario y asunto | S | `correo/tutorial.ts` |
| V7 ✔ | P3 | Listados e informes | Sin comprobar con volúmenes altos | Medir | S | Ninguno |

## Orden sugerido

1. **Certificados C1–C4** (es lo que preguntaste y es barato): buscador, filtros, aviso de caducidad y «solo los de esta empresa».
2. **M4** (buscador en la lista de copias) y **V3**, **V5**: pequeños y evitan fricción diaria.
3. **V1** (registros de Veri\*factu), porque crece con cada factura.
4. Cuando se retome lo multiempresa: **M3, M1, M2, C9** juntos, porque se apoyan unos en otros.

## Cómo se aplica a cada cambio

1. Cambiar la pantalla y, en la misma tanda, su `tutorial.ts` (pasos nuevos con `data-tutorial`
   en el componente y `marca("…")` en el tutorial).
2. Ejecutar `npm test` en `app/`: el test de tutoriales falla si un paso señala algo que no existe.
3. Si la pantalla abre ventanas nuevas, darles su propio tutorial con `usarTutorial`.
4. Probarlo en la ventana real con datos de demostración (para esta revisión: 200 empresas
   inventadas, que se crean en una carpeta temporal con la herramienta MCP).

## Mediciones

Mediciones de los puntos V1 a V7 con volumen alto (una empresa de prueba con **10.000 clientes,
10.000 artículos y 4.000 facturas emitidas**, creada con la herramienta MCP en una carpeta
temporal; todos los datos son inventados).

**Cómo se midió.** Ventana real de Tauri en Xvfb, con el motor de renderizado WebKitGTK; los
tiempos de la pantalla salen de un contador temporal en la propia interfaz (hasta que se pinta
el segundo fotograma tras recibir los datos), que no se ha dejado en el código. Los tiempos de
los listados salen de llamar a las herramientas MCP. **Las compilaciones eran de desarrollo
(`debug`, mucho más lentas que las de entrega) y el ordenador estaba muy cargado por otras
compilaciones (carga media de 30 a 40)**, así que las cifras absolutas son pesimistas; lo que
vale es la comparación de antes y después, hecha en las mismas condiciones. Donde se pudo se
añade la cifra con compilación de entrega (`release`), que sigue con la máquina cargada.

### V4 — Clientes, artículos, proveedores y agentes (`Fichero.svelte`): **era lento, corregido**

Clientes con 10.000 filas, ventana de 1280 × 800:

| Qué | Antes | Después |
|---|---|---|
| Pintar la lista al abrir (desde que llegan los datos) | **92,4 s** (ventana bloqueada) | **0,05 a 0,7 s** |
| Pulsar ↓ con la lista llena | **1,16 s** | **50 ms** |
| Re Pág, Fin (salto a la última fila) | no medido, peor que ↓ | 48 ms y la fila queda a la vista |
| Teclear en el buscador (eco de la letra) con la lista llena | no medido | 43 a 430 ms (la primera letra) |
| Recibir y pintar un resultado de 13 filas | no medido | datos 0,66 s · pintado 0,18 s |
| Recibir los 10.000 clientes (IPC y JSON, sin pintar) | 10,5 s | 4,3 a 7,5 s (no ha cambiado el código; varía con la carga) |

Causas y arreglo (en `Fichero.svelte`, común a los cuatro ficheros):

1. Se pintaban las 10.000 filas. Ahora, con más de 150, solo se pintan las visibles más 12 de
   margen, con dos filas vacías que dan el alto del resto (`componentes/ventana.ts` y
   `ventana.svelte.ts`, con sus pruebas). El teclado (↑↓, Re Pág, Inicio, Fin), la selección y
   las marcas `data-tutorial` no cambian: la fila elegida se coloca por cálculo aunque no esté
   pintada.
2. La lista era un `$state` con proxy profundo: cada pulsación recorría 10.000 objetos
   «proxificados» y tardaba más de 1 s aunque se pintaran pocas filas. Ahora es `$state.raw`
   (la lista se sustituye entera al recargar, nunca se modifica por dentro).

Lo que queda: **recibir los 10.000 registros completos** (10 MB de JSON) sigue costando. Con
compilación de entrega, el listado de 10.000 clientes tarda 0,26 a 0,72 s en la capa de datos;
en `debug` y con la máquina cargada, 7 s por MCP. No se ha cambiado. Si algún día hay más de
50.000 filas, el paso siguiente es paginar en el backend (el buscador ya filtra allí).

### V7 — Listados e informes con miles de documentos: **dos arreglos**

**1. Índice que faltaba (`0018_indice_rectifica.sql`).** El listado de documentos pregunta, por
cada fila, si alguna rectificativa la rectifica (`EXISTS … WHERE rectifica = d.id`) y no había
índice en `documentos.rectifica`: cada fila recorría toda la tabla, un coste cuadrático. Con
4.000 facturas, la consulta sola tardaba **30 s en SQLite** (0,17 s con el índice) y afectaba a
**todo lo que lista documentos**: la pantalla de Facturas, los informes y las exportaciones.

**2. La lista de documentos pintaba todas las filas** (mismo problema que V4). Se ha aplicado
la misma ventana de filas y `$state.raw` en `PantallaDocumentos.svelte` (presupuestos, albaranes,
facturas, gastos…).

Pantalla de Facturas con 4.000 facturas:

| Qué | Antes | Después |
|---|---|---|
| Recibir la lista | **57,6 s** | 3,5 a 4,1 s |
| Pintarla | **32,7 s** | 1,0 a 1,7 s |
| ↓ / Fin | (ventana bloqueada) | 0,4 s (con la carga de la máquina) |

Herramientas MCP, mismos 4.000 documentos (más 10.000 clientes y artículos; `debug`):

| Herramienta | Antes | Después |
|---|---|---|
| `documentos_listar` (4.000 facturas) | 78,8 s | 3,2 s |
| `documentos_listar` con texto | 97,3 s | 3,3 s |
| `informes_generar` · documentos | 84,6 s | 16,5 s |
| `informes_generar` · ventas por forma de pago | — | 8,5 s |
| `informes_generar` · cobros | — | 13,7 s |
| `informes_generar` · consumo de artículos / de clientes | — | 11,8 s / 12,6 s |
| `informes_generar` · beneficio | — | 14,9 s |
| `informes_generar` · liquidación de agentes | — | 11,1 s |
| `informes_generar` · listado de clientes (10.000) | — | 6,6 s |
| `informes_generar` · existencias / tarifa de precios (10.000) | — | 4,0 s / 3,1 s |
| `informes_csv` · documentos (4.000) / listado de clientes (10.000) | — | 6,3 s / 4,3 s |
| `informes_pdf` · 235 facturas / 4.000 facturas (5,3 MB) | — | 31 s / 316 s |

Con compilación de entrega, en la capa de datos: listar 4.000 facturas 0,35 a 0,66 s y cargar
los 4.000 documentos completos (lo que usan los informes) 1,5 s con la caché caliente (5,2 s la
primera vez). Los informes cargan cada documento con varias consultas; con miles de documentos
es el coste dominante y crece en línea recta (unos 0,4 ms por documento en `release`), es
decir, un informe de 4.000 facturas tarda del orden de 2 s y uno de 20.000, de 8 s.
**No se ha cambiado**: cargar por lotes (tres consultas en vez de cuatro por documento) ganaría
poco frente a la conversión de cada fila, y queda dentro de lo razonable para un informe. Lo
que sí queda **por comprobar** es el PDF con compilación de entrega: el motor de maquetación
(Typst) en `debug` tardó 316 s con 4.000 filas y el PDF del listado de 10.000 clientes no había
terminado a los 20 minutos (se cortó); en `release` debería ser decenas de veces menos, pero no
se ha medido.

### V1 y V2 — Veri\*factu: Registros y Envíos hechos

Con 4.000 registros, ejercicio de la empresa por omisión: la lista pide una página de 200
(más recientes primero) y «Ver más» o ↓ al final traen las siguientes; el buscador (nº de
factura o importe, con coma o punto) y el filtro de estado AEAT los resuelve SQLite, no el
cliente. En la ventana real, con la máquina cargada y en `debug`, la pestaña respondió sin esperas apreciables (no se puso contador). «Envíos hechos»
pide 50 y «Ver más» el resto; el filtro por estado también va en SQL.

### V3, V5 y V6

Sin cifras: V3 y V6 filtran en el backend sobre listas pequeñas (decenas de cuentas y de
apuntes, cientos de mensajes). V5 es lógica pura (`componentes/selector.ts`, 17 pruebas): con
más de 15 opciones, lo escrito filtra la lista de verdad en la ventana (se comprobó con 23
familias).
