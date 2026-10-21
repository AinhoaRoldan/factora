// Tutorial de Etiquetas (F1). Recorre las etiquetas de correspondencia y, cambiando a «Artículos»
// (solo cambia lo que se ve), las de precio y código de barras; después la hoja de etiquetas.
// No genera el PDF ni cambia ningún dato, y al salir deja elegido el tipo que había.

import { campo, elegirOpcion, marca, recordarOpcion, type DefinicionTutorial, type Paso } from "../tutorial/tutorial.svelte";

const TIPO = marca("etiquetas-tipo");
const tipoInicial = recordarOpcion(TIPO);

const en = (tipo: "Correspondencia" | "Artículos", pasos: Paso[]): Paso[] => pasos.map((p) => ({ ...p, antes: () => elegirOpcion(TIPO, tipo) }));

export const tutorialEtiquetas: DefinicionTutorial = {
  titulo: "Etiquetas",
  alSalir: tipoInicial.restaurar,
  pasos: [
    {
      antes: tipoInicial.guardar,
      titulo: "Bienvenido a Etiquetas",
      texto: "Aquí imprimes etiquetas adhesivas en hojas A4: con la dirección de tus clientes o proveedores para los sobres, o con el precio y el código de barras de tus artículos para ponerlos en la tienda.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    ...en("Correspondencia", [
      {
        elemento: TIPO,
        titulo: "Tipo de etiqueta",
        texto: "• Correspondencia: nombre y dirección, para enviar cartas o paquetes.\n• Artículos: descripción, precio y código de barras.\n\nEmpezamos por las de correspondencia.",
      },
      {
        elemento: marca("etiquetas-fichero"),
        titulo: "Clientes o proveedores",
        texto: "A quién van dirigidas las etiquetas: a tus clientes o a tus proveedores.",
      },
      {
        elemento: campo("etq-texto"),
        titulo: "Buscar",
        texto: "Escribe parte del código, del nombre o del NIF para quedarte con unos pocos. Vacío: todos.",
      },
      {
        elemento: campo("etq-cp"),
        titulo: "Código postal",
        texto: "El principio del código postal, para hacer etiquetas solo de una zona: con «28» salen los de la provincia de Madrid.",
      },
      {
        elemento: campo("etq-agente"),
        titulo: "Agente",
        texto: "Solo los clientes que lleva un comercial.",
      },
      {
        elemento: campo("etq-ruta"),
        titulo: "Ruta",
        texto: "Solo los clientes de una ruta de reparto.",
      },
      {
        elemento: campo("etq-copias"),
        titulo: "Etiquetas de cada uno",
        texto: "Cuántas etiquetas iguales quieres de cada destinatario, por ejemplo 2 si envías dos paquetes.",
      },
      {
        elemento: marca("etiquetas-buscar"),
        titulo: "Buscar",
        texto: "Aplica los filtros y rellena la lista de abajo. Atajo: F5.",
      },
      {
        elemento: marca("etiquetas-lista"),
        titulo: "La lista",
        texto: "Lo que se va a imprimir. Quita la marca de la izquierda a quien no quieras incluir y cambia en la última columna cuántas etiquetas quieres de cada uno.",
      },
      {
        elemento: marca("etiquetas-marcar"),
        titulo: "Todos o ninguno",
        texto: "Marca o desmarca toda la lista de golpe. Útil para empezar con «Ninguno» y marcar solo unos pocos.",
      },
      {
        elemento: `${TIPO} [role="radio"]:nth-child(2)`,
        clic: true,
        titulo: "Etiquetas de artículos",
        texto: "Ahora las de los artículos. Pulsa «Hazlo por mí» y cambio a ellas (solo cambia lo que se ve).",
      },
    ]),
    ...en("Artículos", [
      {
        elemento: campo("etq-texto"),
        titulo: "Código o descripción",
        texto: "Para quedarte con unos artículos concretos. Vacío: todos.",
      },
      {
        elemento: campo("etq-familia"),
        titulo: "Familia",
        texto: "Solo los artículos de una familia, por ejemplo cuando pones precio a una estantería entera.",
      },
      {
        elemento: campo("etq-proveedor"),
        titulo: "Proveedor",
        texto: "Solo los artículos de un proveedor: muy práctico cuando acaba de llegarte su pedido.",
      },
      {
        elemento: campo("etq-tarifa"),
        titulo: "Precio de la tarifa",
        texto: "Cuál de los tres precios de venta del artículo se imprime en la etiqueta.",
      },
      {
        elemento: campo("etq-simbologia"),
        titulo: "Código de barras",
        texto: "El tipo de código de barras:\n• EAN-13: el de casi todos los productos de supermercado (13 cifras).\n• EAN-8: la versión corta, para envases pequeños.\n• Code39: admite letras además de números.\n• Óptima: Factora elige el que ocupe menos.\n\nSi el código de un artículo no se puede escribir con el tipo elegido, su etiqueta sale sin barras y la lista te avisa en rojo.",
      },
      {
        elemento: campo("etq-iva"),
        titulo: "Precio con IVA",
        texto: "Márcalo para que el precio incluya el IVA, que es lo que paga el cliente en la tienda.",
      },
      {
        elemento: campo("etq-variantes"),
        titulo: "Una por talla y color",
        texto: "Solo aparece si tu empresa trabaja con tallas o colores. Márcalo y cada artículo con tallas o colores sale una vez por cada combinación (por ejemplo, «Talla 40 · Granate»), con la talla y el color impresos y su propio código de barras, el que lleva el artículo, la talla y el color. Así el lector reconoce la combinación exacta al vender.\n\nEn la lista puedes elegir qué combinaciones imprimir y cuántas etiquetas de cada una.",
      },
      {
        elemento: marca("etiquetas-lista"),
        titulo: "La lista de artículos",
        texto: "Cada artículo con su precio y su código. Igual que antes: elige cuáles imprimir y cuántas etiquetas de cada uno (por ejemplo, tantas como unidades tengas en la estantería).",
      },
      {
        elemento: campo("etq-plantilla"),
        titulo: "Formato de la hoja",
        texto: "Las hojas de etiquetas se venden con un número fijo de etiquetas, que viene en la caja: por ejemplo «3 × 8» son 3 columnas y 8 filas de 70 × 37 mm. Elige la tuya; si no está, ajusta las medidas a mano.",
      },
      {
        elemento: campo("etq-filas"),
        titulo: "Filas y columnas",
        texto: "Cuántas etiquetas caben a lo alto y a lo ancho de la hoja.",
      },
      {
        elemento: campo("etq-primera"),
        titulo: "Empezar en",
        texto: "Para aprovechar una hoja ya empezada: si ya usaste las 5 primeras etiquetas, pon 6 y la impresión empezará en la sexta. Se cuentan de izquierda a derecha y de arriba abajo.",
      },
      {
        elemento: campo("etq-margen_superior"),
        titulo: "Márgenes y separaciones",
        texto: "Los milímetros que hay desde el borde de la hoja hasta la primera etiqueta y entre unas etiquetas y otras. Si al imprimir el texto sale descolocado, corrige aquí unos milímetros.",
      },
      {
        elemento: marca("etiquetas-vista"),
        titulo: "Cómo quedará la hoja",
        texto: "Un dibujo de la primera hoja: se distinguen las etiquetas que ya estaban gastadas, las que se van a imprimir y las que quedan libres, y cuántas hojas harán falta.",
      },
      {
        elemento: marca("etiquetas-generar"),
        titulo: "Generar PDF",
        texto: "Prepara el PDF con todas las etiquetas marcadas y lo abre para que lo imprimas. Consejo: prueba primero en una hoja de papel normal y ponla al trasluz sobre la de etiquetas. Atajo: Ctrl+P.",
      },
      {
        elemento: marca("atajos"),
        titulo: "Atajos de teclado",
        texto: "F5 busca, Ctrl+P genera el PDF y F9 abre la calculadora.",
      },
    ]),
    {
      titulo: "¡Listo!",
      texto: "Ya sabes imprimir etiquetas. Al salir dejo la pantalla en el tipo de etiqueta que tenías.",
    },
  ],
};
