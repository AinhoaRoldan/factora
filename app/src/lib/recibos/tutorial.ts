// Tutorial de Recibos y remesas (F1). Explica la búsqueda, las dos listas y la remesa SEPA sin
// mover recibos, imprimir ni generar nada: solo señala y explica.

import { campo, marca, type DefinicionTutorial } from "../tutorial/tutorial.svelte";

const REMESA = '[role="dialog"]:has([data-campo="remesa-fecha"])';

export const tutorialRecibos: DefinicionTutorial = {
  titulo: "Recibos y remesas",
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
      titulo: "Todos",
      texto: "Borra el cliente y las fechas y busca todos los recibos pendientes.",
    },
    {
      elemento: marca("recibos-disponibles"),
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
