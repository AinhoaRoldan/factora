// Tutorial de la calculadora (F1 con la calculadora abierta). Si se abrió suelta (F9 o el botón de
// la barra lateral), el puntero hace una cuenta de ejemplo pulsando sus teclas; la calculadora no
// guarda nada. Si se abrió desde un campo de importe, solo explica: así no se pierde el número con
// el que se abrió ni se vuelca el ejemplo en el campo.

import { esperar, marca, type DefinicionTutorial, type Paso } from "../tutorial/tutorial.svelte";

const tecla = (clave: string) => `${marca("calc-teclado")} [data-tecla="${clave}"]`;

/** Pulsa una serie de teclas de la calculadora, como si las tocara el usuario. */
async function teclear(claves: string[]) {
  for (const clave of claves) {
    document.querySelector<HTMLButtonElement>(tecla(clave))?.click();
    await esperar(70);
  }
}

const INICIO: Paso[] = [
  {
    elemento: marca("calc"),
    titulo: "La calculadora",
    texto:
      "Una calculadora siempre a mano, para no tener que salir de Factora. Se abre y se cierra con F9 o con el botón Calculadora de la barra lateral.\n\nSe maneja entera con el teclado. Te enseño cada parte: → para avanzar, ← para volver y Esc para salir.",
  },
  {
    elemento: marca("calc-titulo"),
    titulo: "Moverla",
    texto: "Si te tapa algo, arrástrala desde esta barra a cualquier lugar de la ventana. Cuando hay un número en memoria aparece aquí una «M».",
  },
  {
    elemento: marca("calc-pantalla"),
    titulo: "La pantalla",
    texto: "Abajo, en grande, el número que estás escribiendo o el resultado. Encima, en pequeño, la cuenta que llevas hecha, o la última que calculaste.",
  },
  {
    elemento: marca("calc-teclado"),
    titulo: "Las teclas",
    texto:
      "Cifras, coma decimal y las cuatro operaciones: + suma, − resta, × multiplica y ÷ divide. Puedes pulsarlas con el ratón o usar el teclado (el punto también vale como coma).\n\nRespeta el orden de las matemáticas: 2 + 3 × 4 da 14, porque primero multiplica. Si quieres otra cosa, usa paréntesis: (2 + 3) × 4 da 20. Si te olvidas de cerrar un paréntesis, se cierra solo.",
  },
];

const TECLAS: Paso[] = [
  {
    elemento: tecla("C"),
    titulo: "C: borrar el número",
    texto: "Borra solo el número que estás escribiendo, sin perder el resto de la cuenta. Por ejemplo, en 120 × 1,12 te has equivocado: C, y escribes 1,21. En el teclado: C o Supr.",
  },
  {
    elemento: tecla("⌫"),
    titulo: "Borrar una cifra",
    texto: "Quita la última cifra escrita, como la tecla Retroceso.",
  },
  {
    elemento: tecla("AC"),
    titulo: "AC: borrar todo",
    texto: "Empieza de cero: borra el número y la cuenta. En el teclado: Inicio.",
  },
  {
    elemento: tecla("±"),
    titulo: "Cambiar el signo",
    texto: "Pasa el número de positivo a negativo y al revés. En el teclado: S.",
  },
  {
    elemento: tecla("Min"),
    titulo: "Min: guardar en memoria",
    texto: "Guarda el número de la pantalla para usarlo más tarde, por ejemplo un total que vas a necesitar en varias cuentas. En el teclado: I.",
  },
  {
    elemento: tecla("MR"),
    titulo: "MR: recuperar la memoria",
    texto: "Pone en pantalla el número guardado. En el teclado: R.",
  },
  {
    elemento: tecla("M+"),
    titulo: "M+: sumar a la memoria",
    texto: "Suma a la memoria el número de la pantalla. Sirve para ir acumulando: calculas el total de cada factura y lo vas sumando. En el teclado: Ctrl y +.",
  },
  {
    elemento: tecla("M−"),
    titulo: "M−: restar de la memoria",
    texto: "Resta de la memoria el número de la pantalla. En el teclado: Ctrl y −.",
  },
  {
    titulo: "Pesetas",
    texto: "Si te encuentras un precio antiguo en pesetas, pulsa E en el teclado y aparece 166,386 (las pesetas que vale un euro). Por ejemplo, 5.000 ÷ 166,386 da unos 30,05 €.",
  },
];

const FIN: Paso[] = [
  {
    elemento: marca("calc-cerrar"),
    titulo: "Cerrar",
    texto: "Cierra la calculadora (también con Esc o con F9). Si la abriste desde un campo, se cierra sin tocarlo.",
  },
  {
    titulo: "¡Listo!",
    texto: "Ya sabes usar la calculadora. Cada pantalla tiene su propio tutorial: pulsa F1 en cualquiera de ellas.",
  },
];

/** Calculadora abierta con F9 o desde la barra lateral: incluye una cuenta de ejemplo. */
export const tutorialCalculadora: DefinicionTutorial = {
  titulo: "Calculadora",
  pasos: [
    ...INICIO,
    {
      elemento: tecla("="),
      antes: () => teclear(["AC", "1", "2", "0", "*", "1", ",", "2", "1"]),
      clic: true,
      titulo: "Un ejemplo: precio con IVA",
      texto:
        "¿Cuánto es 120 € con un 21 % de IVA? Se multiplica por 1,21. Ya he borrado lo que hubiera y he escrito 120 × 1,21; falta el igual (o Intro en el teclado).\n\nPulsa «Hazlo por mí» y lo pulso yo.",
    },
    {
      elemento: marca("calc-pantalla"),
      titulo: "El resultado",
      texto: "145,2 €. Encima queda la cuenta que has hecho. Si ahora pulsas una operación, sigues calculando a partir de este resultado.",
    },
    ...TECLAS,
    ...FIN,
  ],
};

/** Calculadora abierta desde un campo de importe: explica, y además cómo volcar el resultado. */
export const tutorialCalculadoraCampo: DefinicionTutorial = {
  titulo: "Calculadora",
  pasos: [
    ...INICIO,
    {
      elemento: tecla("="),
      titulo: "Igual",
      texto: "Calcula la cuenta (también con Intro o con =). Por ejemplo, para saber cuánto es 120 € con un 21 % de IVA: 120 × 1,21 = 145,2.",
    },
    {
      elemento: tecla("Volcar"),
      titulo: "Volcar en el campo",
      texto:
        "Como abriste la calculadora desde un campo, empieza con el número que había en él. Al terminar, Volcar (o Ctrl+Intro) calcula y escribe el resultado en ese campo, y se cierra. Debajo de la pantalla ves en qué campo se volcará.",
    },
    ...TECLAS,
    ...FIN,
  ],
};
