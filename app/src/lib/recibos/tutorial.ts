// Tutorial de Recibos y remesas (F1). Explica la búsqueda, las dos listas, la remesa SEPA, los
// recibos manuales y las devoluciones sin mover recibos, imprimir ni generar nada: abre la ventana
// de un recibo nuevo con un concepto de ejemplo y la cancela, así que no se guarda nada.

import { abrirCon, campo, cerrarCon, marca, type DefinicionTutorial, type Paso } from "../tutorial/tutorial.svelte";

const REMESA = '[role="dialog"]:has([data-campo="remesa-fecha"])';
const MANUAL = '[role="dialog"]:has([data-campo="manual-concepto"])';
const DEVOLUCION = '[role="dialog"]:has([data-campo="devolucion-motivo"])';
const FICHERO = '[role="dialog"]:has([data-tutorial="recibos-fichero-registrar"])';

/** Cierra sin guardar la ventana del recibo manual si la abrió el tutorial. */
const cerrarManual = () => cerrarCon(marca("recibos-manual-cancelar"), MANUAL);
const abrirManual = () => abrirCon(marca("recibos-nuevo"), MANUAL);

/** Pasos de la ventana de un recibo manual. Los ejemplos solo se escriben desde el tutorial completo. */
const PASOS_MANUAL: Paso[] = [
  {
    elemento: campo("manual-cliente"),
    titulo: "Cliente",
    texto: "A quién le cobras. Sus datos (nombre, NIF, dirección) salen en el recibo impreso.",
  },
  {
    elemento: campo("manual-fecha"),
    titulo: "Fecha",
    texto: "El día en que expides el recibo. Por omisión, hoy.",
  },
  {
    elemento: campo("manual-vencimiento"),
    titulo: "Vencimiento",
    texto: "El día en que el cliente tiene que pagar. Si lo remesas, es también la fecha de cobro propuesta.",
  },
  {
    elemento: campo("manual-importe"),
    titulo: "Importe",
    texto: "Cuánto cobras. Tiene que ser positivo. F9 abre la calculadora.",
  },
  {
    elemento: campo("manual-concepto"),
    titulo: "Concepto",
    texto: "Lo que verá el cliente en el recibo y en el cargo de su banco, por ejemplo «Cuota de mantenimiento de noviembre».",
    escribir: "Cuota de mantenimiento",
  },
  {
    elemento: marca("recibos-manual-cuenta"),
    titulo: "Cuenta y mandato",
    texto:
      "Normalmente se cobra en la cuenta y con el mandato SEPA que tiene el cliente en su ficha. Si este cobro va a otra cuenta del cliente, elige «Propios de este recibo» y escribe el IBAN y el mandato.",
  },
  {
    elemento: marca("recibos-manual-guardar"),
    titulo: "Guardar",
    texto:
      "Guarda el recibo (atajo: Ctrl+Intro). Aparece entre los disponibles con un número que empieza por «RM» y se imprime o se remesa como cualquier otro.",
  },
];

const sinEjemplos = (pasos: Paso[]) => pasos.map(({ escribir: _, ...paso }) => paso);

export const tutorialRecibos: DefinicionTutorial = {
  titulo: "Recibos y remesas",
  alSalir: cerrarManual,
  pasos: [
    {
      titulo: "Bienvenido a Recibos y remesas",
      texto:
        "Un recibo es cada cobro pendiente de tus facturas (y de los albaranes aún sin facturar). Si una factura se paga en tres plazos, son tres recibos.\n\nAquí puedes imprimirlos en papel o cobrarlos por domiciliación bancaria con una remesa SEPA. Te explico qué es eso enseguida.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: campo("recibos-cliente"),
      titulo: "Cliente",
      texto: "Para buscar solo los recibos de un cliente. Con «(todos los clientes)» salen los de todos.",
    },
    {
      elemento: campo("recibos-desde"),
      titulo: "Vencen desde",
      texto: "El vencimiento es el día en que el cliente tiene que pagar. Aquí pones el primer día que te interesa; vacío, desde el principio.",
    },
    {
      elemento: campo("recibos-hasta"),
      titulo: "Hasta",
      texto: "El último día de vencimiento. Por ejemplo, del 1 al 31 de este mes para cobrar lo que vence ahora.",
    },
    {
      elemento: marca("recibos-buscar"),
      titulo: "Buscar",
      texto:
        "Llena la lista de disponibles con los recibos pendientes que cumplen lo que has puesto. Atajo: F5.\n\nPuedes hacer varias búsquedas seguidas (un cliente, luego otro…) e ir añadiendo recibos: los seleccionados no se pierden.",
    },
    {
      elemento: marca("recibos-todos"),
      antes: cerrarManual,
      titulo: "Todos",
      texto: "Borra el cliente y las fechas y busca todos los recibos pendientes.",
    },
    {
      elemento: marca("recibos-nuevo"),
      antes: cerrarManual,
      clic: true,
      titulo: "Nuevo recibo",
      texto:
        "Para cobrar algo que no sale de ninguna factura: una cuota, una señal, un servicio sin facturar… Atajo: Ins.\n\nPulsa «Hazlo por mí» y la abro para enseñártela.",
    },
    ...PASOS_MANUAL.map((paso) => ({ ...paso, antes: abrirManual })),
    {
      elemento: marca("recibos-manual-cancelar"),
      antes: abrirManual,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra la ventana sin guardar (también con Esc). Como era un ejemplo, la cancelamos.",
    },
    {
      elemento: marca("recibos-disponibles"),
      antes: cerrarManual,
      titulo: "Disponibles",
      texto:
        "Los recibos encontrados, con su vencimiento, número, cliente e importe. Haz clic en una fila (o pulsa Espacio) para marcarla y luego «Añadir» (o Intro) para pasarla a la derecha. «Añadir todos» los pasa todos; el doble clic pasa uno al momento.\n\nEl último icono te avisa: el del banco significa que se puede domiciliar; el de alerta, que al cliente le falta el IBAN o el mandato (pasa el ratón por encima para ver qué).",
    },
    {
      elemento: marca("recibos-seleccionados"),
      titulo: "Seleccionados",
      texto: "Los recibos con los que vas a trabajar. Para devolver alguno a la izquierda, márcalo y pulsa «Quitar» (o Supr).",
    },
    {
      elemento: marca("recibos-resumen"),
      titulo: "Cuántos y cuánto",
      texto: "Cuántos recibos has elegido y la suma. Si alguno no se puede domiciliar, también te lo dice.",
    },
    {
      elemento: marca("recibos-imprimir"),
      titulo: "Imprimir recibos",
      texto:
        "Abre un PDF con los recibos elegidos, tres por hoja, para entregarlos o cobrarlos en mano. Imprimirlos no los da por cobrados. Atajo: Ctrl+P.",
    },
    {
      elemento: marca("recibos-remesa"),
      titulo: "¿Qué es una remesa SEPA?",
      texto:
        "En vez de esperar a que cada cliente te pague, le pides a tu banco que cobre los recibos directamente de la cuenta del cliente. Es la domiciliación de toda la vida (como el recibo de la luz). El paquete de recibos que mandas al banco es la «remesa», y SEPA es la norma europea de ese fichero.\n\nPara poder domiciliar a un cliente necesitas su IBAN y su mandato: una autorización firmada en la que te permite cargarle recibos. Ambos van en su ficha.",
    },
    {
      elemento: marca("recibos-remesa"),
      titulo: "Generar remesa SEPA",
      texto:
        "Abre una ventana para elegir la fecha de cobro y guardar el fichero XML, que luego subes a la banca en línea de tu banco. Al generarla, los recibos quedan como cobrados. Atajo: Ctrl+R.\n\nTu empresa necesita tener su IBAN y su identificador de acreedor SEPA en los datos de la empresa.\n\nNo la generamos: es solo una demostración.",
    },
    {
      elemento: marca("recibos-remesas"),
      titulo: "Remesas generadas",
      texto:
        "Todas las remesas que has hecho, con su fecha, identificador, número de recibos y total. «Guardar XML…» vuelve a guardar el fichero por si lo perdiste.\n\n«Deshacer» devuelve sus recibos a pendientes. Úsalo solo si el banco no la ha llegado a cobrar, por ejemplo si te equivocaste antes de subirla.",
    },
    {
      elemento: marca("recibos-devolucion"),
      titulo: "Registrar una devolución",
      texto:
        "A veces el banco no puede cobrar un recibo (la cuenta no tiene saldo, está cancelada…) o el cliente pide que se lo devuelvan. Es una devolución: «Devolución…» te deja elegir el recibo de la remesa, el motivo y la fecha.\n\nEl recibo vuelve a quedar pendiente para cobrarlo otra vez, y si la remesa apuntó su abono en el banco se apunta también el cargo.",
    },
    {
      elemento: marca("recibos-fichero-banco"),
      titulo: "Devoluciones del banco",
      texto:
        "Tu banco te puede dar un fichero con los recibos devueltos o rechazados (formato pain.002 o camt.054; pídeselo o descárgalo de su banca en línea). Elígelo aquí: primero te enseño qué recibo corresponde a cada devolución y solo se registran cuando lo confirmas. Leer dos veces el mismo fichero no duplica nada.",
    },
    {
      elemento: marca("recibos-manuales"),
      titulo: "Recibos manuales",
      texto:
        "Los recibos que has creado a mano, pendientes o cobrados. Mientras no estén en una remesa puedes cambiarlos (doble clic o «Editar») o borrarlos.",
    },
    {
      elemento: marca("recibos-devoluciones"),
      titulo: "Devoluciones",
      texto:
        "Las devoluciones y rechazos registrados, con el motivo que dio el banco (AM04 es saldo insuficiente; MD06, que el cliente pidió la devolución…).\n\n«Anular» deshace una devolución apuntada por error: el recibo vuelve a estar cobrado y se borra su cargo en el banco.",
    },
    {
      elemento: marca("atajos"),
      titulo: "Atajos de teclado",
      texto: "Abajo tienes siempre las teclas de esta pantalla. Con F1 vuelves a ver este tutorial cuando quieras.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes cobrar tus recibos. Pulsa F1 en cualquier pantalla para ver su tutorial.",
    },
  ],
};

/** Tutorial de la ventana «Generar remesa SEPA» abierta por el usuario. */
export const tutorialDialogoRemesa: DefinicionTutorial = {
  titulo: "Remesa SEPA",
  pasos: [
    {
      elemento: REMESA,
      titulo: "Generar la remesa",
      texto: "Aquí preparas el fichero que entregarás a tu banco para que cobre los recibos de las cuentas de tus clientes.",
    },
    {
      elemento: marca("recibos-remesa-resumen"),
      titulo: "Qué se va a cobrar",
      texto:
        "Cuántos recibos se pueden domiciliar y por cuánto. Si algún cliente no tiene IBAN o mandato, aparece aquí: completa su ficha o déjalo fuera.",
    },
    {
      elemento: campo("remesa-fecha"),
      titulo: "Fecha de cobro",
      texto: "El día en que quieres que el banco cobre. Si la dejas vacía, cada recibo se cobra en su vencimiento (como pronto, mañana).",
    },
    {
      elemento: campo("remesa-cuenta"),
      titulo: "Apuntar el abono en",
      texto:
        "Si llevas tus cuentas en Bancos, elige la cuenta donde el banco ingresará la remesa: se apunta el total como ingreso. Así, cuando registres una devolución, su cargo se apunta solo en la misma cuenta.",
    },
    {
      elemento: campo("remesa-omitir"),
      titulo: "Dejar fuera los que no se pueden domiciliar",
      texto: "Marcada, la remesa se hace con el resto y te dice cuáles quedaron fuera. Desmarcada, no se genera hasta que completes el IBAN y el mandato de esos clientes.",
    },
    {
      elemento: marca("recibos-generar"),
      titulo: "Generar y guardar",
      texto:
        "Te pregunta dónde guardar el fichero XML, lo crea y da los recibos por cobrados. Si luego el banco no la cobra, puedes deshacerla desde la lista de remesas.",
    },
  ],
};

/** Tutorial de la ventana de un recibo manual abierta por el usuario. */
export const tutorialReciboManual: DefinicionTutorial = {
  titulo: "Recibo manual",
  pasos: [
    {
      elemento: MANUAL,
      titulo: "Recibo manual",
      texto: "Un cobro que no sale de ninguna factura. Rellena los datos y guárdalo: luego lo imprimes o lo remesas como los demás.",
    },
    ...sinEjemplos(PASOS_MANUAL),
  ],
};

/** Tutorial de la ventana «Registrar devolución». */
export const tutorialDevolucion: DefinicionTutorial = {
  titulo: "Registrar devolución",
  pasos: [
    {
      elemento: DEVOLUCION,
      titulo: "Una devolución",
      texto: "El banco te avisa de que no pudo cobrar un recibo de esta remesa o de que lo ha devuelto. Apúntalo aquí para volver a tenerlo pendiente.",
    },
    {
      elemento: campo("devolucion-recibo"),
      titulo: "Recibo devuelto",
      texto: "Elige el recibo de la remesa que te han devuelto. Los que ya tienen su devolución registrada no salen.",
    },
    {
      elemento: campo("devolucion-motivo"),
      titulo: "Motivo",
      texto:
        "El código que da el banco: AC04 cuenta cancelada, AM04 saldo insuficiente, MD06 el cliente pidió la devolución, MS02 sin motivo indicado por el cliente…",
    },
    {
      elemento: campo("devolucion-fecha"),
      titulo: "Fecha del cargo",
      texto: "El día en que el banco te cargó la devolución. Si la remesa apuntó su abono en Bancos, el cargo se apunta con esta fecha.",
    },
    {
      elemento: marca("recibos-devolucion-clase"),
      titulo: "Devolución o rechazo",
      texto: "Rechazo: el banco no llegó a cobrarlo. Devolución: se cobró y luego se devolvió. Para el recibo es lo mismo: vuelve a estar pendiente.",
    },
    {
      elemento: marca("recibos-devolucion-guardar"),
      titulo: "Registrar",
      texto: "Apunta la devolución (atajo: Ctrl+Intro). Si te equivocas, la anulas desde la lista de devoluciones.",
    },
  ],
};

/** Tutorial de la ventana del fichero de devoluciones del banco. */
export const tutorialFicheroDevoluciones: DefinicionTutorial = {
  titulo: "Devoluciones del banco",
  pasos: [
    {
      elemento: FICHERO,
      titulo: "El fichero del banco",
      texto: "He leído el fichero sin cambiar nada. Revisa lo que dice antes de registrarlo.",
    },
    {
      elemento: marca("recibos-fichero-lineas"),
      titulo: "Cada recibo devuelto",
      texto:
        "Una línea por recibo: su número, el cliente y la remesa en que iba, el importe y el motivo. Con la marca verde se puede registrar; con el aviso, te digo por qué no (no está en ninguna remesa, ya estaba registrada, el importe no coincide…).",
    },
    {
      elemento: marca("recibos-fichero-registrar"),
      titulo: "Registrar",
      texto: "Registra las devoluciones marcadas: esos recibos vuelven a estar pendientes y, si la remesa se apuntó en Bancos, se apunta cada cargo.",
    },
  ],
};
