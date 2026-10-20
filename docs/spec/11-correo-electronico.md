# 11 — Correo electrónico

Fuente: ayuda cap. «El menú Correo-e», apartado «Correo-e (FactuCont)» de la configuración y botón Correo-e de la barra de herramientas. Tabla relacionada: `Correspo._bf` (NORMAL, CORREOE).

---

## Administrador de correo-e (bandeja de salida)

**Propósito.** Módulo que acumula los mensajes generados por el programa (documentos y listados adjuntos o mensajes libres) y los envía en lote por SMTP cuando el usuario lo decide. Solo envía; no recibe.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| id | entero | identificador del mensaje | base de datos propia del administrador |
| estado | pendiente / enviado | pestaña «Para enviar» o «Enviados» | — |
| para | texto | uno o varios destinatarios | — |
| asunto | texto | asunto | — |
| cuerpo | texto enriquecido | fuente, tamaño, negrita, cursiva, subrayado, color | — |
| anexos | lista de ficheros | documentos (PDF; antes WMF), listados HTML, ficheros libres | — |
| fecha_envío | fecha-hora | al pasar a enviados | — |

**Reglas de negocio**
1. Los mensajes no se envían al generarse; quedan en «Para enviar» hasta que se ordena el envío.
2. Enviar procesa todos los pendientes; los enviados pasan a «Enviados»; los que fallan se quedan en pendientes.
3. Sin conexión o con configuración errónea no se envía nada y se muestra error.
4. El administrador es común a todas las empresas (y a otros programas de la casa); no necesita empresa abierta y no conoce los datos de clientes: quien genera el mensaje le pasa destinatario, asunto, cuerpo y anexos.
5. Se pueden crear mensajes libres sin anexos de la aplicación.
6. Se puede editar un mensaje pendiente o ya enviado; al reenviar uno enviado («Para enviar») vuelve a pendientes.
7. Se pueden borrar varios mensajes a la vez.
8. Los anexos de tipo conocido por el sistema se pueden abrir con doble clic (icono de ojo); los documentos tienen visor propio con su aspecto real.
9. Al salir del programa, si hay pendientes y la opción está activa (por omisión sí), se pregunta si enviarlos ahora.
10. «Optimizar ficheros» compacta la base de datos del administrador.
11. El menú Correo-e solo existe si el módulo está instalado.

**Flujos**
- Generar documento/listado con destino correo-e → mensaje en «Para enviar» → `F12` → envío → «Enviados».
- Nuevo mensaje (`Insert`) → Para, Asunto, cuerpo, anexos → «Para enviar» (o `Esc` cancela).

**Atajos y UI**: Nuevo `Insert`; Editar `Intro`; Borrar `Supr`; Enviar `F12`; cambiar pestaña `Ctrl Tab`; multiselección `Ctrl`+clic o `Mayús`+flechas; Salir `Alt F4`. Lista arriba, vista del mensaje y anexos abajo.

**Mejoras para Factora**
- Bandeja de salida en SQLite por empresa (o global) con estado, reintentos y registro de errores por mensaje.
- Envío en segundo plano y notificación; opción de envío inmediato.
- Plantillas de cuerpo en HTML con variables; firma de la empresa.
- Guardar copia del PDF enviado vinculada al documento (historial de envíos en la ficha del documento).

**Dudas abiertas**
- Si se puede añadir CC/CCO y varios destinatarios separados por `;`.
- Formato real del anexo de documento en la versión actual (la ayuda menciona WMF y PDF en distintos apartados).

---

## Configuración SMTP y datos personales

**Propósito.** Parámetros de conexión y remitente del administrador.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| servidor_smtp | texto | nombre o IP del servidor saliente | — |
| usuario | texto | login | — |
| clave | texto oculto | contraseña (sensible a mayúsculas) | — |
| puerto | entero | por omisión 25; 465 con conexión segura; modificable con «Cambiar puerto» | — |
| requiere_identificación | bool | autenticación SMTP | — |
| seguro | bool | TLS/SSL | — |
| nombre, empresa | texto | remitente | — |
| correo | texto | dirección del remitente | — |
| responder_a | texto | Reply-To (normalmente igual al anterior) | — |
| esperar_confirmación | bool | detenerse tras enviar hasta que el usuario confirme | — |

**Reglas de negocio**
1. Sin configurar no se puede enviar.
2. «Probar conexión» intenta conectar con los parámetros; el éxito no garantiza que el envío funcione.
3. La opción «esperar confirmación» interactúa con la pregunta de envío al salir del programa.

**Flujos**: Administrador → Fichero → Configurar → pestañas Conexión / Personales → Probar conexión → Aceptar.

**Mejoras para Factora**
- Guardar la contraseña en el almacén de credenciales del sistema (keyring), no en la base de datos.
- STARTTLS en 587 además de TLS implícito en 465; OAuth2 para Gmail/Microsoft 365.
- Prueba enviando un correo real a la propia dirección.

**Dudas abiertas**: si la configuración es por instalación o por usuario de Windows.

---

## Nuevo correo-e (a clientes/proveedores)

**Propósito.** Redactar un mensaje en blanco a uno o varios clientes o proveedores seleccionados con las herramientas de búsqueda del programa.

**Reglas de negocio**
1. La ventana de selección funciona como la de «Facturar albaranes» (búsqueda → disponibles → seleccionados).
2. Al pulsar Enviar se abre «Nuevo mensaje» del administrador con todos los seleccionados en «Para».
3. Al cancelar también se abre «Nuevo mensaje», pero sin destinatarios.
4. El botón Correo-e de la barra de herramientas abre el editor de correo para envío posterior.
5. Si en configuración está desactivado «usar el correo-e de FactuCont para escribir a clientes y proveedores», los mensajes nuevos sin anexos se abren en el cliente de correo del sistema; los que llevan anexos de la aplicación siempre van por el administrador.

**Flujos**: Correo-e → Nuevo correo-e → elegir fichero (clientes/proveedores) → buscar → añadir → Enviar → redactar → Para enviar.

**Mejoras para Factora**: envío individual (un mensaje por destinatario, sin exponer direcciones) para circulares; respetar consentimiento/baja de comunicaciones comerciales (RGPD/LSSI).

**Dudas abiertas**: si varios destinatarios van en un único mensaje (exponiendo direcciones) o se crea uno por destinatario; pestañas de búsqueda disponibles.

---

## Configurar envío de documentos

**Propósito.** Definir asunto y cuerpo de los mensajes que llevan documentos adjuntos y cuándo se envían automáticamente.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| tipo_documento | factura / albarán / presupuesto / pedido | una pestaña por tipo | — |
| asunto | texto con comodines | `%1` = número del documento, `%2` = nombre de la empresa | — |
| cuerpo | texto enriquecido | fuente, negrita, cursiva, subrayado, color | — |
| acción_al_editar | enum | Sólo impresión / Impresión y correo-e / Preguntar | — |
| acción_al_reimprimir | enum | ídem | — |
| acción_al_facturar | enum | ídem (solo facturas y albaranes) | — |
| acción_al_abonar | enum | ídem (solo facturas) | — |

**Reglas de negocio**
1. El documento se adjunta como PDF generado con el formato electrónico (ver siguiente módulo).
2. Sucesos: «al editar» = botón Imprimir del editor; «al reimprimir» = opción Reimprimir documentos; «al facturar» = facturar albaranes/presupuestos/ventas en mostrador o botón Convertir; «al abonar» = abonos de facturas.
3. El botón Imprimir de la barra de herramientas nunca genera correo; para eso existe el botón Correo-e contiguo.
4. La dirección de destino es el correo-e del titular del documento (CORREOE de `Cliente._bf`/`Proveedo._bf`).
5. En el PDF por correo-e el campo COPIA/DUPLICADO no se imprime.

**Flujos**: Correo-e → Configurar envío de documentos → pestaña del tipo → asunto/cuerpo → acciones por suceso → Aceptar.

**Mejoras para Factora**
- Variables con nombre (`{numero}`, `{empresa}`, `{cliente}`, `{total}`, `{vencimiento}`) en lugar de `%1/%2`.
- Envío también para tiques/facturas simplificadas y rectificativas; adjuntar Facturae/XML cuando aplique.

**Dudas abiertas**
- Qué ocurre si el titular no tiene correo-e con acción «Impresión y correo-e» (¿aviso, se omite, se pide dirección?).
- Si existe configuración para ventas en mostrador.

---

## Correspondencia entre formatos

**Propósito.** Usar un formato distinto para el PDF enviado por correo-e que el usado para imprimir (p. ej. imprimir sobre papel preimpreso y enviar un PDF completo).

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| formato_impresión | nombre de formato | columna izquierda | `Correspo._bf` NORMAL |
| formato_correo | nombre de formato | columna derecha | `Correspo._bf` CORREOE |

**Reglas de negocio**
1. La correspondencia es por formato, no por tipo de documento.
2. Solo se pueden elegir formatos existentes en la carpeta de la empresa.
3. El formato de correo no puede ser el mismo que el de impresión (si se quiere el mismo, no se define correspondencia: es el comportamiento por omisión).
4. El formato de correo no puede estar en modo texto.
5. Relación N:1: varios formatos de impresión pueden apuntar al mismo de correo; uno de impresión solo tiene un formato de correo.
6. Si el formato de impresión está en modo texto, es obligatorio definir correspondencia; si no, al intentar enviar se avisa.
7. Formato usado al imprimir = el último cargado; formato usado para correo = el correspondiente o, si no hay, el de impresión.
8. Los cambios solo se guardan con el botón Guardar.
9. Si el documento ocupa varias páginas, se generan tantas páginas/imágenes como haga falta.
10. Los formatos «electrónicos» son formatos normales; la distinción es solo de uso.

**Flujos**: Correo-e → Correspondencia entre formatos → Insertar/Modificar/Suprimir → Guardar.

**Atajos y UI**: botones Insertar, Modificar, Suprimir; Guardar obligatorio.

**Mejoras para Factora**: en la asignación de plantillas (doc 10) tener dos campos por tipo/serie: «plantilla de impresión» y «plantilla PDF/correo»; el PDF siempre vectorial y con texto seleccionable, firmado con el certificado de la empresa (doc 12).

**Dudas abiertas**: si la correspondencia se guarda por empresa (tabla `Correspo._bf` en la carpeta de la empresa) o por puesto.

---

## Publicar (listados y documentos a HTML)

**Propósito.** El botón Publicar de las ventanas de listado envía el resultado por correo-e o lo guarda en disco como HTML.

**Reglas de negocio**
1. El comportamiento por omisión del botón (enviar por correo-e / guardar en disco) se configura en Configurar → Correo-e.
2. Los listados se generan en HTML, que se adapta al ancho del navegador.

**Mejoras para Factora**: publicar listados como PDF, CSV/XLSX además de HTML.

**Dudas abiertas**: detalle completo del procedimiento «Publicando listados» (otro capítulo de la ayuda).
