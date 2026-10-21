// Tutorial de Listas (F1): formas de pago, familias y rutas. Abre una forma de pago nueva de
// ejemplo, escribe en ella y la cancela; en familias y rutas solo resalta y explica, porque esas
// listas se guardan enteras y no conviene tocarlas.

import {
  campo,
  esperarElemento,
  esperarQueDesaparezca,
  marca,
  pulsar,
  type DefinicionTutorial,
  type Paso,
} from "../tutorial/tutorial.svelte";

/** Diálogo de alta o modificación de una forma de pago. */
const DIALOGO = '[role="dialog"][aria-labelledby="dialogo-titulo"]';

const dialogoAbierto = () => document.querySelector(DIALOGO) !== null;

async function cerrarDialogo() {
  if (!dialogoAbierto()) return;
  document.querySelector<HTMLButtonElement>(marca("forma-cancelar"))?.click();
  await esperarQueDesaparezca(DIALOGO);
}

/** Cambia de pestaña, salvo que la lista abierta tenga cambios sin guardar (se perderían). */
async function irA(pestana: "formas" | "familias" | "rutas") {
  await cerrarDialogo();
  const boton = document.querySelector<HTMLElement>(`#pestana-boton-${pestana}`);
  if (!boton || boton.getAttribute("aria-selected") === "true") return;
  if (document.querySelector(marca("lista-sin-guardar"))) return;
  await pulsar(`#pestana-boton-${pestana}`);
}

/** Abre una forma de pago nueva (para el ejemplo) si no hay ya un diálogo abierto. */
async function abrirFormaNueva() {
  if (dialogoAbierto()) return;
  await irA("formas");
  if (await pulsar(marca("listas-nueva"))) await esperarElemento(DIALOGO);
}

const formas = () => irA("formas");
const familias = () => irA("familias");
const rutas = () => irA("rutas");

/** Pasos del diálogo de forma de pago. Los ejemplos solo se escriben desde el tutorial completo. */
const PASOS_FORMA: Paso[] = [
  {
    elemento: DIALOGO,
    titulo: "La forma de pago",
    texto:
      "Una forma de pago dice cuándo te pagan: al contado, a 30 días, en tres meses… Solo tiene dos cosas: un nombre y sus plazos.\n\nEsc cancela. Vamos a preparar una de ejemplo, que no se guardará.",
  },
  {
    elemento: campo("forma-nombre"),
    titulo: "Nombre",
    texto:
      "Cómo la verás al elegirla en un documento. No puede repetirse.\n\nTruco: si no añades plazos, Factora los saca del nombre al guardar. «30/60/90» son tres plazos a 1, 2 y 3 meses; «3 meses» también; «15 días» es un plazo a 15 días, y un nombre sin cifras, como «Contado», vence el mismo día del documento.",
    escribir: "30/60/90",
  },
  {
    elemento: marca("forma-plazos"),
    titulo: "Plazos",
    texto:
      "Cada plazo es un pago, contado desde la fecha del documento. Por ejemplo, una factura de 300 € a «30/60/90» se cobra en tres partes de 100 €; si no sale exacto, el último plazo se queda con los céntimos que sobran.\n\nSi la lista está vacía, los plazos se deducen del nombre al guardar.",
  },
  {
    elemento: marca("forma-anadir-plazo"),
    titulo: "Añadir plazo",
    texto:
      "Añade un plazo a mano. El nuevo propone uno más que el anterior (un mes más, o 30 días más). Hay un máximo de 24 plazos.",
  },
  {
    elemento: marca("forma-plazos"),
    titulo: "Cantidad, unidad y quitar",
    texto:
      "En cada plazo escribes cuántos días o meses pasan desde el documento y eliges si son días o meses. Los meses son de calendario: del 31 de enero, a un mes, va al último día de febrero.\n\nLa papelera de la derecha quita ese plazo.",
  },
  {
    elemento: marca("forma-guardar"),
    titulo: "Guardar",
    texto: "Guarda la forma de pago en el catálogo de la empresa. Si el nombre ya lo tiene otra, te avisa.",
  },
];

/** Tutorial del diálogo abierto por el usuario: solo explica, no escribe ni añade plazos. */
export const tutorialFormaPago: DefinicionTutorial = {
  titulo: "Forma de pago",
  pasos: PASOS_FORMA.map(({ escribir: _, ...paso }) => paso),
};

export const tutorialListas: DefinicionTutorial = {
  titulo: "Formas de pago y listas",
  alSalir: cerrarDialogo,
  pasos: [
    {
      titulo: "Bienvenido a Listas",
      texto:
        "Aquí preparas las opciones que luego eliges en otras pantallas: cómo te pagan (formas de pago), cómo agrupas tus artículos (familias) y por qué zonas repartes o visitas (rutas).\n\nTe enseño cada parte. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("listas-pestanas"),
      antes: formas,
      titulo: "Pestañas",
      texto: "Cada pestaña es una lista. Pasa de una a otra con un clic, con Ctrl+Tab (Ctrl+Mayús+Tab hacia atrás) o, si la pestaña tiene el foco, con ← y →.",
    },
    {
      elemento: marca("listas-formas"),
      antes: formas,
      titulo: "Formas de pago",
      texto:
        "El catálogo de formas de pago de tu empresa. Cada fila muestra el nombre, cuántos plazos tiene y cuándo vencen, por ejemplo «A 1, 2 y 3 meses».\n\nMuévete con ↑ y ↓; Intro o doble clic la abre.",
    },
    {
      elemento: marca("listas-editar"),
      antes: formas,
      titulo: "Editar",
      texto: "Abre la forma de pago seleccionada para cambiar su nombre o sus plazos. Atajo: Intro.",
    },
    {
      elemento: marca("listas-borrar"),
      antes: formas,
      titulo: "Borrar",
      texto: "Elimina la forma de pago seleccionada tras pedirte confirmación. Los documentos que ya la usaban no cambian: guardan sus propios plazos. Atajo: Supr.",
    },
    {
      elemento: marca("listas-nueva"),
      antes: formas,
      clic: true,
      titulo: "Nueva forma de pago",
      texto: "Crea una forma de pago. Atajo: Ins.\n\nPulsa «Hazlo por mí» y la abro yo para enseñártela.",
    },
    // En el ejemplo, el puntero también añade un plazo (solo dentro del diálogo, que se cancela).
    ...PASOS_FORMA.map((paso) =>
      paso.elemento === marca("forma-anadir-plazo")
        ? { ...paso, antes: abrirFormaNueva, clic: true, texto: `${paso.texto}\n\nPulsa «Hazlo por mí» y añado uno.` }
        : { ...paso, antes: abrirFormaNueva },
    ),
    {
      elemento: marca("forma-cancelar"),
      antes: abrirFormaNueva,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra sin guardar (también con Esc). Como era un ejemplo, la cancelamos.",
    },
    {
      elemento: "#pestana-familias",
      antes: familias,
      titulo: "Familias",
      texto:
        "Grupos para ordenar tus artículos: «Tornillería», «Pinturas», «Bebidas»… Luego eliges la familia en la ficha de cada artículo, y te sirve para filtrar listados o cambiar precios a todo un grupo de una vez.",
    },
    {
      elemento: `#pestana-familias ${marca("lista-elementos")}`,
      antes: familias,
      titulo: "Escribir la lista",
      texto:
        "Un elemento por fila, de hasta 40 letras. Intro crea una fila nueva debajo; ↑ y ↓ te mueven entre filas; Retroceso en una fila vacía la quita (si no es la única), y la papelera de la derecha también.\n\nAl guardar se quitan solas las filas vacías y las repetidas (aunque cambien mayúsculas).",
    },
    {
      elemento: `#pestana-familias ${marca("lista-anadir")}`,
      antes: familias,
      titulo: "Añadir",
      texto: "Añade una fila vacía al final para escribir otro elemento.",
    },
    {
      elemento: `#pestana-familias ${marca("lista-guardar")}`,
      antes: familias,
      titulo: "Guardar la lista",
      texto:
        "Los cambios no se guardan solos: cuando hay algo pendiente verás «Hay cambios sin guardar». Pulsa Guardar o Ctrl+Intro.\n\nOjo: si cambias de pestaña o de pantalla sin guardar, lo escrito se pierde.",
    },
    {
      elemento: `#pestana-rutas ${marca("lista-elementos")}`,
      antes: rutas,
      titulo: "Rutas",
      texto:
        "Zonas o recorridos comerciales: «Norte», «Centro», «Ribera»… Se asignan a los clientes y a los agentes, y con ellas puedes poner de una vez el mismo agente a todos los clientes de una ruta.\n\nSe escriben y se guardan igual que las familias.",
    },
    {
      elemento: marca("atajos"),
      antes: formas,
      titulo: "Atajos de teclado",
      texto:
        "Abajo tienes siempre las teclas de la pestaña en la que estás: en Formas de pago, Ins, Intro y Supr; en Familias y Rutas, Intro para añadir y Ctrl+Intro para guardar. Con F1 vuelves a ver este tutorial.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes preparar tus listas. Cada pantalla tiene su propio tutorial: pulsa F1 en cualquiera de ellas.",
    },
  ],
};
