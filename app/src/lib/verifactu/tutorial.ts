// Tutorial de Veri*factu (F1). Explica qué es, cómo la cadena de huellas delata cualquier cambio
// en una factura ya registrada, verifica la cadena (solo lee), enseña el QR de la factura elegida
// y el envío a la AEAT: abre la ventana del mensaje (solo lectura) pero NUNCA envía nada ni abre
// la ventana de confirmación del envío. No crea ni cambia ningún registro. «Todas las empresas» solo
// consulta: el botón «Abrir» se explica pero no se pulsa, y el representante no se guarda.

import {
  abrirCon,
  campo,
  abrirDialogo,
  cerrarCon,
  cerrarDialogo,
  DIALOGO,
  elegirOpcion,
  marca,
  type DefinicionTutorial,
} from "../tutorial/tutorial.svelte";

const QR = "QR Veri*factu";

const VISTAS = marca("verifactu-vistas");
const MENSAJE = '[role="dialog"][aria-labelledby="mensaje-aeat-titulo"]';

const cerrarMensaje = () => cerrarCon(`${MENSAJE} header button[aria-label="Cerrar"]`, MENSAJE);

/** Deja la pantalla en la lista de registros, sin ventanas abiertas. */
async function enRegistros() {
  await cerrarMensaje();
  await elegirOpcion(VISTAS, "Registros");
  await cerrarDialogo();
}

/** Deja la pantalla en la vista de envío, sin ventanas abiertas. */
async function enEnvio() {
  await cerrarDialogo();
  await cerrarMensaje();
  await elegirOpcion(VISTAS, "Envío a la AEAT");
}

/** Deja la pantalla en la vista «Todas las empresas», sin ventanas abiertas. */
async function enEmpresas() {
  await cerrarDialogo();
  await cerrarMensaje();
  await elegirOpcion(VISTAS, "Todas las empresas");
}

/** Deja la pantalla en la vista de la declaración responsable. */
async function enDeclaracion() {
  await cerrarDialogo();
  await cerrarMensaje();
  await elegirOpcion(VISTAS, "Declaración responsable");
}

/** Abre la ventana del mensaje (solo lectura) si hay registros que enviar. */
async function abrirMensaje() {
  await enEnvio();
  const boton = document.querySelector<HTMLButtonElement>(marca("envio-ver-mensaje"));
  if (boton && !boton.disabled) await abrirCon(marca("envio-ver-mensaje"), MENSAJE);
}

/** Abre el QR del registro elegido si el botón está disponible (hay un alta elegida). */
async function abrirQr() {
  await enRegistros();
  const boton = document.querySelector<HTMLButtonElement>(marca("verifactu-qr"));
  if (boton && !boton.disabled) await abrirDialogo(marca("verifactu-qr"), QR);
}

export const tutorialVerifactu: DefinicionTutorial = {
  titulo: "Veri*factu",
  alSalir: enRegistros,
  pasos: [
    {
      antes: enRegistros,
      titulo: "¿Qué es Veri*factu?",
      texto: "Es el sistema que exige Hacienda a los programas de facturación para que las facturas no puedan alterarse ni borrarse a escondidas.\n\nCada vez que emites una factura o un tique, Factora crea un «registro de facturación» con sus datos principales. Esta pantalla te enseña esos registros. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: VISTAS,
      antes: enRegistros,
      titulo: "Las vistas",
      texto: "«Registros» es la lista de lo que Factora ha anotado en tu ordenador. «Envío a la AEAT» sirve para mandar esos registros a la Agencia Tributaria, de momento solo a su entorno de pruebas. «Todas las empresas» enseña cómo va ese envío en cada una de tus empresas, para quien lleva muchas. Y la «Declaración responsable» es el documento que acompaña al programa.\n\nConsulta con tu asesor qué te exige la ley según tu caso y sus plazos.",
    },
    {
      elemento: marca("verifactu-registros"),
      antes: enRegistros,
      titulo: "La lista de registros",
      texto: "Uno por cada factura o tique emitido («Alta») y otro por cada factura anulada («Anulación»), los más recientes primero. Si hay muchos, se cargan de 200 en 200: al llegar al final de la lista (o con «Ver más») se traen los anteriores.\n\nLa columna Tipo dice qué clase de factura es: F1 completa, F2 simplificada (tique), F3 factura que sustituye a tiques, y R1, R4 o R5 las rectificativas.",
    },
    {
      elemento: marca("verifactu-registros"),
      antes: enRegistros,
      titulo: "La huella",
      texto: "La huella es un código de 64 letras y números que se calcula con los datos del registro: tu NIF, el número de factura, la fecha, la cuota de IVA, el importe…\n\nFunciona como una huella dactilar: si cambiara un solo céntimo, la huella saldría completamente distinta. Por eso basta compararla para saber si algo se ha tocado.",
    },
    {
      elemento: marca("verifactu-detalle"),
      antes: enRegistros,
      titulo: "La cadena de huellas",
      texto: "Cada registro incluye en su cálculo la huella del registro anterior: es como una cadena en la que cada eslabón lleva una marca del anterior.\n\nSi alguien modificara una factura antigua, su huella cambiaría y ya no cuadraría con la que guarda el registro siguiente, y así hasta el final. Por eso una factura emitida no se cambia: si hay un error, se hace una rectificativa o se anula, y eso queda en un registro nuevo.",
    },
    {
      elemento: marca("verifactu-buscar"),
      antes: enRegistros,
      titulo: "Buscar un registro",
      texto: "Escribe parte del número de factura (por ejemplo, 2600017) o del importe (121,00) y la lista se queda con los registros que coinciden. Mientras escribes se espera un instante antes de buscar. La búsqueda la hace la base de datos, así que va igual de rápido con miles de registros.",
    },
    {
      elemento: marca("verifactu-estado"),
      antes: enRegistros,
      titulo: "Filtrar por lo que dice la AEAT",
      texto: "«Pendientes» son los que aún no se han enviado; «Aceptados», «Con errores» y «Rechazados» son la respuesta de la AEAT (entorno de pruebas). Se puede combinar con la búsqueda y las fechas. «Quitar filtros» (aparece cuando hay alguno) vuelve a verlo todo.",
    },
    {
      elemento: "#verifactu-desde",
      antes: enRegistros,
      titulo: "Desde y hasta",
      texto: "Para ver solo los registros de unas fechas (por ejemplo, un trimestre). Al entrar se ve el ejercicio de la empresa, para que la lista no crezca sin parar con los años; vacía las dos fechas para verlo todo. Solo cambia lo que se ve.",
    },
    {
      elemento: marca("verifactu-recuento"),
      antes: enRegistros,
      titulo: "Recuento",
      texto: "Cuántos registros cumplen el filtro y cuántos están cargados («200 de 1.534 registros»).",
    },
    {
      elemento: marca("verifactu-verificar"),
      antes: enRegistros,
      clic: true,
      titulo: "Verificar la cadena",
      texto: "Vuelve a calcular la huella de todos los registros, desde el primero, y comprueba que cada uno enlaza con el anterior. Solo lee: no cambia nada. Atajo: F5.\n\nPulsa «Hazlo por mí» y la compruebo.",
    },
    {
      elemento: marca("verifactu-resultado"),
      antes: enRegistros,
      titulo: "El resultado",
      texto: "Si todo cuadra verás «Cadena íntegra» en verde. Si algún registro se hubiera alterado por fuera de Factora, aparecería marcado en rojo.",
    },
    {
      elemento: marca("verifactu-qr"),
      antes: enRegistros,
      clic: true,
      titulo: "El código QR",
      texto: "Cada factura impresa lleva un código QR con la dirección de la web de la AEAT donde se puede cotejar: tu NIF, el número, la fecha y el importe. Elige un registro de alta y pulsa aquí (o Intro) para verlo.\n\nSi hay uno elegido, lo abro yo.",
    },
    {
      elemento: DIALOGO,
      antes: abrirQr,
      titulo: "QR de la factura",
      texto: "Este es el mismo código que sale en la factura impresa. Debajo tienes la dirección que contiene. Su web solo encontrará la factura cuando el registro esté enviado a la AEAT (en producción).",
    },
    {
      elemento: `${DIALOGO} footer .boton-primario`,
      antes: abrirQr,
      clic: true,
      titulo: "Cerrar",
      texto: "Cierra el QR (también con Esc).",
    },
    // --- Envío a la AEAT ---
    {
      elemento: marca("envio-aviso"),
      antes: enEnvio,
      titulo: "Envío a la AEAT",
      texto: "Aquí mandas los registros a la Agencia Tributaria por internet, firmando la conexión con tu certificado digital. De momento solo funciona con su entorno de pruebas: un servidor igual que el real pero sin efectos fiscales, pensado para comprobar que todo va bien. El envío a producción no está habilitado en esta versión.",
    },
    {
      elemento: marca("envio-resumen"),
      antes: enEnvio,
      titulo: "Cómo estás",
      texto: "Cuántos registros están pendientes de enviar, cuánto falta para poder enviar otra vez (la AEAT pide esperar entre envíos) y qué certificado usa esta empresa (o su representante, si lo tiene). Si no tiene, elígelo en Utilidades → Certificados.",
    },
    {
      elemento: marca("envio-representante"),
      antes: enEnvio,
      titulo: "Represento a esta empresa",
      texto: "Para gestorías y asesores. Si envías los registros de tus clientes con TU certificado y no con el de cada empresa, marca esta casilla y escribe tu nombre o razón social y tu NIF. A partir de ahí Factora usa tu certificado (tiene que ser el de ese NIF y estar vigente) y declara en el mensaje a la AEAT que los envía un representante.\n\nSe guarda con «Guardar representante»; «Quitar representante» vuelve a usar el certificado de la empresa. Este tutorial no guarda nada.",
    },
    {
      elemento: marca("envio-representante-aviso"),
      antes: enEnvio,
      titulo: "Hace falta apoderamiento",
      texto: "Factora no puede comprobar si tienes permiso. Para enviar en nombre de una empresa, ella tiene que haberte dado apoderamiento o representación ante la AEAT (por ejemplo, a través de la colaboración social). Si no lo tienes, la AEAT rechazará los envíos. Consúltalo con tu asesor.",
    },
    {
      elemento: marca("envio-automatico"),
      antes: enEnvio,
      titulo: "Envío automático",
      texto: "Si lo enciendes en una empresa, Factora manda solo sus registros a la AEAT en cuanto se puede, sin que tengas que hacer nada. Funciona con TODAS las empresas que lo tengan encendido, estén abiertas o no, mientras Factora esté en marcha: cada una con su propio certificado (o el de su representante) y su propia espera. Respeta la espera que pide la AEAT entre envíos y, si algo falla (sin internet, por ejemplo), lo reintenta con esperas cada vez mayores, hasta cada hora, y lo marca como incidencia. Necesita que la contraseña del certificado esté recordada.\n\nSi la empresa abierta tiene registros sin enviar por una incidencia o un problema con el certificado, verás un aviso rojo arriba, en todas las pantallas. Del resto de empresas se ocupa la vista «Todas las empresas».",
    },
    {
      elemento: marca("envio-automatico-estado"),
      antes: enEnvio,
      titulo: "Cómo va",
      texto: "Aquí ves qué hace ahora con esta empresa: si está al día, cuánto falta para el siguiente envío o por qué no puede enviar solo.\n\nSi el certificado ha caducado o caduca en menos de 30 días, además verás un aviso permanente arriba, en todas las pantallas, con un enlace a Utilidades → Certificados.",
    },
    {
      elemento: marca("envio-ver-mensaje"),
      antes: enEnvio,
      titulo: "Ver el mensaje",
      texto: "Enseña el mensaje exacto que se enviaría, en formato XML. Es solo para mirar: no envía nada ni usa el certificado.",
    },
    {
      elemento: marca("mensaje-xml"),
      antes: abrirMensaje,
      titulo: "El mensaje",
      texto: "Cada registro lleva los datos de la factura, el desglose del IVA, quién eres tú, el programa que la generó, su huella y la del registro anterior. Los importes y las fechas van como pide la AEAT.",
    },
    {
      elemento: marca("envio-enviar"),
      antes: enEnvio,
      titulo: "Enviar a la AEAT (pruebas)",
      texto: "Manda los pendientes. Antes te enseña un resumen y, si la contraseña del certificado no está recordada, te la pide. La AEAT contesta registro por registro: aceptado, aceptado con errores o rechazado. Lo ya aceptado no se vuelve a enviar.\n\nEste tutorial no lo pulsa: no queremos enviar nada de demostración.",
    },
    {
      elemento: marca("envio-problemas"),
      antes: enEnvio,
      titulo: "Registros que la AEAT devuelve",
      texto: "Si la AEAT rechaza un registro o lo acepta con errores, aparece aquí con el código y el motivo (y un aviso rojo en todas las pantallas). «Corregir…» crea un registro nuevo, con la misma factura y los datos arreglados (el destinatario o la descripción), que queda pendiente de enviar; el original no se toca. Si la factura misma estaba mal, hace falta una rectificativa.\n\nSi no ves este bloque, es que la AEAT no ha devuelto nada.",
    },
    {
      elemento: marca("envio-historial"),
      antes: enEnvio,
      titulo: "Envíos hechos",
      texto: "Cada envío con su estado, el CSV (el código con el que la AEAT lo identifica) y el error, si lo hubo. Si no hubo respuesta (por ejemplo, sin internet), el envío queda anotado y los registros siguen pendientes.\n\nSe ven los 50 más recientes: «Ver más» (debajo de la lista) trae los anteriores, y los botones de arriba filtran por estado (correctos, parciales, rechazados o sin respuesta).",
    },
    {
      elemento: marca("verifactu-columna-aeat"),
      antes: enRegistros,
      titulo: "La columna AEAT",
      texto: "En la lista de registros, esta columna dice qué ha contestado la AEAT de cada uno: «Pendiente» si aún no se ha enviado, «Aceptado», «Con errores» o «Rechazado». Pasa el ratón por encima para ver el motivo. Con los botones de estado de arriba puedes ver solo los de un estado.",
    },
    // --- Todas las empresas ---
    {
      elemento: marca("todas-tabla"),
      antes: enEmpresas,
      titulo: "Todas las empresas",
      texto: "Una fila por empresa con cómo va su envío a la AEAT (pruebas). Sirve para ver de un vistazo cuáles tienen registros sin enviar, cuáles ha rechazado la AEAT y cuáles tienen un problema con el certificado, sin ir abriéndolas una a una. Solo consulta: no envía nada ni cambia la empresa que tienes abierta. Se actualiza sola cada pocos segundos.",
    },
    {
      elemento: marca("todas-buscar"),
      antes: enEmpresas,
      titulo: "Buscar una empresa",
      texto: "Escribe parte del nombre, del código o del NIF y la lista se queda con las que coinciden, como en el buscador de empresas. Intro abre la primera y Esc borra lo escrito.",
    },
    {
      elemento: marca("todas-filtro"),
      antes: enEmpresas,
      titulo: "Solo con problemas",
      texto: "Deja solo las empresas que necesitan atención: registros rechazados por la AEAT, una incidencia en el envío, el envío bloqueado, un certificado caducado o de otra persona, o una empresa que no se ha podido leer. Con 200 empresas es la forma rápida de ver qué toca hoy.",
    },
    {
      elemento: marca("todas-recuento"),
      antes: enEmpresas,
      titulo: "El recuento",
      texto: "Cuántas empresas se ven de las que hay, y cuántas tienen problemas en total.",
    },
    {
      elemento: marca("todas-col-empresa"),
      antes: enEmpresas,
      titulo: "Ordenar",
      texto: "Pulsa el título de una columna para ordenar por ella (otra vez, para invertir el orden): por empresa, por registros pendientes, por los que hay que corregir o por envío, que pone arriba lo más urgente.",
    },
    {
      elemento: marca("todas-col-pendientes"),
      antes: enEmpresas,
      titulo: "Pendientes y por corregir",
      texto: "«Pendientes» son los registros que todavía no están en la AEAT. «Por corregir» son los que la AEAT rechazó o aceptó con errores y siguen sin arreglar; se corrigen abriendo la empresa.",
    },
    {
      elemento: marca("todas-col-envio"),
      antes: enEmpresas,
      titulo: "El envío de cada empresa",
      texto: "«Al día», «Enviará en…» (esperando el turno que pide la AEAT), «Apagado» (el envío automático no está encendido en esa empresa), «Incidencia» (los últimos envíos han fallado y se reintentan) o «No puede enviar solo» (falta el certificado o su contraseña). Pasa el ratón por encima para ver el motivo.",
    },
    {
      elemento: marca("todas-col-certificado"),
      antes: enEmpresas,
      titulo: "El certificado",
      texto: "Cómo está el certificado con el que enviaría esa empresa: el suyo o el de su representante. Avisa si caduca pronto, si está caducado, si no es de quien debe ser o si falta la contraseña recordada.",
    },
    {
      elemento: marca("todas-col-respuesta"),
      antes: enEmpresas,
      titulo: "Última respuesta",
      texto: "Cuándo fue el último envío de esa empresa y qué contestó la AEAT: correcto, parcial, rechazado o sin respuesta.",
    },
    {
      elemento: marca("todas-abrir"),
      antes: enEmpresas,
      titulo: "Abrir la empresa",
      texto: "Cambia a esa empresa (también con doble clic en la fila) y la deja en su pantalla «Envío a la AEAT», donde puedes corregir los registros devueltos o revisar el certificado. Este tutorial no la pulsa.",
    },
    {
      elemento: marca("todas-actualizar"),
      antes: enEmpresas,
      titulo: "Actualizar",
      texto: "Vuelve a mirar todas las empresas ahora mismo. Con muchas empresas tarda unos segundos, porque hay que leer cada una.",
    },
    // --- Declaración responsable ---
    {
      elemento: marca("declaracion-texto"),
      antes: enDeclaracion,
      titulo: "Declaración responsable",
      texto: "La ley obliga a quien fabrica un programa de facturación a declarar por escrito que cumple la normativa, y a que esa declaración se pueda ver dentro del propio programa. Es esta: el nombre y la versión de Factora, quién lo produce, cómo se usa y cómo cumple lo que exige la Agencia Tributaria.",
    },
    {
      elemento: marca("declaracion-borrador"),
      antes: enDeclaracion,
      titulo: "Mientras sea un borrador",
      texto: "Si faltan datos del productor o requisitos por cumplir, aquí se dice claramente y la declaración no debe firmarse ni publicarse. Es una advertencia para quien fabrica Factora; tú, como usuario, no tienes que hacer nada.",
    },
    {
      elemento: marca("declaracion-acciones"),
      antes: enDeclaracion,
      titulo: "Guardarla",
      texto: "Puedes guardarla en PDF o en texto, para tenerla o enseñársela a tu asesor o a la Agencia Tributaria si te la piden.",
    },
    {
      elemento: marca("atajos"),
      antes: enRegistros,
      titulo: "Atajos de teclado",
      texto: "↑ y ↓ recorren los registros (al pasar del último cargado se traen más), Intro muestra el QR y F5 verifica la cadena.",
    },
    {
      antes: enRegistros,
      titulo: "¡Listo!",
      texto: "Ya sabes qué es Veri*factu, cómo comprobar que tus registros están intactos, cómo enviarlos a la AEAT (pruebas) y, si llevas muchas empresas, cómo ver el envío de todas a la vez. Los registros se crean solos al emitir cada factura.",
    },
  ],
};

// --- Tutoriales de las ventanas (se abren con F1 cuando la ventana está a la vista). Solo explican:
// no envían, no corrigen y no tocan la configuración. ---

const ENVIO = '[role="dialog"][aria-labelledby="envio-aeat-titulo"]';
const SUBSANAR = '[role="dialog"][aria-labelledby="subsanar-titulo"]';
const AUTOMATICO = '[role="dialog"][aria-labelledby="envio-automatico-confirmar-titulo"]';

export const tutorialDialogoEnvioAeat: DefinicionTutorial = {
  titulo: "Enviar a la AEAT",
  pasos: [
    {
      elemento: ENVIO,
      titulo: "Enviar los registros a la AEAT",
      texto:
        "Esta ventana manda de verdad los registros pendientes al entorno de pruebas de la Agencia Tributaria, con tu certificado. En ese entorno no hay efectos fiscales, pero la AEAT recibe los datos de tus facturas.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: `${ENVIO} dl`,
      titulo: "Qué se va a enviar",
      texto: "Cuántos registros, con qué certificado y a qué servidor. Compruébalo antes de seguir.",
    },
    {
      elemento: campo("envio-clave"),
      titulo: "La contraseña",
      texto: "Solo se pide si no la has recordado en el llavero. Se usa para abrir el certificado y no se guarda.",
    },
    {
      elemento: marca("envio-confirmar"),
      titulo: "Enviar",
      texto: "Envía (también con Ctrl+Intro). La AEAT contesta registro por registro y lo verás en la pantalla. Este tutorial no lo pulsa.",
    },
    {
      elemento: marca("envio-cancelar"),
      titulo: "Cancelar",
      texto: "Cierra la ventana sin enviar nada (también con Esc).",
    },
  ],
};

export const tutorialDialogoMensajeAeat: DefinicionTutorial = {
  titulo: "Mensaje para la AEAT",
  pasos: [
    {
      elemento: marca("mensaje-xml"),
      titulo: "El mensaje exacto",
      texto:
        "Es el XML que se enviaría, con sangría para que se lea mejor (al enviarlo va sin ella). Cada registro lleva los datos de la factura, el desglose del IVA, quién eres tú, el programa, su huella y la del registro anterior.\n\nEs solo para mirar: esta ventana no envía nada ni usa el certificado. Esc la cierra.",
    },
  ],
};

export const tutorialDialogoSubsanar: DefinicionTutorial = {
  titulo: "Corregir un registro",
  pasos: [
    {
      elemento: SUBSANAR,
      titulo: "Corregir y reenviar",
      texto: "La AEAT ha devuelto este registro. Aquí lo arreglas para volver a mandarlo. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("subsanar-error"),
      titulo: "Qué ha dicho la AEAT",
      texto: "El código y el motivo del error: si rechazó el registro o lo aceptó con errores. Con eso sabes qué arreglar.",
    },
    {
      elemento: marca("subsanar-campos"),
      titulo: "Lo que puedes corregir",
      texto:
        "El nombre y el NIF del destinatario y la descripción de la operación. Es lo que suele fallar. Lo corriges en el registro, no en la factura impresa: si la factura misma está mal, hace falta una rectificativa.",
    },
    {
      elemento: marca("subsanar-confirmar"),
      titulo: "Corregir",
      texto:
        "Crea un registro nuevo, con la misma factura y los datos arreglados, encadenado al último. El original no se toca y el nuevo queda pendiente de enviar: lo manda el envío automático o tú con «Enviar a la AEAT». Este tutorial no lo pulsa.",
    },
  ],
};

export const tutorialDialogoEnvioAutomatico: DefinicionTutorial = {
  titulo: "Envío automático",
  pasos: [
    {
      elemento: AUTOMATICO,
      titulo: "Encender o apagar el envío automático",
      texto:
        "Encendido, Factora manda solo los registros a la AEAT (pruebas) con el certificado de la empresa. Te dice cuántos pendientes hay y que la AEAT recibirá los datos de tus facturas.\n\nApagado, los registros nuevos se quedan esperando hasta que los envíes tú. Esc cierra sin cambiar nada.",
    },
  ],
};
