# 12 — Configuración (Otros → Configurar FactuCont)

Fuente: ayuda cap. «El menú Otros» → «Configurar FactuCont», más referencias en «Funcionamiento como TPV», «Impresión de documentos: original, copias y duplicados» y «El menú Correo-e».

La ventana se organiza en **apartados**. Unos son del **programa** (valen para todas las empresas) y otros de la **empresa activa**.

---

## Estructura general de la ventana

**Propósito.** Centralizar todas las preferencias en una sola ventana con apartados.

**Reglas de negocio**
1. Apartados de programa: Funcionamiento, Estética, TPV, Correo-e, Certificado de usuario.
2. Apartados de empresa activa: Funcionamiento, Listas, Epígrafes, Plazos, Cabeceras, Tallas y colores / Trazabilidad, Certificado de facturas.
3. Los apartados de empresa no aparecen si no hay empresa abierta.
4. En la versión en red, los apartados de empresa solo se ven y modifican desde el servidor; los puestos no los muestran (configuración de empresa común a todos los puestos).
5. El apartado Correo-e no aparece si el administrador de correo-e no está instalado.
6. Nada se guarda hasta pulsar Aceptar en la ventana principal (incluido el cambio de clave de empresa hecho en una subventana).

**Flujos**: Otros → Configurar FactuCont… → elegir apartado → modificar → Aceptar (o Cancelar descarta todo).

**Mejoras para Factora**: separar claramente «Preferencias de la aplicación» (por usuario/equipo, fichero local) y «Configuración de la empresa» (tabla `config` en la base de datos de la empresa); buscador de opciones; cada opción con su ayuda contextual.

**Dudas abiertas**: dónde persisten las opciones de programa (registro de Windows, INI) y si alguna se guarda en `Empresa._bf`.

---

## Funcionamiento (programa)

**Propósito.** Comportamiento general: impuestos, idioma del importe en letra, valores por omisión de edición.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| nombre_iva | texto | etiqueta del impuesto principal (por omisión «IVA») | — |
| nombre_re | texto | etiqueta del recargo (por omisión «RE») | — |
| tabla_tipos | lista de pares (%IVA, %RE) | casillas de tipos que se asignan a artículos y documentos | — (artículo guarda índice: `Articulo._bf` IVA F1) |
| idioma_importe_letra | enum | castellano (omisión), catalán, vasco, gallego | — |
| pagado_por_omisión | bool por tipo | valor inicial de «Pagado» al insertar facturas de ingresos, gastos, albaranes, presupuestos | — |
| foco_inicial | enum | primer campo / primer campo libre | — |
| confirmar_cancelar | bool | pedir confirmación al pulsar Esc en un editor | — |

**Reglas de negocio**
1. Los tipos de IVA y RE van por parejas (p. ej. 0 % ↔ 0 %, 4 % ↔ 0,5 %…); con «Acogido al RE» activo en un documento, el RE de cada línea se toma de la pareja de su IVA.
2. Un artículo no guarda un porcentaje sino la **posición** de la casilla de la tabla; cambiar el porcentaje de una casilla cambia el IVA de todos los artículos que la usan.
3. El idioma elegido se usa para escribir en letra los importes de los recibos.
4. «Pagados por omisión» solo afecta a documentos nuevos.
5. «Primer campo libre» = primer campo no rellenado automáticamente por el programa.
6. Con «confirmación al cancelar», `Esc` en cualquier editor pide confirmación antes de descartar.

**Mejoras para Factora**
- Tabla de impuestos versionada con fechas de vigencia (cambios de tipos, tipos temporales 5 %/2 %…), sin perder el porcentaje histórico de cada línea: el documento guarda el porcentaje aplicado, el artículo referencia el tipo.
- Soporte IGIC/IPSI en la misma estructura.
- Importe en letra también en facturas.

**Dudas abiertas**: número de casillas de la tabla de tipos y valores por omisión actuales (comprobar en la demo); si existen tipos de retención aquí o en la ficha de empresa (`Empresa._bf` RETENCION, TIPORET).

---

## Estética (programa)

**Propósito.** Apariencia y ayudas visuales.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| sug_cambio_moneda | bool | tooltip con conversión euros/pesetas sobre importes | — |
| sug_campos_cortados | bool | tooltip con el texto completo de celdas truncadas en todas las rejillas | — |
| sug_campo_existente | bool | tooltip «Alt+Intro=…» que propone el valor existente en campos con icono de acceso rápido | — |
| ventanas_siempre_visibles | lista de ficheros | ventanas de fichero que se minimizan en vez de cerrarse | — |
| resaltar_lineas_listados | bool | líneas alternas blanco/gris en listados | — |
| margen_extra_inferior | mm | se suma al margen inferior de 10 mm de los listados | — |

**Reglas de negocio**
1. Las ventanas «siempre visibles» no se cierran con el botón de cerrar (se minimizan) y se abren automáticamente al seleccionar empresa. La propiedad también se puede fijar por ventana desde su menú emergente.
2. «Resaltar líneas» es el valor por omisión de la casilla homónima de cada listado.
3. El margen extra corrige impresoras de inyección que no imprimen la última línea.

**Mejoras para Factora**: tema claro/oscuro, tamaño de fuente, densidad de rejillas; espacios de trabajo con pestañas recordadas en vez de «ventanas siempre visibles»; descartar la sugerencia de pesetas (solo para importar datos históricos).

**Dudas abiertas**: ninguna relevante.

---

## TPV (programa)

**Propósito.** Dispositivos de punto de venta.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| sensibilidad_lector | ms / nivel | tiempo máximo entre pulsaciones para considerar que el código viene de un lector | — |
| visor_activo | bool | usar visor de cliente en ventas en mostrador | — |
| visor_puerto | COM | puerto serie del visor | — |
| visor_formato | enum | formato/protocolo de texto del visor | — |
| cajón_puerto | puerto | puerto del cajón (el de la impresora si cuelga de ella, o un COM) | — |
| cajón_comando | secuencia | comando de apertura (típico: 27+'p'+0+'<'+240) | — |
| cajón_abrir_en | multiselección | Ingresos, Albaranes, Presupuestos, Ventas en mostrador | — |
| inserción_seguida | bool | el editor de ventas en mostrador queda abierto para la siguiente venta | — |

**Reglas de negocio**
1. Un código introducido muy deprisa (décimas de segundo) se interpreta como lectura de lector: crea línea nueva automáticamente y, si el artículo ya está en el documento, suma cantidad en vez de añadir línea.
2. El lector debe ser de tipo teclado; los de puerto serie no se reconocen.
3. El visor muestra artículos, precios, total, cambio y otros datos de la venta en curso.
4. El cajón se abre tras imprimir o al guardar en los ficheros marcados (se imprima tique o no).
5. Con inserción seguida, el editor de ventas en mostrador solo se cierra con Cancelar/`Esc`.

**Mejoras para Factora**: detección de lector por prefijo/sufijo configurable además de por tiempo; visor y cajón por USB/serie/red ESC/POS; perfiles de TPV por puesto.

**Dudas abiertas**: valores admitidos de sensibilidad y de «Formato» del visor (protocolos soportados: ¿Epson, CD5220…?).

---

## Correo-e (programa)

**Propósito.** Integración con el administrador de correo-e (doc 11).

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| publicar_por_omisión | enum | enviar por correo-e / guardar en disco (HTML) | — |
| preguntar_al_salir | bool | al salir con pendientes, ofrecer enviarlos (por omisión activo) | — |
| usar_correo_propio | bool | mensajes nuevos sin anexos por el administrador propio en vez del cliente de correo del sistema | — |

**Reglas de negocio**
1. Define qué hace el botón Publicar de las ventanas de listado.
2. Si se pregunta al salir y se acepta, el programa se cierra al terminar el envío; debe combinarse con «esperar confirmación del usuario» del administrador.
3. Los mensajes con anexos generados por el programa siempre usan el administrador, sea cual sea la opción 3.

**Mejoras para Factora**: abrir `mailto:` con el cliente del sistema como alternativa; recordatorio no bloqueante de pendientes.

---

## Certificado de usuario (programa)

**Propósito.** Certificado digital que identifica al usuario como registrado y con servicio de registro telemático de facturas activo.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| certificado | PKCS#12 (.pfx/.p12) | con clave privada | — |
| detalles | solo lectura | titular, emisor, validez… | — |

**Reglas de negocio**
1. Solo se aceptan `.pfx`/`.p12` exportados con clave privada.
2. «Activar otro certificado» sustituye al activo o activa el primero.
3. Puede ser el mismo certificado que el de facturas de la empresa.

**Mejoras para Factora**: no aplica el concepto de «usuario registrado»; solo certificados por empresa, guardados cifrados; aviso de caducidad.

**Dudas abiertas**: qué servicio concreto de «Registro Telemático» es (probable servicio propio del fabricante para remisión Veri\*factu).

---

## Funcionamiento (empresa activa)

**Propósito.** Reglas de negocio configurables por empresa.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| borrar_plazos_pagados | bool (omisión: no) | al marcar pagado el último plazo, borrar todos los plazos del documento | — |
| actualizar_precio_compra | bool | gastos y pedidos actualizan el precio de compra del artículo | — |
| aviso_rotura_stock | bool | avisar al vender más cantidad que la existente | — |
| ajustar_iva_tiques | bool (omisión: sí) | ajustar el IVA de tiques con IVA incluido para cuadrar el total | — |
| concatenar_comentarios | bool (omisión: sí desde 5.3.6) | las líneas de comentario se unen con la siguiente al imprimir | — |
| descuento_cliente_en | enum | descuento general del documento / descuento de cada línea | — |
| texto_copia, texto_duplicado | texto | textos del campo COPIA/DUPLICADO | — |
| limitar_tiques_3000 | bool (omisión: sí) | impedir tiques de más de 3.000 € | — |
| aviso_albaranes_dias | bool + entero | avisar de albaranes sin facturar con X días de antelación al límite de un mes | — |
| sufijo_recibos | texto | sufijo de la empresa en ficheros de recibos bancarios | — |
| clave_empresa | texto | clave de acceso a la empresa (crear/modificar/eliminar dejando en blanco) | `Empresa._bf` CLAVE |

**Reglas de negocio**
1. Por omisión los plazos se conservan aunque el documento esté pagado (permite listar plazos pagados). Si se activa el borrado, al marcar el último plazo como pagado desaparecen todos y se pierde el historial.
2. Actualización de precios: solo precio de compra y los precios de venta calculados por margen sobre el de compra; ningún otro dato del artículo. En pedidos, solo cuando el pedido está recibido o se convierte en factura.
3. Aviso de rotura: mensaje al intentar vender más unidades de las disponibles (no bloquea).
4. Ajuste de IVA en tiques: con precios IVA incluido, se permite que la cuota de IVA no sea exactamente base×tipo para que base + IVA = total introducido. Es solo un ajuste de presentación (pantalla e impresión), no altera datos almacenados; cambiar la opción cambia cómo se ven los tiques existentes. En facturas nunca se aplica: facturar un tique de 7,00 € IVA incl. puede dar 6,99 €.
5. Concatenar comentarios: una línea sin precio unitario (comentario) se une con la siguiente (nunca con la anterior), sea comentario o línea valorada, formando un párrafo. Al llegar al máximo de 100 caracteres al editar, la última palabra pasa automáticamente a una línea nueva.
6. Descuento del cliente: o va al campo Descuento general del documento o al Dto. de cada línea; en este último caso, si el artículo tiene descuento propio, prevalece el del artículo.
7. COPIA/DUPLICADO: textos configurables; el campo queda vacío en originales y en correo-e.
8. Límite de tiques: con la casilla activa no se permite guardar un tique de importe superior a 3.000 €.
9. Aviso de albaranes: la comprobación se hace al seleccionar la empresa y muestra una ventana con los albaranes sin facturar próximos al mes.
10. Sufijo: solo cambiarlo si lo exige el banco.
11. Clave: se pide al abrir la empresa; dejar en blanco la elimina; solo se guarda al aceptar la configuración.

**Mejoras para Factora**
- Ajuste de IVA en tiques: aplicar el método de cálculo por total con IVA incluido conforme a Veri\*factu (cuota = total − base, base redondeada), almacenando los importes reales, no como truco de presentación.
- Límite de factura simplificada parametrizable (3.000 € general; 400 € en ciertos supuestos).
- Plazo de facturación de albaranes según normativa vigente (hasta el día 16 del mes siguiente) en lugar de «un mes».
- Clave de empresa → usuarios y permisos; base de datos opcionalmente cifrada.
- Descripciones de línea multilínea nativas (sin límite de 100 caracteres), haciendo innecesaria la concatenación.

**Dudas abiertas**
- Si el límite de 3.000 € es sobre total con IVA.
- Valor por omisión de «X días» y si cuenta días naturales.
- Algoritmo exacto del ajuste de IVA (qué céntimo se mueve, si se reparte entre tipos).

---

## Listas (empresa activa)

**Propósito.** Valores sugeridos en desplegables.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| familias | lista de textos | sugerencias del campo Familia de artículos y filtros de listados | `Articulo._bf` FAMILIA C14 |
| formas_pago | lista de textos | sugerencias del campo Forma de pago | FORMAPAGO C20 en documentos, clientes, proveedores |
| rutas | lista de textos | rutas de clientes | `Cliente._bf` RUTA C20 |
| conceptos_bancarios | lista de textos | conceptos sugeridos en Bancos | `Bancos._bf` CONCEPTO C36 |

**Reglas de negocio**
1. Un elemento por línea (`Intro` añade otro).
2. Las listas son sugerencias: se pueden usar valores no listados.
3. Familias: solo se guardan los 14 primeros caracteres; dos familias que coincidan en esos 14 se consideran la misma.
4. Forma de pago con una o más cifras = pago aplazado; cada cifra son días de vencimiento («30/60/90» y «30, 60, 90 días» son equivalentes, tres plazos).
5. Cualquier múltiplo de 30 se interpreta como meses naturales (30 = 1 mes, 60 = 2 meses…), sea cual sea la duración del mes.
6. Si el texto contiene «mes», la cifra indica número de mensualidades («3 meses» = 30/60/90).
7. Cifras no múltiplo de 30 son días naturales («15 días»).
8. Sin cifras = pago al contado (un solo vencimiento en la fecha).

**Resolución en Factora**: tabla `formas_pago` (nombre único sin distinguir mayúsculas + vencimientos
en días o meses naturales) creada con las nueve formas de FactuCont; al crear una sin vencimientos
se interpretan del nombre con las reglas 4–8 (`listas::interpretar`; «N meses» con una sola cifra =
N mensualidades). Familias y rutas: tabla `listas`, sin vacíos ni repetidos, hasta 40 caracteres
(sin el corte a 14 de FactuCont).

**Mejoras para Factora**: formas de pago como entidad estructurada (nº plazos, días/meses, día fijo de pago, % por plazo, medio de pago SEPA/transferencia/efectivo) manteniendo un parser del texto original para importar.

**Dudas abiertas**: interacción con DIASPAGO (días fijos de pago del cliente, `Cliente._bf` DIASPAGO C10); qué pasa con «3 meses» más otras cifras.

---

## Epígrafes (empresa activa)

**Propósito.** Renombrar los diez epígrafes de gasto.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| epigrafe1..10 | texto ≤25 | nombre personalizado; vacío = nombre por omisión | `Empresa._bf` EPIGRAFE1..EPIGRAFE10 |

**Reglas de negocio**
1. Casilla vacía = texto por omisión del epígrafe.
2. Gastos, pedidos y proveedores guardan la posición del epígrafe, no su nombre; renombrar reasigna todos los registros de esa posición.

**Mejoras para Factora**: epígrafes como tabla con id estable, ilimitados, con mapeo a casillas de modelos fiscales.

**Dudas abiertas**: nombres por omisión (en el capítulo del Editor de Gastos). El campo `EPIGRAFE N 1` en Gastos/Pedidos/Proveedores solo admite 0–9: ¿cómo se codifica el 10?

---

## Plazos y Cabeceras (empresa activa)

**Propósito.** Plantillas de texto para el concepto de los vencimientos y para los separadores al facturar varios documentos.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| texto_plazo | plantilla | `%1` = nº de plazo, `%2` = nº de documento | `Plazos._bf` CONCEPTO C30 |
| texto_cabecera | plantilla por tipo origen | `%1` = nº del documento origen, `%2` = fecha del documento origen | línea de comentario en `Conteni._bf` |

**Reglas de negocio**
1. La ventana muestra un ejemplo del resultado al escribir.
2. Las cabeceras se insertan como línea separadora al facturar albaranes, presupuestos o pedidos.

**Mejoras para Factora**: variables con nombre; además de la línea de texto, guardar el vínculo estructurado documento origen → línea.

**Dudas abiertas**: si hay una plantilla de cabecera distinta por tipo de documento origen y textos por omisión.

---

## Tallas y colores / Trazabilidad (empresa activa)

**Propósito.** Activar variantes (talla/color) o lotes, y mantener las listas de tallas y colores. Detalle en docs 14 y 15.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| usar_tallas | bool | | — |
| usar_colores | bool | | — |
| habilitar_trazabilidad | bool | bajo «Alimentación / Medicamentos» | — |
| tallas | lista (≤4 caracteres) | | — |
| colores | lista (nombre + muestra) | | — |

**Reglas de negocio**
1. Tallas y colores se pueden combinar entre sí, pero son incompatibles con trazabilidad.
2. Activar/desactivar reestructura la base de datos al pulsar Aceptar; es irreversible y se recomienda copia previa.

---

## Certificado de facturas (empresa activa)

**Propósito.** Certificado con el que se firman los PDF y se realiza el registro Veri\*factu de la empresa.

**Datos**

| campo | tipo | descripción | origen |
|---|---|---|---|
| certificado | PKCS#12 con clave privada | firma PDF y Veri\*factu | — |
| tipo_impuesto_verifactu | enum | IVA / IPSI / IGIC / Otros / Exento de Veri\*factu | — |
| firma_visible | bool | anotación visible de firma en el PDF | — |
| posición_firma | enum | ubicación de la anotación | — |

**Reglas de negocio**
1. Solo `.pfx`/`.p12` con clave privada.
2. «Exento de Veri\*factu» solo cuando legalmente proceda.
3. La anotación visible no añade valor jurídico a la firma.
4. Puede ser el mismo que el certificado de usuario.

**Mejoras para Factora**: certificado guardado cifrado o referencia al almacén del sistema; soporte de representante/apoderado; elección SIF Veri\*factu vs. no-Veri\*factu explícita en el alta de empresa.

**Dudas abiertas**: posiciones disponibles para la firma visible; si se firma también el PDF impreso o solo el enviado.
