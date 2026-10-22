// Tutorial de Correo (F1). Explica la bandeja de salida, escribe un mensaje de ejemplo que se
// cancela sin dejarlo en la bandeja y abre las plantillas y la configuración solo para enseñarlas:
// se cierran sin guardar. Enviar y borrar únicamente se señalan.

import {
  abrirDialogo,
  campo,
  cerrarDialogo,
  DIALOGO,
  marca,
  type DefinicionTutorial,
  type Paso,
} from "../tutorial/tutorial.svelte";

const REDACTAR = "Nuevo mensaje";
const PLANTILLAS = "Plantillas de correo";
const CONFIGURACION = "Configuración del correo";

const abrir = (boton: string, titulo: string) => () => abrirDialogo(marca(boton), titulo);
const con = (antes: () => Promise<void>, pasos: Paso[]): Paso[] => pasos.map((p) => ({ ...p, antes }));

export const tutorialCorreo: DefinicionTutorial = {
  titulo: "Correo",
  alSalir: cerrarDialogo,
  pasos: [
    {
      antes: cerrarDialogo,
      titulo: "Bienvenido a Correo",
      texto: "Desde Factora puedes mandar tus facturas y presupuestos por correo electrónico sin salir del programa.\n\nLos mensajes no se envían en el momento: esperan aquí, en la bandeja de salida, hasta que pulses «Enviar pendientes». Así puedes repasarlos antes. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    ...con(cerrarDialogo, [
      {
        elemento: marca("correo-mensajes"),
        titulo: "La bandeja de salida",
        texto: "Cada fila es un mensaje: su estado, a quién va, el asunto, cuántos ficheros adjuntos lleva (el clip) y la fecha.\n\nPara mandar una factura, ábrela en su pantalla y usa Salida → Enviar por correo: aquí aparecerá un mensaje con la factura en PDF adjunta.",
      },
      {
        elemento: marca("correo-bandeja"),
        titulo: "Filtrar por estado",
        texto: "• Pendientes: aún no se han enviado.\n• Enviados: ya salieron.\n• Con error: se intentaron enviar y algo falló (una dirección mal escrita, el servidor no responde…).\n• Todos: los ves todos juntos.",
      },
      {
        elemento: marca("correo-buscar"),
        titulo: "Buscar un mensaje",
        texto: "Escribe parte de una dirección de correo o del asunto («lopez», «factura 2600017») y la bandeja se queda con los mensajes que coinciden, tanto en «Para» como en la copia. Se combina con el filtro de estado. Vacíalo para verlos todos.",
      },
      {
        elemento: marca("correo-recuento"),
        titulo: "Recuento",
        texto: "Cuántos mensajes hay en la vista y cuántos quedan por enviar.",
      },
      {
        elemento: marca("correo-detalle"),
        titulo: "El mensaje elegido",
        texto: "Aquí lees el mensaje completo: asunto, destinatarios, texto y adjuntos. Si falló al enviarse, verás en rojo el motivo. Muévete entre mensajes con ↑ y ↓.",
      },
      {
        elemento: marca("correo-borrar"),
        titulo: "Borrar",
        texto: "Quita el mensaje de la bandeja tras pedirte confirmación. No afecta a la factura: puedes volver a enviarla cuando quieras. Atajo: Supr.",
      },
      {
        elemento: marca("correo-redactar"),
        clic: true,
        titulo: "Redactar",
        texto: "Escribe un mensaje libre, sin documento adjunto (para avisar de unas vacaciones, por ejemplo). Atajo: Ins.\n\nPulsa «Hazlo por mí» y escribo uno de ejemplo, que no se guardará.",
      },
    ]),
    ...con(abrir("correo-redactar", REDACTAR), [
      {
        elemento: campo("redactar-para"),
        titulo: "Para",
        texto: "La dirección de correo del destinatario. Si son varias, sepáralas con comas.",
        escribir: "pedidos@ferreterialopez.es",
      },
      {
        elemento: campo("redactar-cc"),
        titulo: "Copia (CC)",
        texto: "Personas que reciben una copia del mensaje, por ejemplo tu asesor. Es opcional.",
      },
      {
        elemento: campo("redactar-asunto"),
        titulo: "Asunto",
        texto: "El título que verá el destinatario en su bandeja de entrada. Es obligatorio.",
        escribir: "Cerrado por vacaciones",
      },
      {
        elemento: campo("redactar-cuerpo"),
        titulo: "Mensaje",
        texto: "El texto del correo. Tu firma, si la has configurado, se añade sola al final al enviarlo.",
        escribir: "Hola:\nDel 1 al 15 de agosto la tienda estará cerrada.\nUn saludo.",
      },
      {
        elemento: `${DIALOGO} footer .boton-primario`,
        titulo: "Dejar en la bandeja",
        texto: "Guarda el mensaje como pendiente en la bandeja de salida (también con Ctrl+Intro). Todavía no se envía: eso lo hace «Enviar pendientes».",
      },
      {
        elemento: `${DIALOGO} footer button:first-child`,
        clic: true,
        titulo: "Cancelar",
        texto: "Cierra sin guardar el mensaje (también con Esc). Como era un ejemplo, lo cancelamos.",
      },
    ]),
    {
      elemento: marca("correo-plantillas"),
      antes: cerrarDialogo,
      clic: true,
      titulo: "Plantillas",
      texto: "Cuando envías una factura, Factora escribe el asunto y el texto por ti a partir de una plantilla. Aquí las adaptas a tu gusto.\n\nLa abro para que la veas.",
    },
    ...con(abrir("correo-plantillas", PLANTILLAS), [
      {
        elemento: "#plantilla-tipo",
        titulo: "Documento",
        texto: "Cada tipo de documento (factura, presupuesto, albarán…) tiene su propia plantilla. Elige aquí cuál quieres ver o cambiar.",
      },
      {
        elemento: campo("plantilla-asunto"),
        titulo: "Asunto",
        texto: "El asunto de los correos de ese tipo de documento.",
      },
      {
        elemento: campo("plantilla-cuerpo"),
        titulo: "Mensaje",
        texto: "El texto que acompaña al documento adjunto.",
      },
      {
        elemento: marca("correo-campos"),
        titulo: "Campos que se rellenan solos",
        texto: "Las palabras entre llaves se cambian por los datos de cada documento al enviarlo. Por ejemplo, «Le adjuntamos la factura {numero} por {total}» llegará como «Le adjuntamos la factura 2600015 por 121,00 €».",
      },
      {
        elemento: `${DIALOGO} footer`,
        titulo: "Guardar o restablecer",
        texto: "Guardar conserva tus cambios para ese tipo de documento; Restablecer vuelve al texto que trae Factora. Ahora la cerramos sin tocar nada.",
      },
    ]),
    {
      elemento: marca("correo-configuracion"),
      antes: cerrarDialogo,
      clic: true,
      titulo: "Configuración",
      texto: "Antes de enviar nada hay que decirle a Factora cómo hacerlo. La abro para enseñártela; no se guardará ningún cambio.",
    },
    ...con(abrir("correo-configuracion", CONFIGURACION), [
      {
        elemento: marca("correo-modo"),
        titulo: "Cómo se envía",
        texto: "• Servidor SMTP: Factora envía el correo directamente con tu cuenta (Gmail, Outlook, la de tu dominio…).\n• Guardar en una carpeta: cada mensaje se guarda como fichero .eml en una carpeta, y tú lo abres y lo envías con tu programa de correo de siempre.",
      },
      {
        elemento: campo("correo-servidor"),
        titulo: "Servidor",
        texto: "La dirección del servidor de salida de tu correo, del tipo smtp.tuproveedor.es. Te la da tu proveedor de correo; suele estar en su página de ayuda.",
      },
      {
        elemento: campo("correo-puerto"),
        titulo: "Puerto",
        texto: "El número de «puerta» por la que se conecta. Lo normal es 587 (o 465); te lo indica tu proveedor junto al servidor.",
      },
      {
        elemento: "#correo-seguridad",
        titulo: "Seguridad",
        texto: "Cómo se protege la conexión. Elige la que diga tu proveedor: STARTTLS va con el puerto 587 y TLS con el 465. «Sin cifrar» es solo para servidores dentro de tu propia red.",
      },
      {
        elemento: campo("correo-usuario"),
        titulo: "Usuario",
        texto: "El nombre con el que entras en tu correo; casi siempre es tu propia dirección.",
      },
      {
        elemento: campo("correo-contrasena"),
        titulo: "Contraseña",
        texto: "La contraseña de tu correo. Algunos proveedores (como Gmail) piden crear una «contraseña de aplicación» especial para programas como este.",
      },
      {
        elemento: campo("correo-carpeta"),
        titulo: "Carpeta",
        texto: "La carpeta donde se guardan los mensajes como ficheros .eml. Pulsa Examinar para elegirla.",
      },
      {
        elemento: campo("correo-remitente_nombre"),
        titulo: "Nombre del remitente",
        texto: "El nombre que verán tus clientes como remitente, por ejemplo el de tu negocio.",
      },
      {
        elemento: campo("correo-remitente_email"),
        titulo: "Correo del remitente",
        texto: "Tu dirección de correo, desde la que salen los mensajes y a la que te responderán.",
      },
      {
        elemento: campo("correo-firma"),
        titulo: "Firma",
        texto: "Unas líneas que se añaden al final de todos los mensajes: tu nombre, teléfono, horario…",
      },
      {
        elemento: `${DIALOGO} footer .boton-primario`,
        titulo: "Guardar",
        texto: "Guarda la configuración (también con Ctrl+Intro). Si falta algo, el campo se marca en rojo. Ahora la cerramos sin guardar.",
      },
    ]),
    ...con(cerrarDialogo, [
      {
        elemento: marca("correo-enviar"),
        titulo: "Enviar pendientes",
        texto: "Envía de una vez todos los mensajes pendientes y vuelve a intentar los que dieron error. Los que salgan bien pasan a «Enviado»; si alguno falla, queda «Con error» con el motivo. Atajo: F5.",
      },
      {
        elemento: marca("atajos"),
        titulo: "Atajos de teclado",
        texto: "Ins redacta, F5 envía los pendientes y Supr borra el mensaje elegido.",
      },
    ]),
    {
      antes: cerrarDialogo,
      titulo: "¡Listo!",
      texto: "Ya sabes usar el correo. Recuerda: configúralo una vez y luego envía tus facturas desde su pantalla con Salida → Enviar por correo.",
    },
  ],
};
