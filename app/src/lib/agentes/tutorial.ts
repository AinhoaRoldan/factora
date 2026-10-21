// Tutorial de Agentes (F1). Explica la lista, abre un agente nuevo de ejemplo y recorre la ficha
// escribiendo datos de muestra; al final cancela, así que no se guarda nada.

import {
  abrirEditorNuevo as abrirNuevo,
  campo,
  cerrarEditor,
  EDITOR,
  editorAbierto,
  marca,
  type DefinicionTutorial,
  type Paso,
} from "../tutorial/tutorial.svelte";

/** Pasos de la ficha. Los datos de ejemplo solo se escriben desde el tutorial completo. */
const PASOS_EDITOR: Paso[] = [
  {
    elemento: EDITOR,
    titulo: "La ficha del agente",
    texto:
      "Aquí apuntas a cada persona que vende por ti: un comercial que visita clientes o un dependiente de la tienda.\n\nIntro salta al campo siguiente, Ctrl+Intro guarda y Esc cancela. Vamos a rellenar uno de ejemplo, que no se guardará.",
  },
  {
    elemento: campo("agente-codigo"),
    titulo: "Código",
    texto: "Factora propone el siguiente número libre (001, 002…). Puedes poner otro, pero no puede repetirse entre agentes.",
  },
  {
    elemento: campo("agente-nombre"),
    titulo: "Nombre",
    texto: "El nombre de la persona, tal como quieres verlo en las listas y en las liquidaciones. Con el código, es lo único obligatorio.",
    escribir: "Marta Gil",
  },
  {
    elemento: campo("agente-comision"),
    titulo: "Comisión",
    texto:
      "El porcentaje que se lleva de lo que vende, sin contar el IVA. Por ejemplo, con un 5 % y una factura de 1.000 € de base, le corresponden 50 €.\n\nAl asignar este agente a un cliente se propone este porcentaje, y allí lo puedes cambiar. Debe estar entre 0 y 100.",
    escribir: "5",
  },
  {
    elemento: marca("agente-rutas"),
    titulo: "Rutas que atiende",
    texto:
      "Las zonas o recorridos que visita, por ejemplo «Norte» o «Ribera». Marca las suyas.\n\nLas rutas no se escriben aquí: se crean en Listas. Si este apartado está vacío es que aún no hay ninguna.\n\nSirven para que, en Clientes › Editar en bloque › Asignar agentes por rutas, Factora te proponga este agente al elegir una de sus rutas.",
  },
  {
    elemento: campo("agente-notas"),
    titulo: "Observaciones internas",
    texto: "Notas solo para ti: teléfono, días que sale de ruta… No aparecen en ningún documento.",
    escribir: "Visita la zona norte los martes.",
  },
  {
    elemento: `${EDITOR} button[type="submit"]`,
    titulo: "Guardar",
    texto: "Guarda la ficha (también con Ctrl+Intro). Si falta algo o un dato no vale, el campo se marca en rojo y te dice qué pasa.",
  },
];

/** Tutorial del editor abierto por el usuario: solo explica, no escribe en su ficha. */
export const tutorialEditorAgente: DefinicionTutorial = {
  titulo: "Ficha de agente",
  pasos: PASOS_EDITOR.map(({ escribir: _, ...paso }) => paso),
};

export const tutorialAgentes: DefinicionTutorial = {
  titulo: "Agentes y vendedores",
  alSalir: () => (editorAbierto() ? cerrarEditor() : undefined),
  pasos: [
    {
      titulo: "Bienvenido a Agentes",
      texto:
        "Aquí das de alta a las personas que venden para ti y cobran un porcentaje: comerciales que visitan clientes (agentes) o dependientes de mostrador (vendedores).\n\nSi trabajas solo, no necesitas esta pantalla.\n\nTe enseño cada parte. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("lista"),
      antes: cerrarEditor,
      titulo: "La lista de agentes",
      texto:
        "Cada fila es un agente con su código, su nombre, su comisión y las rutas que atiende. Muévete con ↑ y ↓; con Intro o doble clic abres su ficha.",
    },
    {
      elemento: marca("buscar"),
      antes: cerrarEditor,
      titulo: "Buscar",
      texto: "Escribe parte del código o del nombre y la lista se filtra al momento. Para llegar aquí rápido pulsa / o Ctrl+F; Esc borra la búsqueda.",
    },
    {
      elemento: marca("recuento"),
      antes: cerrarEditor,
      titulo: "Recuento",
      texto: "Cuántos agentes hay en la lista (o cuántos coinciden con la búsqueda).",
    },
    {
      elemento: marca("editar"),
      antes: cerrarEditor,
      titulo: "Editar",
      texto: "Abre la ficha del agente seleccionado para cambiar sus datos, por ejemplo si le subes la comisión. Atajo: Intro.",
    },
    {
      elemento: marca("borrar"),
      antes: cerrarEditor,
      titulo: "Borrar",
      texto: "Elimina el agente seleccionado tras pedirte confirmación. Los clientes que tenía asignados se quedan sin agente. Atajo: Supr.",
    },
    {
      elemento: marca("nuevo"),
      antes: cerrarEditor,
      clic: true,
      titulo: "Nuevo agente",
      texto: "Da de alta un agente. Atajo: Ins.\n\nPulsa «Hazlo por mí» y lo abro yo para enseñarte la ficha.",
    },
    ...PASOS_EDITOR.map((paso) => ({ ...paso, antes: abrirNuevo })),
    {
      elemento: `${EDITOR} footer button[type="button"]`,
      antes: abrirNuevo,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra la ficha sin guardar (también con Esc). Como era un ejemplo, la cancelamos.",
    },
    {
      titulo: "¿Y después?",
      texto:
        "Para que un agente cobre, asígnalo en la ficha de sus clientes (apartado Agente). En Listados tienes la «Liquidación de agentes», que suma la comisión de las facturas que llevan a cada agente, y la «Liquidación de vendedores» para los tiques.",
    },
    {
      elemento: marca("atajos"),
      antes: cerrarEditor,
      titulo: "Atajos de teclado",
      texto: "Abajo tienes siempre las teclas de la pantalla en la que estás. Con F1 vuelves a ver este tutorial cuando quieras.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes manejar los agentes. Cada pantalla tiene su propio tutorial: pulsa F1 en cualquiera de ellas.",
    },
  ],
};
