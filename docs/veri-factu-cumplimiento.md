# Factora y VERI*FACTU: qué se exige y qué cumple hoy

Estado a 22/10/2026. Fuentes: Real Decreto 1007/2023 (RD), Orden HAC/1177/2024 (Orden), documentos
técnicos de la AEAT (descripción del servicio web v1.0.3, huella v0.1.2, QR v0.5.0, preguntas
frecuentes de desarrolladores de 04/12/2025). **No es asesoramiento jurídico**: antes de vender
conviene que lo revise un asesor.

## Qué modalidad

Factora se declara **solo VERI\*FACTU** (declaración responsable, apartado 1.e = S): remite los
registros a la AEAT y no firma los registros ni lleva registro de eventos. Según el art. 3 de la
Orden, a los sistemas que funcionan como VERI\*FACTU **no les aplican** los arts. 6.b–f, 7.f, 7.h–j,
8 y 9 de la Orden (comprobación individual de huella y firma, firma electrónica, navegación por la
cadena, exportación y conservación, registro de eventos). Sí aplican el resto.

Condición para serlo (art. 16 RD): remitir los registros «de forma continuada, segura, correcta,
íntegra, automática, consecutiva, instantánea y fehaciente». **Factora ya envía solo, pero de forma
opcional y solo al entorno de pruebas**, así que todavía no es un sistema VERI\*FACTU a efectos
legales: tiene que ser obligatorio y apuntar a producción.

## Requisitos aplicables

| Requisito | Fuente | Estado |
|---|---|---|
| Registro de alta generado al expedir cada factura | RD 9 | ✅ La factura y su registro (alta, anulación o rectificativa) se guardan en una única transacción de la base de datos: o se guardan los dos o ninguno. El encadenamiento se calcula dentro de la transacción con el último registro firme, y la transacción toma el bloqueo de escritura antes, así que la aplicación y el servidor MCP emitiendo a la vez no bifurcan la cadena (probado) |
| Contenido y formato del registro de alta (XML, UTF-8, esquema oficial) | RD 10, Orden 10, anexo | ✅ Los mensajes validan contra los XSD oficiales (8 casos) y la AEAT los acepta. La causa de exención es siempre E1 (falta elegirla) |
| Registro de anulación | RD 11, Orden 11 | ✅ Probado con la AEAT |
| Huella SHA-256 con los campos y formato oficiales | RD 12, Orden 6.a y 13 | ✅ Coincide con los 3 ejemplos del documento técnico y la AEAT acepta los registros como «correctos» (no «aceptado con errores») |
| Cadena: cada registro lleva los datos del anterior; primero identificado; única cadena por obligado y sistema; incluye altas y anulaciones; fecha, hora y huso | Orden 7.a–e, 7.g | ✅ Una base de datos por empresa = una cadena por obligado. La AEAT acepta el encadenamiento |
| Inalterabilidad: registros de solo adición y correcciones con registros nuevos | RD 8.2.a | ✅ La base impide modificar y borrar registros; una factura emitida no se modifica ni se borra (rectificativa o anulación) |
| Reloj exacto (±1 minuto) | Orden 7.f | Usa el reloj del equipo; lo debe mantener el usuario. (No aplica a VERI\*FACTU) |
| Autenticación con certificado cualificado | Orden 5 | ✅ TLS mutuo con el certificado del obligado; exige que sea suyo y esté vigente. Si la empresa tiene un **representante** (gestoría), se exige el certificado del representante (de su NIF, vigente) |
| Formato del mensaje de remisión, hasta 1.000 registros por envío | Orden 16.1, anexo | ✅ |
| Control de flujo: esperar el tiempo que indique la AEAT (60 s al inicio) | Orden 16.2 | ✅ |
| Remisión automática, continuada e inmediata | RD 16, Orden 16 | 🟡 Hecho: un hilo en segundo plano da un paso cada 5 s **para todas las empresas** que tengan activado el envío (activable en Veri\*factu → Envío a la AEAT), cada una con su certificado y su espera. Falta hacerlo obligatorio y a producción, y que funcione con el programa cerrado |
| Envío por un representante (gestoría o asesor) | Descripción del servicio web (`Cabecera/Representante`, «solo en caso de que los registros hayan sido generados por un representante/asesor del obligado») | ✅ Por empresa se puede indicar un representante (nombre y NIF): el envío usa su certificado y el mensaje lleva `Representante` en la cabecera (validado contra el XSD de la AEAT). **No probado con la AEAT**: exige que la empresa haya dado apoderamiento o representación al representante (la interfaz lo avisa); sin él la AEAT rechaza el envío. Para remitir en nombre de clientes como empresa que comercializa el programa puede hacer falta el convenio de colaboración social (ver abajo) |
| Reintento al menos cada hora y aviso visible de cuántos registros faltan por remitir | Orden 16.4 | ✅ Reintenta a 1, 2, 4… minutos hasta cada hora; aviso rojo en todas las pantallas con el número de registros y el motivo |
| Marcar la incidencia técnica en los mensajes cuando la remisión se retrasa | Orden 16.4, anexo | ✅ `RemisionVoluntaria/Incidencia = S` tras un envío fallido (validado con el XSD) |
| Registros rechazados o aceptados con errores: subsanar y reenviar | Descripción del servicio web, apartado 9 | ✅ Aviso permanente y «Corregir…»: genera un registro nuevo (alta de subsanación, alta por rechazo, anulación por rechazo) encadenado al último y con la misma clave, sin tocar el original. Las anulaciones de facturas que la AEAT no tiene van como «sin registro previo». Validado contra los XSD; pendiente de probar con un rechazo real de la AEAT |
| Aviso de código seguro de verificación (CSV) | Orden 16.5 | ✅ Se guarda y se muestra |
| Mantener VERI\*FACTU hasta fin de año; renuncia con `FechaFinVeriFactu` | Orden 17 | 🟡 No hay renuncia (Factora solo funciona así) |
| QR: ISO/IEC 18004, nivel M, 30–40 mm, URL con nif, numserie, fecha e importe codificados | Orden 21 | ✅ 32 mm, nivel M, URL de la AEAT |
| QR al principio, centrado, con «QR tributario:» encima y «Factura verificable en la sede electrónica de la AEAT» debajo | Orden 20, QR v0.5.0 | ✅ Desde hoy (antes iba abajo y sin la frase). Una plantilla personalizada podría quitarlo |
| Declaración responsable: contenido, visible en el programa, entregable al cliente, conservar todas las versiones | RD 13, Orden 15 | 🟡 Borrador dentro del programa (Veri\*factu → Declaración responsable) y en PDF. Falta que el productor complete sus datos y la firme |
| Acceso disociado a la información tributaria | RD 8.4 | No se presume aplicable a VERI\*FACTU (art. 16.2 RD) |

## Lo que se ha comprobado con la AEAT

El 22/10/2026 se enviaron al entorno de pruebas (preproducción) tres registros (dos tiques y una
anulación encadenados) con una empresa de prueba: todos «correctos». Producción no se ha tocado y
está bloqueada en el código (`PRODUCCION_HABILITADA`).

## Antes de vender (orden sugerido)

1. Hacer obligatorio el envío automático y habilitar producción (solo tras probarlo con la AEAT, también el modo representante con un apoderamiento real).
2. Elegir la causa de exención.
3. Completar y firmar la declaración
   responsable: dirección, contacto, lugar y fecha. Publicarla en la web del producto y guardar la
   de cada versión (RD 13.3).
4. Si el producto lo comercializa una empresa: convenio de colaboración social con la AEAT si va a
   remitir en nombre de los clientes (preguntas frecuentes, apartado de colaboración social).

`REQUISITOS_PENDIENTES` en `crates/factora-core/src/declaracion.rs` es la lista viva: mientras no
esté vacía, la declaración sale como borrador.
