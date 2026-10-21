// Tutorial de Tallas y colores (F1). Recorre los cinco apartados (cambiar de apartado solo cambia
// lo que se ve) y escribe un código de ejemplo en «Probar la lectura» sin leerlo. No marca casillas,
// no añade ni quita filas y no guarda: al salir vacía el código y vuelve al apartado que había.

import {
  campo,
  elegirOpcion,
  marca,
  recordarOpcion,
  vaciarCampo,
  type DefinicionTutorial,
  type Paso,
} from "../tutorial/tutorial.svelte";

const APARTADOS = marca("variantes-apartados");
const apartadoInicial = recordarOpcion(APARTADOS);
const LEIDO = `${marca("variantes-leer")} input`;

type Apartado = "Activación" | "Tallas" | "Colores" | "Códigos de barras" | "Existencias";
const ORDEN: Apartado[] = ["Activación", "Tallas", "Colores", "Códigos de barras", "Existencias"];

const en = (apartado: Apartado, pasos: Paso[]): Paso[] => pasos.map((p) => ({ ...p, antes: () => elegirOpcion(APARTADOS, apartado) }));

/** Paso en el que el puntero pulsa un apartado. */
const pulsar = (apartado: Apartado, texto: string): Paso => ({
  elemento: `${APARTADOS} [role="radio"]:nth-child(${ORDEN.indexOf(apartado) + 1})`,
  clic: true,
  titulo: apartado,
  texto,
});

export const tutorialVariantes: DefinicionTutorial = {
  titulo: "Tallas y colores",
  alSalir: async () => {
    vaciarCampo(LEIDO);
    await apartadoInicial.restaurar();
  },
  pasos: [
    {
      antes: apartadoInicial.guardar,
      titulo: "Bienvenido a Tallas y colores",
      texto: "Si vendes ropa o calzado, una misma camiseta puede tener varias tallas y colores, y necesitas saber cuántas te quedan de cada combinación: no es lo mismo tener 10 camisetas que tener 10 de la talla S en rojo.\n\nAquí activas esa forma de trabajar y preparas las tallas y colores de tu empresa. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    ...en("Activación", [
      {
        elemento: APARTADOS,
        titulo: "Los apartados",
        texto: "La pantalla tiene cinco apartados. Te los enseño uno a uno; cambiar de apartado no cambia nada de tus datos.",
      },
      {
        elemento: campo("variantes-tallas"),
        titulo: "Usar tallas",
        texto: "Al marcarlo, las líneas de los documentos llevan talla y las existencias se cuentan por talla.",
      },
      {
        elemento: campo("variantes-colores"),
        titulo: "Usar colores",
        texto: "Lo mismo con los colores. Puedes usar solo tallas, solo colores o las dos cosas.",
      },
      {
        elemento: campo("variantes-trazabilidad"),
        titulo: "Habilitar trazabilidad",
        texto: "Para alimentación, medicamentos y otros productos con lote y fecha de caducidad: las compras dan entrada a cada lote y las ventas lo van gastando. Los lotes se consultan en la pantalla Trazabilidad.\n\nPuedes activar y desactivar estas casillas cuando quieras: no se borra nada.",
      },
    ]),
    pulsar("Tallas", "La lista de tallas de tu empresa. Pulsa «Hazlo por mí» y la abro."),
    ...en("Tallas", [
      {
        elemento: marca("variantes-tallas-tabla"),
        titulo: "Las tallas",
        texto: "Cada fila es una talla, de hasta 4 caracteres: S, M, XL, 38, 42…\n\nLa «equivalencia» es el número que representa a esa talla dentro de un código de barras (por ejemplo, 38 para la 38 o 91 para la S). Las flechas cambian el orden en que se muestran y la papelera la quita; una talla que ya usa algún artículo no se puede quitar.",
      },
      {
        elemento: marca("variantes-anadir"),
        titulo: "Añadir talla",
        texto: "Añade una fila vacía al final para una talla nueva. Atajo: Ins (y Ctrl+Supr quita la fila en la que estás).",
      },
    ]),
    pulsar("Colores", "Ahora los colores."),
    ...en("Colores", [
      {
        elemento: marca("variantes-colores-tabla"),
        titulo: "Los colores",
        texto: "Cada color tiene:\n• Un nombre (Rojo, Azul marino…).\n• Su color principal, en formato #RRGGBB (por ejemplo #FF0000 es rojo), que se ve en la muestra de la izquierda.\n• Un patrón: liso, a rayas horizontales o verticales, a cuadros o estampado; si no es liso, también lleva un segundo color.\n• Su equivalencia en el código de barras.",
      },
      {
        elemento: marca("variantes-anadir"),
        titulo: "Añadir color",
        texto: "Añade una fila para un color nuevo (atajo: Ins).",
      },
    ]),
    pulsar("Códigos de barras", "Los códigos de barras compuestos."),
    ...en("Códigos de barras", [
      {
        elemento: marca("variantes-patrones"),
        titulo: "Códigos compuestos",
        texto: "Un solo código de barras puede decir a la vez qué artículo, qué talla y qué color es. La plantilla indica qué cifra es qué: A para el artículo, T para la talla y C para el color; un número es una cifra fija.\n\nEjemplo con AAAAAAAATTCC: el artículo 123, talla 38 (equivalencia 38) y color 01 dan 000001233801. Con 12 cifras, Factora añade la de control y queda un EAN-13 normal.",
      },
      {
        elemento: marca("variantes-anadir"),
        titulo: "Varios patrones",
        texto: "Puedes tener varios (por ejemplo, si tus proveedores usan otros). Al leer un código se prueban en orden; el primero, «Estándar», no se puede quitar y es el que se usa al imprimir etiquetas.",
      },
      {
        elemento: LEIDO,
        titulo: "Probar la lectura",
        texto: "Escribe (o pasa con el lector) un código y comprueba qué artículo, talla y color entiende Factora. Te escribo el del ejemplo.",
        escribir: "000001233801",
      },
      {
        elemento: marca("variantes-leer-boton"),
        titulo: "Leer",
        texto: "Interpreta el código con la configuración guardada; si nada lo reconoce, te lo dice. Solo consulta: no cambia nada.",
      },
    ]),
    pulsar("Existencias", "Por último, las existencias."),
    ...en("Existencias", [
      {
        elemento: marca("variantes-existencias"),
        titulo: "Existencias por talla y color",
        texto: "Cuántas unidades tienes de cada combinación: las iniciales más lo comprado menos lo vendido. Cada combinación cuenta como si fuera un artículo distinto, y las que están por debajo de su mínimo salen en rojo.\n\nLas tallas y colores de cada artículo, y sus existencias iniciales, se eligen en su ficha (pestaña «Tallas y colores»).",
      },
      {
        elemento: campo("variantes-bajo-minimos"),
        titulo: "Solo bajo mínimos",
        texto: "Muestra solo las combinaciones que debes reponer.",
      },
    ]),
    {
      elemento: marca("variantes-guardar"),
      titulo: "Guardar",
      texto: "Los cambios de los apartados Activación, Tallas, Colores y Códigos no se aplican hasta que pulsas Guardar (Ctrl+Intro). Se activa cuando hay «Cambios sin guardar».",
    },
    {
      elemento: marca("variantes-descartar"),
      titulo: "Descartar",
      texto: "Si te has liado, deshace todos los cambios sin guardar y vuelve a lo último guardado (también con Esc).",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes preparar tallas y colores. Al salir dejo la pantalla como estaba.",
    },
  ],
};
