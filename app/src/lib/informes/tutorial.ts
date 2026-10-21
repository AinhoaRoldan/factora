// Tutoriales de Listados y de Estadística (F1). La misma pantalla sirve a los dos menús, así que
// hay un tutorial para cada uno. El puntero elige varios informes para enseñar cada clase de
// parámetro; elegir un informe solo cambia lo que se ve (no guarda nada) y al salir se vuelve a
// dejar elegido el que había.

import { esperar, esperarElemento, marca, type DefinicionTutorial, type Paso } from "../tutorial/tutorial.svelte";

const INFORME = marca("informes-informe");
const informe = (id: string) => `${INFORME}[data-informe="${id}"]`;
const parametro = (nombre: string) => `${marca("informes-parametro")}[data-parametro="${nombre}"]`;

/** Deja elegido el informe `id` (como si se pulsara en la lista) y espera a su formulario. */
async function elegirInforme(id: string) {
  const fila = document.querySelector<HTMLElement>(informe(id));
  if (!fila || fila.getAttribute("aria-selected") === "true") return;
  fila.click();
  await esperarElemento(marca("informes-parametros"));
  await esperar(50);
}

/** Recuerda el informe elegido al empezar para dejarlo igual al salir. */
function recordarInforme() {
  let inicial: string | null = null;
  return {
    guardar: () => void (inicial ??= document.querySelector<HTMLElement>(`${INFORME}[aria-selected="true"]`)?.dataset.informe ?? null),
    restaurar: async () => {
      if (inicial) await elegirInforme(inicial);
      inicial = null;
    },
  };
}

/** Paso en el que el puntero pulsa un informe de la lista. */
const pulsarInforme = (id: string, titulo: string, texto: string): Paso => ({ elemento: informe(id), clic: true, titulo, texto });

/** Pasos que explican un parámetro del informe `id` (se elige antes si hace falta). */
const conInforme = (id: string, pasos: Paso[]): Paso[] => pasos.map((p) => ({ ...p, antes: () => elegirInforme(id) }));

const PASO_PERIODO: Paso[] = [
  {
    elemento: parametro("desde"),
    titulo: "Desde",
    texto: "El primer día del periodo que quieres ver. Escribe la fecha (por ejemplo 1/1/2026) o ábrela en el calendario.\n\nSi la dejas vacía, el informe empieza desde el principio.",
  },
  {
    elemento: parametro("hasta"),
    titulo: "Hasta",
    texto: "El último día del periodo. Vacía significa «hasta hoy y lo que venga».\n\nPor ejemplo, para ver el primer trimestre pon desde 1/1 hasta 31/3.",
  },
];

/** Pasos comunes del final: exportar y atajos. */
const PASOS_FINALES: Paso[] = [
  {
    elemento: marca("informes-csv"),
    titulo: "Exportar a CSV",
    texto: "Guarda el informe como fichero CSV, que se abre con una hoja de cálculo (Excel, LibreOffice…) para hacer tus propias cuentas o gráficos. Te pregunta dónde guardarlo. Atajo: Ctrl+E.",
  },
  {
    elemento: marca("informes-pdf"),
    titulo: "Exportar a PDF",
    texto: "Guarda el informe como PDF, listo para imprimir o mandar a tu asesor, y lo abre al terminar. También te pregunta dónde guardarlo. Atajo: Ctrl+P.\n\nLos dos botones se apagan mientras falte algún dato obligatorio.",
  },
  {
    elemento: marca("atajos"),
    titulo: "Atajos de teclado",
    texto: "↑ y ↓ cambian de informe cuando la lista tiene el foco, F5 vuelve a calcular el informe con los datos más recientes y Ctrl+P / Ctrl+E lo exportan.",
  },
];

export function crearTutorialListados(): DefinicionTutorial {
  const recuerdo = recordarInforme();
  return {
    titulo: "Listados",
    alSalir: recuerdo.restaurar,
    pasos: [
      {
        antes: recuerdo.guardar,
        titulo: "Bienvenido a Listados",
        texto: "Aquí sacas listas con los datos que ya tienes en Factora: facturas de un mes, lo que te deben los clientes, la tarifa de precios, el inventario…\n\nNada de lo que hagas aquí cambia tus datos: solo los consulta. Usa → para avanzar, ← para volver y Esc para salir.",
      },
      {
        elemento: marca("informes-lista"),
        titulo: "Los informes",
        texto: "Elige el informe que quieres ver pulsándolo, o con ↑ y ↓. A la derecha aparecen sus datos y el resultado al momento.",
      },
      pulsarInforme(
        "documentos",
        "Listado de documentos",
        "Todas las facturas (o presupuestos, albaranes, tiques…) de un periodo, con su base, su total y lo que queda por cobrar.\n\nPulsa «Hazlo por mí» y lo elijo para enseñarte sus datos.",
      ),
      ...conInforme("documentos", [
        {
          elemento: marca("informes-parametros"),
          titulo: "Los datos del informe",
          texto: "Cada informe pide lo que necesita para hacerse: un periodo, un cliente, una familia… Los marcados con * son obligatorios; los demás, si los dejas vacíos, no filtran nada.\n\nEn cuanto cambias uno, el informe se vuelve a calcular solo.",
        },
        {
          elemento: parametro("tipo"),
          titulo: "Tipo de documento",
          texto: "Qué clase de documento quieres listar: facturas, presupuestos, albaranes, tiques, pedidos a proveedores o gastos.",
        },
        {
          elemento: parametro("serie"),
          titulo: "Serie",
          texto: "Si numeras tus documentos en varias series (por ejemplo, una para la tienda y otra para la web), escribe aquí la serie para ver solo esa. Vacío: todas.",
        },
        {
          elemento: parametro("tercero_id"),
          titulo: "Cliente",
          texto: "Escribe parte del nombre de un cliente y elígelo en la lista para ver solo sus documentos. Si lo dejas vacío salen los de todos.",
        },
        ...PASO_PERIODO,
        {
          elemento: marca("informes-estado"),
          titulo: "Cuántas filas",
          texto: "Aquí ves cuántas filas tiene el resultado o, si falta un dato obligatorio, cuál es.",
        },
        {
          elemento: marca("informes-resultado"),
          titulo: "El resultado",
          texto: "El informe con su título, el periodo y sus columnas; abajo, los totales cuando tienen sentido. Si no sale nada, prueba a ampliar las fechas o quitar filtros.",
        },
      ]),
      pulsarInforme(
        "cobros",
        "Cobros",
        "Cuando una factura se cobra en uno o varios pagos, cada pago es un «plazo» con su fecha de vencimiento. Este informe lista los plazos de tus ventas: lo que te han pagado y lo que te deben.\n\nLo elijo para que veas su filtro.",
      ),
      ...conInforme("cobros", [
        {
          elemento: parametro("pagados"),
          titulo: "Sí, No o Todos",
          texto: "Las preguntas de sí o no se contestan con tres botones: «Sí» (solo los plazos ya cobrados), «No» (solo los pendientes, lo que te deben) o «Todos».\n\n«Pagos» funciona igual con las facturas de tus proveedores: lo que has pagado y lo que debes.",
        },
      ]),
      {
        elemento: marca("informes-lista"),
        titulo: "Más informes de un periodo",
        texto: "• Ventas por forma de pago: cuánto has vendido con cada forma de pago (contado, transferencia, recibo…).\n• Liquidación de agentes: la comisión que corresponde a cada comercial por las facturas de sus clientes.\n• Liquidación de vendedores: lo mismo con las ventas de mostrador (tiques) de cada vendedor.",
      },
      pulsarInforme(
        "tarifa_precios",
        "Tarifa de precios",
        "La lista de tus artículos con su precio, para imprimirla o pasársela a un cliente.\n\nLa elijo para enseñarte las listas desplegables.",
      ),
      ...conInforme("tarifa_precios", [
        {
          elemento: parametro("familia"),
          titulo: "Familia",
          texto: "Para sacar solo los artículos de una familia (pinturas, herramientas…). Las familias se crean en Listas; «Todos» no filtra.",
        },
        {
          elemento: parametro("proveedor_id"),
          titulo: "Proveedor",
          texto: "Solo los artículos cuyo proveedor habitual es el que elijas.",
        },
        {
          elemento: parametro("tarifa"),
          titulo: "Tarifa",
          texto: "Qué precio mostrar: cualquiera de los tres precios de venta del artículo, o el de compra (útil para revisar costes).",
        },
        {
          elemento: parametro("con_iva"),
          titulo: "Con IVA",
          texto: "Si los precios salen con el IVA sumado (lo que paga un particular) o sin él. En «Todos» salen con IVA.",
        },
      ]),
      pulsarInforme(
        "inventario",
        "Inventario valorado",
        "Cuánto vale lo que tienes en el almacén: las existencias de cada artículo por su precio de compra. Te lo pedirá tu asesor al cerrar el año.",
      ),
      ...conInforme("inventario", [
        {
          elemento: parametro("fecha"),
          titulo: "A la fecha",
          texto: "Para saber qué había en el almacén un día concreto (por ejemplo, el 31 de diciembre), Factora descuenta las compras y ventas posteriores. Vacío: las existencias de hoy.",
        },
      ]),
      pulsarInforme("listado_clientes", "Listado de clientes", "Tus clientes con sus datos de contacto. Lo elijo para ver cómo se filtran."),
      ...conInforme("listado_clientes", [
        {
          elemento: parametro("agente_id"),
          titulo: "Agente",
          texto: "Solo los clientes que lleva un comercial concreto.",
        },
        {
          elemento: parametro("ruta"),
          titulo: "Ruta",
          texto: "Solo los clientes de una ruta o zona de reparto.",
        },
        {
          elemento: parametro("codigo_postal"),
          titulo: "Código postal",
          texto: "Escribe el principio del código postal: con «09» salen todos los de la provincia de Burgos; con «09400», solo los de ese código.",
        },
      ]),
      pulsarInforme(
        "existencias_lotes",
        "Existencias por lote",
        "Si vendes productos con lote (alimentos, medicamentos…), cuántas unidades quedan de cada lote. Lo elijo para enseñarte el buscador de artículos.",
      ),
      ...conInforme("existencias_lotes", [
        {
          elemento: parametro("codigo"),
          titulo: "Artículo",
          texto: "Escribe el código o parte de la descripción y elige el artículo en la lista. Vacío: todos los artículos con lotes.",
        },
      ]),
      {
        elemento: marca("informes-lista"),
        titulo: "Y además…",
        texto: "• Listado de existencias: cuántas unidades tienes de cada artículo; puede mostrar solo los que están por debajo del mínimo.\n• Listado de proveedores.\n• Existencias por talla y color, si trabajas con ropa o calzado.\n• Caducidad de lotes: los lotes que caducan antes de una fecha.",
      },
      ...PASOS_FINALES,
      {
        titulo: "¡Listo!",
        texto: "Ya sabes sacar listados. Los informes de ventas y beneficios están en Estadística, con su propio tutorial (F1).",
      },
    ],
  };
}

export function crearTutorialEstadistica(): DefinicionTutorial {
  const recuerdo = recordarInforme();
  return {
    titulo: "Estadística",
    alSalir: recuerdo.restaurar,
    pasos: [
      {
        antes: recuerdo.guardar,
        titulo: "Bienvenido a Estadística",
        texto: "Aquí ves cómo va tu negocio: qué artículos se venden más, quiénes son tus mejores clientes y cuánto ganas con cada producto.\n\nSolo se cuentan las facturas y tiques ya emitidos (las rectificativas restan). Nada de lo que hagas aquí cambia tus datos.",
      },
      {
        elemento: marca("informes-lista"),
        titulo: "Los informes",
        texto: "Elige el que quieras pulsándolo o con ↑ y ↓; el resultado aparece a la derecha.",
      },
      pulsarInforme(
        "consumo_articulos",
        "Consumo de artículos",
        "Cuántas unidades has vendido de cada artículo y por cuánto dinero (sin IVA), de más a menos.\n\nPulsa «Hazlo por mí» y lo elijo.",
      ),
      ...conInforme("consumo_articulos", [
        ...PASO_PERIODO,
        {
          elemento: marca("informes-resultado"),
          titulo: "El resultado",
          texto: "Una fila por artículo con sus unidades y su importe, y los totales al final.",
        },
      ]),
      pulsarInforme("consumo_clientes", "Consumo de clientes", "Cuánto te ha comprado cada cliente en el periodo y en cuántos documentos. Así sabes quiénes son tus mejores clientes."),
      pulsarInforme(
        "consumidores_articulo",
        "Consumidores de un artículo",
        "Lo contrario: eliges un artículo y ves qué clientes lo compran y cuánto. Útil para avisarles de una oferta o de un cambio de precio.",
      ),
      ...conInforme("consumidores_articulo", [
        {
          elemento: parametro("codigo"),
          titulo: "Artículo (obligatorio)",
          texto: "El asterisco indica que este dato hace falta: escribe el código o parte de la descripción y elige el artículo. Hasta entonces no hay informe.",
        },
        {
          elemento: marca("informes-estado"),
          titulo: "Lo que falta",
          texto: "Mientras falte un dato obligatorio, aquí se te dice cuál, y los botones de exportar se quedan apagados.",
        },
      ]),
      pulsarInforme(
        "beneficio",
        "Cálculo del beneficio",
        "Lo que has ganado con cada artículo: lo vendido menos lo que te costaron esas unidades, y el margen en %.\n\nEl coste sale del precio medio al que lo compraste en tus gastos; si nunca lo has comprado con ese código, el coste aparece como «—».",
      ),
      pulsarInforme("consumo_variantes", "Consumo por talla y color", "Para tiendas de ropa o calzado: cuántas unidades se venden de cada talla y color de cada artículo."),
      pulsarInforme(
        "trazar_lote",
        "Trazar un lote",
        "Si un proveedor te avisa de que un lote está defectuoso, este informe te dice a qué clientes se lo vendiste y de quién lo recibiste.",
      ),
      ...conInforme("trazar_lote", [
        {
          elemento: parametro("codigo"),
          titulo: "Artículo",
          texto: "El artículo del lote que buscas.",
        },
        {
          elemento: parametro("lote"),
          titulo: "Lote",
          texto: "El código del lote tal como figura en el envase, por ejemplo L-2026-01. Los dos datos son obligatorios.",
        },
      ]),
      ...PASOS_FINALES,
      {
        titulo: "¡Listo!",
        texto: "Ya sabes consultar tus estadísticas. Los listados de documentos, cobros, precios o inventario están en Listados, con su propio tutorial (F1).",
      },
    ],
  };
}

export const tutorialListados = crearTutorialListados();
export const tutorialEstadistica = crearTutorialEstadistica();
