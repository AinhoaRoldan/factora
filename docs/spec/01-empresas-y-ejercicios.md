# 01 — Empresas, ejercicios y mantenimiento de datos

Fichero de Empresas, apertura y clave, tratamiento de los años (ejercicios) y series,
parámetros de empresa que usan los maestros, importación de datos, optimización y copias
de seguridad.

Fuentes: ayuda de FactuCont 5 (Introducción; menú Ficheros: Empresas, Importar datos,
Optimizar, Copias de seguridad; referencias cruzadas a Configurar y Suprimir un
ejercicio del menú Otros) y `re/esquema_tablas.txt` (`Empresa._bf`). Redacción propia.

---

## 1. Empresas

**Propósito**
Registro de las empresas gestionadas (multiempresa). Cada empresa tiene sus propios
ficheros de datos; el usuario elige con cuál trabajar.

**Datos** (`Empresa._bf`, longitud de registro 448)

| campo | tipo | descripción | origen |
|---|---|---|---|
| Código | texto 5 (numérico con ceros) | campo primario; además da nombre a la carpeta de datos de la empresa | `CODIGO C5` |
| Nombre | texto 40 | razón social / nombre del titular | `NOMBRE C40` |
| Dirección | texto 40 | domicilio | `DIRECCION C40` |
| CP y población | texto 40 | código postal + localidad en un solo campo | `CIUDAD C40` |
| NIF/CIF | texto 15 | identificación fiscal | `CIF C15` |
| Retención | decimal 5,2 (%) | % de retención IRPF por defecto en documentos emitidos con "Retiene" (autónomos) | `RETENCION N5,2` |
| Aplicar sobre el total | booleano | la retención se calcula sobre el total en lugar de sobre la base | `TIPORET L` |
| Epígrafes de gasto 1…10 | texto 25 ×10 | nombres personalizados de los 10 epígrafes del libro de gastos (vacío = nombre por defecto) | `EPIGRAFE1..EPIGRAFE10 C25` |
| Acogido al R.E. | booleano | la empresa está en recargo de equivalencia | `RE L` |
| IBAN | texto 29 | cuenta de la empresa (24 caracteres + 5 espacios de agrupación) | `CCC C29` |
| BIC | texto 11 | BIC11 de la entidad | `BIC C11` |
| Clave | texto 10 | contraseña de acceso a la empresa (vacía = sin clave) | `CLAVE C10` |

**Reglas de negocio**
1. Al instalar, el fichero de Empresas está vacío; la primera acción es insertar una empresa.
2. El código es único. Fichero vacío ⇒ se propone `00001`; después, el siguiente al mayor.
3. Insertar una empresa solo crea su registro. Su almacenamiento de datos (carpeta y ficheros vacíos) se crea la **primera vez que se selecciona**.
4. La carpeta de datos se llama exactamente como el código (`<instalación>\00001`).
5. Cambiar el código de una empresa renombra su carpeta. Antes se avisa de que en multipuesto es peligroso si otros usuarios la tienen abierta; tras el aviso se vuelve al editor para aceptar o cancelar.
6. **Borrar** una empresa elimina solo el registro; **la carpeta de datos se conserva**. Crear de nuevo una empresa con el mismo código recupera esos datos. El borrado definitivo es manual, fuera del programa.
7. Si la empresa tiene clave, se exige para seleccionarla, editarla u optimizarla.
8. La retención de empresa es el % por defecto; en cada documento puede cambiarse.
9. El IBAN/BIC de la empresa solo es necesario para generar remesas de recibos bancarios (adeudos SEPA). Se aplican las mismas validaciones IBAN/BIC que en clientes (ver 02 §2 reglas 9-12).
10. Epígrafes: se guarda la **posición** (1–10) en gastos, pedidos y proveedores, no el texto; renombrar un epígrafe reclasifica todo lo ya asignado a esa posición.
11. Otros parámetros de empresa (listas, plazos, cabeceras, tallas/trazabilidad, clave, avisos…) viven en la configuración de empresa (menú Otros), no en el editor; ver §4.

**Flujos**
1. Alta: Empresas → Insert → código propuesto → datos → Aceptar.
2. Abrir (Seleccionar): Intro, doble clic o botón Selección sobre la empresa →
   1. pedir clave si la tiene;
   2. crear almacenamiento si es la primera vez;
   3. mostrar código y nombre en el título;
   4. ocultar la ventana Empresas (salvo si es "siempre visible");
   5. abrir las ventanas marcadas como siempre visibles;
   6. mostrar recordatorio (desactivable) de que tallas/colores y trazabilidad se activan en configuración;
   7. si está activado el aviso, listar albaranes no facturados cuya antigüedad se acerca al mes (límite legal de facturación de albaranes) con la antelación de días configurada.
3. Cambiar de empresa: volver a mostrar Empresas desde el menú Ficheros o la barra y seleccionar otra.
4. Menú contextual de Empresas → Optimizar: optimiza la empresa seleccionada **sin abrirla**.

**Atajos y comportamiento de UI**
- En la ventana de Empresas, Intro = Seleccionar (no Modificar); para editar se usa el botón Modificar o el menú.
- Campos de búsqueda rápida: Código y Nombre.

**Mejoras para Factora**
- Una base SQLite por empresa (`<datos>/empresas/<uuid>.sqlite`) y un catálogo de empresas aparte; el código es un atributo editable que **no** determina la ruta (cambiarlo es inocuo).
- Borrado de empresa = archivado (oculta) con opción de eliminación definitiva con doble confirmación y copia previa automática.
- Clave de empresa con hash Argon2; opción de cifrar la base (SQLCipher) en fase posterior.
- Validar NIF/CIF de la empresa (letra/dígito de control) e IBAN/BIC igual que en clientes.
- Separar dirección en Dirección, CP, Población, Provincia, País (necesario para Veri\*factu, Facturae y modelos AEAT); el importador parte `CIUDAD` en CP + población.
- Asistente de alta con datos fiscales mínimos (régimen IVA, RE, IRPF, epígrafe IAE).

**Dudas abiertas**
- ¿`CLAVE` se guarda en claro o codificada? Necesario para que el importador pueda abrirla o descartarla.
- ¿La retención de empresa se aplica también como valor por defecto en proveedores? (proveedor tiene su propio %).
- Formato exacto de `CIUDAD` (¿"18001 Granada"?) para partirlo al importar.
- Texto por defecto de los 10 epígrafes de gasto (se describe en el Editor de Gastos, otro módulo).

---

## 2. Ejercicios, años y series

**Propósito**
Definir cómo se separan los años contables y las numeraciones. FactuCont no tiene
ejercicios como entidad: una empresa guarda todos los años.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| Serie | texto hasta 3 (letras o dígitos) | serie del documento; en blanco = serie general | sin campo explícito en el esquema (ver dudas) |
| Fecha del documento | fecha | determina el año/periodo al que pertenece | `FECHA D8` |
| Moneda del registro | booleano | registro en euros (V) o pesetas (F) | `EURO L` |

**Reglas de negocio**
1. No hay cierre ni apertura de ejercicio. El año de un documento es el de su fecha; listados, libros y modelos se piden por rango de fechas o por periodo/ejercicio.
2. El cambio de año se hace tecleando a mano el primer número del año nuevo, de modo que quede alfanuméricamente por encima del último (convención `AA` + contador: `2600001`). La autonumeración continúa desde ahí.
3. Para un fichero de documentos vacío, el número inicial propuesto es `AA00001` (año actual con 2 cifras).
4. Series: cada fichero de documentos (ingresos, albaranes, presupuestos, mostrador, gastos, pedidos) admite series ilimitadas; cada serie numera por separado. Por defecto todo va a la serie general (en blanco).
5. Una serie se crea desde el selector de serie de la ventana de documentos (opción "nueva serie…"); nombre de hasta 3 caracteres; se recomienda una letra. La serie general se muestra con fondo blanco y las demás con fondo rojo.
6. La ventana de un fichero de documentos muestra solo los documentos de la serie activa; una serie recién creada aparece vacía.
7. Las rectificativas (abonos) deben ir en serie propia (exigencia del reglamento de facturación).
8. Algunas operaciones solo funcionan dentro de una serie y otras no pueden limitarse a una sola (p. ej. el borrado por rango exige serie).
9. Datos previos a 2002 pueden estar en pesetas (`EURO` = F) y se consultan en su moneda; a partir de 2002 solo se admiten euros.
10. **Suprimir un ejercicio** (menú Otros): elimina de los seis ficheros documentales todos los documentos de un año, con sus líneas y plazos, **excepto** los no pagados del todo y los pendientes de facturar. **No repone existencias.** Irreversible; se recomienda copia previa. Enlaza con "Borrar un rango de documentos" para quien sí quiera reponer existencias.

**Flujos**
1. Primer documento del año: Insert → sustituir el número propuesto por `AA00001` del año nuevo → Aceptar.
2. Crear serie: desplegable de serie → nueva serie… → código → Aceptar → los nuevos documentos de esa serie numeran desde cero.

**Mejoras para Factora**
- Entidad **Ejercicio** explícita (año natural por defecto) y numeración por (tipo de documento, serie, ejercicio) con contador atómico: sin huecos, sin depender de órdenes alfanuméricos; formato configurable (p. ej. `{serie}{aa}-{n:05}`).
- Bloqueo de periodos ya declarados (evita modificar facturas de un trimestre presentado).
- Sustituir "Suprimir un ejercicio" por archivado: los datos antiguos no ralentizan SQLite; mantener conservación legal (mínimo 4–6 años).
- Solo euros; conversión de pesetas en el importador (÷ 166,386, redondeo a céntimos).
- Serie de rectificativas creada automáticamente por cada serie de facturas.

**Dudas abiertas**
- **Dónde se guarda la serie**: el esquema no tiene campo SERIE; ¿va como prefijo dentro de `NUMERO` (C10), o cada serie es un juego de ficheros aparte en la carpeta de la empresa? Comprobar creando una serie en la demo.
- ¿Suprimir un ejercicio usa año natural según `FECHA` o según `FECHAOPERA`?

---

## 3. Clave de acceso a la empresa

**Reglas de negocio**
1. La clave se define, cambia o elimina (dejándola vacía) desde la configuración de empresa ("Modificar la clave de acceso…"). Solo se guarda si se acepta también la ventana de configuración.
2. Con clave, cualquier operación sobre la empresa desde el fichero de Empresas (seleccionar, modificar, optimizar) la pide.
3. La clave da acceso completo; no hay permisos por usuario en el programa principal (los permisos por vendedor son del producto TPV, ver 02 §4).

**Mejoras para Factora**: usuarios y roles por empresa (administrador, vendedor, solo consulta), integrando los permisos que FactuCont guarda en Agentes.

---

## 4. Parámetros de empresa usados por los maestros

Resumen de los ajustes de configuración de empresa (menú Otros, especificado en otro
documento) que condicionan Artículos, Clientes y Proveedores.

| parámetro | uso | regla |
|---|---|---|
| Tabla de impuestos (IVA ↔ RE por parejas) | el artículo guarda la **posición** en la tabla, no el %; cambiar el % de una posición cambia el IVA de todos los artículos que la usan | p. ej. 0↔0, 4↔0,5… |
| Nombres de impuestos | textos "IVA" y "RE" | configurables |
| Familias | lista desplegable en el artículo; se pueden usar otras no listadas | solo se guardan 14 caracteres: dos familias con los mismos 14 primeros caracteres son la misma |
| Formas de pago | lista desplegable en clientes, proveedores y documentos | interpretación de plazos en 02 §2 regla 7 |
| Rutas | lista desplegable en clientes | usada en asignación de agentes por ruta |
| Conceptos bancarios | lista en ficheros de bancos | — |
| Uso del descuento del cliente | como descuento general del documento o como descuento por línea | — |
| Modificar precio de compra al editar gastos/pedidos | actualiza `COMPRA` (y ventas con margen) del artículo | en pedidos, solo si recibido o al convertir |
| Avisar rotura de existencias | aviso al vender más de lo disponible | — |
| Tallas y colores / Trazabilidad | activan rejillas en el artículo; incompatibles entre sí; activar/desactivar reestructura los datos y es irreversible | — |
| Epígrafes de gasto | 10 nombres | guardados en `Empresa.EPIGRAFE1..10` |

En multipuesto, la configuración de empresa solo se puede modificar desde el servidor.

---

## 5. Importar datos

**Propósito**
Cargar artículos, clientes o proveedores desde ficheros de texto delimitado (CSV y
similares) con asignación visual de columnas.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| Fichero destino | enum Artículos / Clientes / Proveedores | tabla que recibe los datos | — |
| Fichero origen | ruta | fichero de texto | — |
| Asignaciones | mapa campo destino → lista ordenada de columnas origen | correspondencia | — |
| Valor para nuevos | por campo | valor por defecto para registros creados cuando el campo no está asignado | — |
| Registros existentes | enum Sustituir / Conservar | política de conflicto | — |

**Reglas de negocio**
1. Requisitos del origen: texto plano; un registro por línea; mismo número de campos en todas las líneas; separador coma, punto y coma o tabulador. Otros separadores no se admiten.
2. Si el origen no cumple los requisitos, no se permite pasar del paso 1 y se recuerdan los requisitos.
3. El destino Artículos está deshabilitado si la empresa usa tallas/colores o trazabilidad.
4. Asistente en 4 pasos:
   1. **Origen y destino**.
   2. **Examinar**: muestra las 10 primeras líneas separadas en columnas para comprobar el troceado.
   3. **Asignar campos**: las columnas de origen no tienen nombre; se muestran con los valores de una línea de ejemplo (navegable con flechas). Asignación por botón, arrastrar y soltar o doble clic.
   4. **Listo para importar**: elegir política para registros existentes → Importar.
5. Campos obligatorios (sin ellos no se habilita Siguiente):
   - Artículos: Código, Descripción.
   - Clientes y Proveedores: Nombre, Dirección, CP y Población, Nombre fiscal, Dirección fiscal, CP y Población fiscales.
6. Varias columnas de origen pueden asignarse a un mismo destino; se **concatenan** en el orden de asignación.
7. Clic en la etiqueta de un campo destino elimina todas sus asignaciones.
8. Campo no asignado ⇒ en registros existentes "no se modifica"; en registros nuevos toma el valor por defecto indicado para nuevos (cuando el campo no puede quedar vacío).
9. La vista previa de cada campo destino refleja el valor que resultaría para la línea de ejemplo mostrada.
10. Política de existentes: **Sustituir** por los nuevos o **Conservar** los antiguos (se ignoran las líneas coincidentes).
11. Al terminar, resumen con nº de registros importados y, si se eligió Conservar, nº de ignorados.
12. Se recomienda copia de seguridad previa.

**Flujos**
Ficheros › Importar datos → destino + Examinar origen → Siguiente → revisar 10 líneas → Siguiente → asignar columnas → Siguiente → Sustituir/Conservar → Importar → resumen.

**Mejoras para Factora**
- Detección automática de separador, codificación (UTF-8/Windows-1252) y fila de cabecera; asignación automática por nombre de columna con perfiles guardados.
- Leer XLSX/ODS directamente.
- Validación previa por línea (NIF, IBAN, números) con informe de errores descargable; importación transaccional.
- Importador específico desde FactuCont (`._bf`/`.dbf`) en Fase 5: convierte pesetas, separa `CIUDAD`, resuelve referencias por nombre (agente, proveedor) a claves.
- Importar también agentes, familias y tarifas.

**Dudas abiertas**
- **Clave de coincidencia** para detectar registros existentes: ¿Código? ¿Nombre fiscal en clientes/proveedores? Si el origen no trae código, ¿se autonumera?
- Valores por defecto exactos de la columna "NUEVOS" para cada campo.
- ¿Cómo convierte números con coma/punto decimal y fechas?
- ¿Admite comillas para campos que contienen el separador?

---

## 6. Optimizar ficheros

**Propósito**
Compactar y reindexar los ficheros de la empresa.

**Reglas de negocio**
1. Borrar un registro solo lo marca; el espacio no se recupera hasta optimizar.
2. Optimizar elimina físicamente los registros borrados y reconstruye índices.
3. Desde el menú Ficheros actúa sobre la empresa activa (deshabilitado sin empresa activa); desde el menú contextual de Empresas actúa sobre la empresa seleccionada sin abrirla (pidiendo clave).
4. Es el primer remedio ante cualquier anomalía de los ficheros, siempre tras hacer una copia.

**Mejoras para Factora**
- Equivalente: `PRAGMA integrity_check`, `VACUUM` y `REINDEX` desde un menú "Mantenimiento", con copia automática previa y resultado legible. Programable al cerrar.

**Dudas abiertas**: ¿Requiere uso exclusivo (en red, que nadie más tenga abierta la empresa)?

---

## 7. Copias de seguridad

**Propósito**
Hacer y restaurar copias de los datos con un asistente externo.

**Reglas de negocio**
1. Las opciones "Hacer copias de seguridad" y "Restaurar copia de seguridad" lanzan un asistente aparte y **cierran el programa**, porque los ficheros no pueden estar en uso durante la copia o la restauración.
2. Se recomienda copiar con frecuencia proporcional al volumen de datos y al nº de usuarios, y siempre antes de operaciones masivas o irreversibles (importar, suprimir ejercicio, activar tallas/trazabilidad).
3. Desinstalar el programa no borra los datos.

**Flujos**
Ficheros › Hacer copias de seguridad → (se cierra la app) → asistente por pasos → elegir empresas/destino → copiar. Restaurar: análogo, eligiendo copia y destino.

**Mejoras para Factora**
- Copia en caliente con la API de backup de SQLite (sin cerrar la app), comprimida (zip) con manifiesto y suma de verificación; incluye plantillas y configuración.
- Copias automáticas rotativas (al cerrar / diarias) y destino configurable (carpeta, unidad externa, nube vía carpeta sincronizada).
- Restaurar a una empresa nueva para consultar sin sobrescribir.
- Cifrado opcional de la copia.

**Dudas abiertas**
- Qué permite elegir el asistente (¿empresa concreta o toda la instalación?, ¿destino?, ¿compresión?) y formato del fichero de copia. Comprobar en la demo.
- ¿Restaura sobre la misma empresa sobrescribiendo sin preguntar?

---

## 8. Seleccionar impresora y Salir

- Seleccionar impresora: impresora global para **listados** (no documentos); ver `00-interfaz-general.md` §8.
- Salir (Alt+F4): cierra el programa; en multipuesto no afecta a los demás puestos. Opcionalmente, si hay correos pendientes, pregunta si enviarlos antes.
