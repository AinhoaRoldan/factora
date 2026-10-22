// Tutorial de Artículos (F1). Explica la lista y sus filtros, abre un artículo nuevo de ejemplo y
// recorre la ficha escribiendo datos de muestra (el margen calcula el precio en directo); al final
// cancela, así que no se guarda nada.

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

const TARIFAS = marca("articulo-tarifas");
const margen = (fila: number) => `${TARIFAS} tbody tr:nth-child(${fila}) td:nth-child(2) input`;
const precio = (fila: number) => `${TARIFAS} tbody tr:nth-child(${fila}) td:nth-child(3) input`;

/** Pasos de la ficha. Los datos de ejemplo solo se escriben desde el tutorial completo. */
const PASOS_EDITOR: Paso[] = [
  {
    elemento: EDITOR,
    titulo: "La ficha del artículo",
    texto:
      "Aquí se definen el producto o servicio, sus precios y sus existencias.\n\nIntro salta al campo siguiente, Ctrl+Intro guarda y Esc cancela. Vamos a crear uno de ejemplo, que no se guardará.",
  },
  {
    elemento: marca("articulo-pestanas"),
    titulo: "Pestañas",
    texto: "Si tu empresa trabaja con tallas y colores o con lotes, aquí cambias entre la ficha y esas pestañas. Solo salen al editar un artículo ya guardado.",
  },
  {
    elemento: campo("articulo-codigo"),
    titulo: "Código",
    texto: "Tu código interno del artículo: corto y fácil de teclear, porque es lo que escribirás en las líneas de las facturas. No puede repetirse.",
    escribir: "TAL-800",
  },
  {
    elemento: campo("articulo-descripcion"),
    titulo: "Descripción",
    texto: "El nombre del artículo tal como saldrá en presupuestos, albaranes y facturas.",
    escribir: "Taladro percutor 800 W",
  },
  {
    elemento: campo("articulo-familia"),
    titulo: "Familia",
    texto: "Agrupa artículos parecidos (pinturas, herramientas…) para filtrar la lista, sacar listados o subir precios de un grupo entero. Las familias se crean en Listas.\n\nEn las listas desplegables puedes escribir para ir a una opción («Pi» salta a «Pinturas»); si hay más de 15, lo que escribas filtra la lista (Retroceso borra y Esc quita el filtro).",
  },
  {
    elemento: campo("articulo-codigo_barras"),
    titulo: "Código de barras",
    texto: "El código de barras del envase: con un lector puedes buscar el artículo pasándolo por él. Si es un EAN-13, se comprueba que el último dígito sea correcto.",
    escribir: "8412345678905",
  },
  {
    elemento: campo("articulo-proveedor_id"),
    titulo: "Proveedor habitual",
    texto: "A quién se lo compras normalmente. Sirve para sacar las existencias, el inventario o la tarifa de precios de un solo proveedor. Si tienes muchos, escribe parte de su nombre con la lista abierta para filtrarla.",
  },
  {
    elemento: campo("articulo-referencia_proveedor"),
    titulo: "Referencia del proveedor",
    texto: "El código que usa tu proveedor para este artículo, para que tus pedidos le sean fáciles de entender.",
    escribir: "BX-800",
  },
  {
    elemento: campo("articulo-precio_compra"),
    titulo: "Precio de compra",
    texto: "Lo que te cuesta a ti, sin IVA. A partir de él se calculan los precios de venta que tengan margen.",
    escribir: "45",
  },
  {
    elemento: campo("articulo-iva"),
    titulo: "IVA",
    texto: "El tipo de IVA del artículo: el general es el 21 %, y hay tipos reducidos para alimentos, libros, etc. La lista sale de los datos de tu empresa.",
  },
  {
    elemento: campo("articulo-iva_incluido"),
    titulo: "Precios con IVA incluido",
    texto: "Márcalo si prefieres escribir los precios de venta con el IVA ya sumado, como en una tienda. Factora separa la base y el IVA al facturar.",
  },
  {
    elemento: TARIFAS,
    titulo: "Tres tarifas de venta",
    texto: "Cada artículo puede tener tres precios de venta: por ejemplo, público, profesionales y mayoristas. En la ficha de cada cliente eliges cuál se le aplica.",
  },
  {
    elemento: margen(1),
    titulo: "Margen",
    texto: "El beneficio que quieres sobre la compra, en %. Vamos a poner un 60 %…",
    escribir: "60",
  },
  {
    elemento: precio(1),
    titulo: "El precio se calcula solo",
    texto: "45 € de compra + 60 % = 72 €. Con margen, si mañana cambia el precio de compra, la venta se ajusta sola.\n\nY al revés: si escribes aquí el precio, se recalcula el margen.",
  },
  {
    elemento: margen(2),
    titulo: "Segunda tarifa",
    texto: "Para profesionales, un margen menor: 40 %.",
    escribir: "40",
  },
  {
    elemento: precio(3),
    titulo: "Precio fijo",
    texto: "Si una tarifa no tiene margen, su precio es fijo y no cambia con la compra. Útil para precios redondos de cara al público.",
    escribir: "59,90",
  },
  {
    elemento: campo("articulo-descuento"),
    titulo: "Descuento",
    texto: "Un descuento propio del artículo, que se propone en cada línea donde lo uses.",
  },
  {
    elemento: campo("articulo-comision"),
    titulo: "Comisión",
    texto: "El porcentaje que se lleva un agente o vendedor por vender este artículo, si liquidas comisiones por artículo.",
  },
  {
    elemento: campo("articulo-sin_descuento"),
    titulo: "Siempre sin descuento",
    texto: "Márcalo en artículos que nunca deben rebajarse (ofertas, precios ya ajustados): no se les aplicará el descuento del cliente en sus líneas.",
  },
  {
    elemento: campo("articulo-existencias_iniciales"),
    titulo: "Existencias iniciales",
    texto: "Las unidades que tienes al empezar a usar Factora (o al hacer inventario). Desde ahí, cada compra suma y cada venta resta.",
    escribir: "10",
  },
  {
    elemento: campo("articulo-existencias_minimas"),
    titulo: "Existencias mínimas",
    texto: "Por debajo de esta cantidad, el artículo sale en rojo y en el filtro «Bajo mínimos»: es la señal para volver a pedir.",
    escribir: "3",
  },
  {
    elemento: campo("articulo-existencias"),
    titulo: "Existencias actuales",
    texto: "Las que hay ahora mismo: iniciales más compras menos ventas. Las calcula Factora; no se escriben a mano.",
  },
  {
    elemento: campo("articulo-notas"),
    titulo: "Observaciones internas",
    texto: "Notas solo para ti: dónde está en el almacén, avisos de garantía… No salen en ningún documento.",
    escribir: "Estantería B, segunda balda.",
  },
  {
    elemento: `${EDITOR} button[type="submit"]`,
    titulo: "Guardar",
    texto: "Guarda el artículo (también con Ctrl+Intro). Si algo no está bien, el campo se marca en rojo y te dice qué falla.",
  },
];

/** Tutorial del editor abierto por el usuario: solo explica, no escribe en su ficha. */
export const tutorialEditorArticulo: DefinicionTutorial = {
  titulo: "Ficha de artículo",
  pasos: PASOS_EDITOR.map(({ escribir: _, ...paso }) => paso),
};

export const tutorialArticulos: DefinicionTutorial = {
  titulo: "Artículos",
  alSalir: () => (editorAbierto() ? cerrarEditor() : undefined),
  pasos: [
    {
      titulo: "Bienvenido a Artículos",
      texto: "Aquí guardas los productos y servicios que vendes, con sus precios y existencias. Al hacer una factura, basta con escribir el código y se rellenan solos.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("lista"),
      antes: cerrarEditor,
      titulo: "La lista de artículos",
      texto: "Todos tus artículos con su compra, su primera tarifa, el IVA y las existencias. Si las existencias salen en rojo, está por debajo del mínimo.\n\nMuévete con ↑ y ↓; Intro o doble clic abre la ficha.",
    },
    {
      elemento: marca("buscar"),
      antes: cerrarEditor,
      titulo: "Buscar",
      texto: "Escribe parte del código, la descripción, la referencia del proveedor o el código de barras (también puedes pasar el lector). Atajo: / o Ctrl+F.",
    },
    {
      elemento: "#articulos-familia",
      antes: cerrarEditor,
      titulo: "Filtrar por familia",
      texto: "Muestra solo los artículos de una familia.",
    },
    {
      elemento: campo("articulos-bajo-minimos"),
      antes: cerrarEditor,
      titulo: "Bajo mínimos",
      texto: "Muestra solo los artículos que hay que volver a pedir porque quedan menos unidades que su mínimo.",
    },
    {
      elemento: "#menu-editar-articulos",
      antes: cerrarEditor,
      titulo: "Editar en bloque",
      texto: "Cambios a muchos artículos a la vez: subir o bajar precios (por ejemplo, un 3 % a toda una familia), asignar comisiones o poner existencias a cero. Atajo: Alt+E.",
    },
    {
      elemento: marca("editar"),
      antes: cerrarEditor,
      titulo: "Editar",
      texto: "Abre la ficha del artículo seleccionado. Atajo: Intro.",
    },
    {
      elemento: marca("borrar"),
      antes: cerrarEditor,
      titulo: "Borrar",
      texto: "Elimina el artículo seleccionado tras pedirte confirmación. Los documentos ya hechos conservan sus líneas. Atajo: Supr.",
    },
    {
      elemento: marca("nuevo"),
      antes: cerrarEditor,
      clic: true,
      titulo: "Nuevo artículo",
      texto: "Da de alta un producto o servicio. Atajo: Ins.\n\nPulsa «Hazlo por mí» y lo abro yo para enseñarte la ficha.",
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
      elemento: marca("atajos"),
      antes: cerrarEditor,
      titulo: "Atajos de teclado",
      texto: "Abajo tienes siempre las teclas de esta pantalla. Con F1 vuelves a ver este tutorial cuando quieras.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes manejar los artículos. Pulsa F1 en cualquier pantalla para ver su tutorial.",
    },
  ],
};
