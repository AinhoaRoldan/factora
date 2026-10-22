// Tutoriales (F1) de los documentos y del mostrador. La misma pantalla sirve para presupuestos,
// albaranes, facturas, tiques, gastos y pedidos: los pasos se construyen para cada tipo con sus
// propios textos. La demostración abre un documento nuevo de ejemplo, elige cliente, escribe dos
// líneas y enseña los totales; al final lo cancela, así que no se guarda nada. Los botones que
// graban, emiten, convierten, anulan o borran solo se señalan.

import type { TipoDocumento } from "../tipos";
import {
  campo,
  elegirEnSelector,
  esperar,
  esperarElemento,
  esperarQue,
  fijarCampo,
  marca,
  pulsarYa,
  type DefinicionTutorial,
  type Paso,
} from "../tutorial/tutorial.svelte";
import { TIPOS, type ConfigTipo } from "./configuracion";

/** Panel del editor de documentos. */
export const EDITOR_DOCUMENTO = '[role="dialog"][aria-labelledby="documento-titulo"]';

const LINEAS = marca("documento-lineas");
const celda = (fila: number, columna: string) => `${LINEAS} [data-fila="${fila}"][data-col="${columna}"]`;
const entradaCelda = (fila: number, columna: string) => `${celda(fila, columna)} input`;

// --- Preparación de la demostración ---

const documentoAbierto = () => document.querySelector(EDITOR_DOCUMENTO) !== null;

/** Abre un documento nuevo con el botón «Nuevo…» de la lista, si no hay ya uno abierto. */
async function abrirNuevo() {
  if (documentoAbierto()) return;
  pulsarYa(marca("documento-nuevo"));
  await esperarElemento(EDITOR_DOCUMENTO);
}

/** Cierra el documento con «Cancelar»: este editor no pide confirmación, no se guarda nada. */
async function cerrarDocumento() {
  if (!documentoAbierto()) return;
  pulsarYa(marca("documento-cancelar"));
  await esperarQue(() => !documentoAbierto(), 800);
}

async function irPestana(pestana: "generales" | "comerciales") {
  const boton = document.getElementById(`pestana-${pestana}`);
  if (!boton || boton.getAttribute("aria-selected") === "true") return;
  boton.click();
  await esperar(30);
}

const entradaCliente = () => document.querySelector<HTMLInputElement>(`${EDITOR_DOCUMENTO} input#documento-tercero`);

/** Abre la lista del buscador con todos los clientes (como Alt+↓), si aún no hay cliente. */
async function abrirListaClientes() {
  const entrada = entradaCliente();
  if (!entrada || entrada.value.trim()) return;
  // Sin el foco en el campo, la lista no se cierra al pulsar los botones del tutorial.
  if (document.activeElement === entrada) {
    entrada.blur();
    await esperar(150);
  }
  if (!document.querySelector(marca("buscador-cliente-resultados"))) {
    entrada.value = "";
    entrada.dispatchEvent(new Event("input", { bubbles: true }));
  }
  await esperarElemento("#documento-tercero-resultado-0", 2000);
}

/** Elige el primer cliente del fichero; si cambia condiciones ya puestas, aplica las suyas. */
async function elegirPrimerCliente() {
  const entrada = entradaCliente();
  if (!entrada || entrada.value.trim()) return;
  await abrirListaClientes();
  if (!pulsarYa("#documento-tercero-resultado-0")) return;
  await esperarQue(() => Boolean(entradaCliente()?.value.trim()) || document.querySelector(marca("documento-aplicar-propuesta")) !== null);
  pulsarYa(marca("documento-aplicar-propuesta"));
}

/** Deja solo la primera línea, para que «Añadir línea» cree siempre la segunda. */
async function dejarUnaLinea() {
  for (let i = 0; i < 20; i++) {
    const borrar = [...document.querySelectorAll<HTMLButtonElement>(`${LINEAS} button[aria-label^="Borrar la línea"]`)];
    if (borrar.length <= 1) return;
    borrar.at(-1)!.click();
    await esperar(20);
  }
}

/** Pone el 4 % a la segunda línea (si la empresa tiene ese tipo) para ver dos tipos de IVA. */
async function ivaReducidoSegundaLinea() {
  if (!document.getElementById("linea-1-iva")) return;
  await elegirEnSelector("linea-1-iva", (etiqueta) => /^4([,.]0+)?\s*%/.test(etiqueta));
}

// --- Textos de cada tipo ---

interface Ejemplo {
  linea1: string;
  linea2: string;
  notas: string;
}

const EJEMPLO_VENTA: Ejemplo = {
  linea1: "Juego de 6 vasos de cristal",
  linea2: "Libro de recetas",
  notas: "Entregar por la mañana.",
};

const EJEMPLO_COMPRA: Ejemplo = {
  linea1: "Paquete de folios A4",
  linea2: "Manual de contabilidad",
  notas: "Factura recibida por correo electrónico.",
};

interface Palabras {
  c: ConfigTipo;
  /** «la factura», «el albarán». */
  el: string;
  /** «de la factura», «del albarán». */
  del: string;
  /** «una», «un». */
  uno: string;
  /** «nueva», «nuevo». */
  nuevo: string;
  /** «cliente», «proveedor». */
  tercero: string;
  /** «cobrar», «pagar». */
  cobrar: string;
  fiscal: boolean;
}

function palabras(tipo: TipoDocumento): Palabras {
  const c = TIPOS[tipo];
  return {
    c,
    el: `${c.articulo} ${c.singular}`,
    del: `${c.articulo === "la" ? "de la" : "del"} ${c.singular}`,
    uno: c.femenino ? "una" : "un",
    nuevo: c.femenino ? "nueva" : "nuevo",
    tercero: c.tercero.toLowerCase(),
    cobrar: c.compra ? "pagar" : "cobrar",
    fiscal: tipo === "factura" || tipo === "tique",
  };
}

const INTRO: Record<TipoDocumento, string> = {
  presupuesto:
    "Un presupuesto es la oferta que le das a un cliente antes de que compre: qué le venderías y por cuánto. No es una venta ni cuenta para Hacienda. Si el cliente lo acepta, lo conviertes en albarán o en factura sin volver a escribir nada.",
  albaran:
    "El albarán es el papel que acompaña a la mercancía que entregas: deja constancia de qué se llevó el cliente y cuándo. Más adelante (por ejemplo, a fin de mes) juntas los albaranes de cada cliente en una sola factura.",
  factura:
    "La factura es el documento con el que cobras una venta y el que cuenta para Hacienda: con tus facturas se calcula el IVA que debes declarar. Aquí ves todas las que has hecho, cuáles te han pagado y cuánto te deben.",
  tique:
    "Los tiques son las ventas rápidas de mostrador. Son facturas simplificadas: no necesitan los datos del cliente y cuentan para Hacienda como las facturas. Normalmente se hacen desde la pantalla Mostrador; aquí los consultas y los gestionas.",
  gasto:
    "Aquí apuntas las facturas que te hacen tus proveedores: compras de género, alquiler, luz, teléfono, gestoría… Sirven para descontar el IVA que has pagado y para que el IRPF se calcule sobre tu beneficio real.",
  pedido_proveedor:
    "Un pedido a proveedor recoge lo que le encargas para reponer el almacén. Cuando llega la mercancía lo marcas como recibido y, cuando llega su factura, lo conviertes en un gasto.",
};

const ESTADOS: Record<TipoDocumento, string> = {
  presupuesto:
    "La columna Estado dice en qué punto está cada presupuesto:\n• Abierto: esperando respuesta del cliente.\n• Aceptado: ya se convirtió en albarán o factura.\n\nLa columna S/F marca con un punto los que siguen sin aceptar y con una F los convertidos.",
  albaran:
    "La columna Estado dice en qué punto está cada albarán:\n• Pendiente: falta cobrarlo.\n• Vencido: algún plazo pasó de fecha sin cobrarse.\n• Cobrado: está pagado.\n• Facturado: ya se pasó a una factura, que es la que se cobra.\n\nLa columna S/F marca con un punto los que siguen sin facturar y con una F los facturados.",
  factura:
    "La columna Estado es la vida de una factura:\n• Borrador: aún no tiene número; se puede cambiar o borrar.\n• Pendiente: emitida y sin cobrar del todo.\n• Vencida: algún plazo pasó de fecha sin cobrarse.\n• Cobrada: todos sus plazos cobrados.\n• Anulada: conserva su número pero no cuenta (sale en gris).\n• Rectificada: tiene una factura rectificativa que la corrige.",
  tique:
    "La columna Estado dice en qué punto está cada tique:\n• Borrador: sin número todavía.\n• Cobrado: lo normal, porque en el mostrador se cobra en el acto.\n• Pendiente o Vencido: quedó algo por cobrar.\n• Facturado: el cliente pidió factura y el tique pasó a ella.\n• Anulado: conserva su número pero no cuenta.\n\nLa columna S/F marca con un punto los que siguen sin facturar.",
  gasto:
    "La columna Estado dice si ya has pagado cada gasto:\n• Pendiente: falta pagarlo.\n• Vencido: algún plazo pasó de fecha sin pagarse.\n• Pagado: todos sus plazos pagados.",
  pedido_proveedor:
    "La columna Estado dice en qué punto está cada pedido:\n• Abierto: esperando la mercancía o la factura del proveedor.\n• Facturado: ya se convirtió en un gasto.\n\nLa columna S/F marca con un punto los que siguen sin facturar.",
};

const FACTURAR: Partial<Record<TipoDocumento, string>> = {
  presupuesto:
    "Convierte presupuestos aceptados en facturas o en albaranes de una vez. Factora genera un documento por cliente con las mismas líneas y deja el presupuesto como aceptado.",
  albaran:
    "Junta los albaranes sin facturar y genera una factura por cliente: lo habitual es hacerlo a fin de mes. Los albaranes quedan como facturados.",
  tique:
    "Si un cliente te pide factura de lo que compró, conviertes sus tiques en una factura a su nombre. Los tiques facturados no cuentan dos veces en los impuestos.",
  pedido_proveedor:
    "Cuando llega la factura del proveedor, convierte el pedido en un gasto con las mismas líneas. El pedido queda como facturado.",
};

const BORRAR_LISTA: Record<TipoDocumento, string> = {
  presupuesto: "Borra el presupuesto seleccionado tras pedirte confirmación. No se puede si ya está aceptado. Atajo: Supr.",
  albaran: "Borra el albarán seleccionado tras pedirte confirmación. No se puede si ya está facturado. Atajo: Supr.",
  factura:
    "Solo se pueden borrar los borradores. Una factura emitida no se borra nunca (lo exige la ley): se anula o se corrige con una rectificativa. Atajo: Supr.",
  tique: "Solo se pueden borrar los borradores; un tique emitido se anula. Atajo: Supr.",
  gasto: "Borra el gasto seleccionado tras pedirte confirmación. Atajo: Supr.",
  pedido_proveedor: "Borra el pedido seleccionado tras pedirte confirmación. No se puede si ya está facturado. Atajo: Supr.",
};

const CONVERTIR: Partial<Record<TipoDocumento, string>> = {
  presupuesto:
    "«Aceptar → albarán» y «Aceptar → factura»: cuando el cliente dice que sí, generas el albarán o la factura con las mismas líneas y fecha de hoy. La factura sale ya emitida. El presupuesto queda aceptado y ya no se puede cambiar.",
  albaran: "«Facturar» genera la factura de este albarán, ya emitida y con fecha de hoy. El albarán queda facturado y ya no se puede cambiar.",
  pedido_proveedor:
    "«Facturar (gasto)» genera el gasto de este pedido cuando llega la factura del proveedor. El nº de referencia pasa a ser el nº de factura del gasto.",
};

// --- Pasos de la ficha ---

interface PasoFicha extends Paso {
  pestana: "generales" | "comerciales";
  /** Texto que solo se añade en la demostración («Escribo…», «Hago clic…»). */
  demo?: string;
  /** Prepara la demostración (elegir cliente…). */
  preparar?: () => Promise<void>;
  /** Paso que solo tiene sentido en la demostración. */
  soloDemo?: boolean;
}

function pasosFicha(tipo: TipoDocumento): PasoFicha[] {
  const p = palabras(tipo);
  const { c } = p;
  const ejemplo = c.compra ? EJEMPLO_COMPRA : EJEMPLO_VENTA;
  const pasos: PasoFicha[] = [];
  const g = (paso: Omit<PasoFicha, "pestana">) => pasos.push({ pestana: "generales", ...paso });
  const com = (paso: Omit<PasoFicha, "pestana">) => pasos.push({ pestana: "comerciales", ...paso });

  g({
    elemento: EDITOR_DOCUMENTO,
    titulo: `La ficha ${p.del}`,
    texto: `Arriba hay dos pestañas: «Datos generales» (${p.tercero}, líneas y totales) y «Datos comerciales» (forma de pago, plazos y notas). Ctrl+Tab pasa de una a otra.\n\nIntro salta al campo siguiente, Ctrl+Intro ${p.fiscal ? "emite" : "guarda"} y Esc cierra sin guardar.`,
    demo: `Vamos a hacer ${p.uno} ${p.c.singular} de ejemplo paso a paso. Al final lo cancelaremos: no se guardará nada.`,
  });
  g({
    elemento: marca("documento-bloqueo"),
    titulo: "Solo lectura",
    texto: `Este documento ya no se puede modificar, y aquí se explica por qué (emitido, anulado, convertido…). Los botones de abajo muestran lo que sí puedes hacer con él.`,
  });
  g({
    elemento: campo("documento-numero"),
    titulo: "Número",
    texto: p.fiscal
      ? `${capital(p.el)} recibe su número al emitirse: el siguiente de su serie y año, sin huecos, como exige Hacienda. Mientras es borrador no tiene número; aquí ves el que le tocaría.\n\nEl número empieza por el año: 2600012 es ${p.c.femenino ? "la" : "el"} 12 de 2026.`
      : `Lo pone Factora: el siguiente de la serie y del año. Aquí ves el que le tocará al guardar.\n\nEl número empieza por el año: 2600012 es el 12 de 2026.`,
  });
  g({
    elemento: campo("documento-fecha"),
    titulo: "Fecha",
    texto: `Sale la de hoy. Puedes escribirla (15/3/2026, o solo 15/3) o elegirla en el calendario. Su año decide la numeración${p.fiscal || tipo === "gasto" ? " y su trimestre, en qué declaración de IVA entra" : ""}.`,
  });
  g({
    elemento: campo("documento-fecha-operacion"),
    titulo: "Fecha de operación",
    texto: "Solo si la entrega o el trabajo se hizo antes de la fecha del documento: por ejemplo, si el 2 de abril facturas un trabajo terminado en marzo. No puede ser posterior a la fecha. Lo normal es dejarla vacía.",
  });
  g({
    elemento: campo("documento-serie"),
    titulo: "Serie",
    texto: "La serie se elige en la lista antes de crear el documento (el selector de series de arriba); aquí solo se muestra. «General» es la serie sin letras.",
  });

  // Cliente o proveedor.
  if (c.compra) {
    g({
      elemento: campo("documento-tercero"),
      titulo: "Proveedor",
      texto: `Escribe parte del nombre, del código o del NIF y elige en la lista con ↑ ↓ e Intro (o con un clic): se copian sus datos y su retención${tipo === "gasto" ? ", y su epígrafe de gasto habitual" : ""}. También puedes escribir un proveedor que no está en el fichero, tal como figura en su factura.`,
      escribir: "Almacenes Duero, S.A.",
    });
    g({
      elemento: campo("documento-nif"),
      titulo: "NIF",
      texto: "El NIF o CIF del proveedor. Es necesario para el libro de facturas recibidas y para la declaración anual de operaciones con terceros (modelo 347).",
      escribir: "B09123456",
    });
  } else if (tipo === "tique") {
    g({
      elemento: campo("documento-tercero"),
      titulo: "Cliente (opcional)",
      texto: "Un tique no necesita cliente. Si quieres dejarlo identificado, escribe parte de su nombre, código o NIF y elígelo en la lista. Lo dejamos vacío.",
    });
  } else {
    g({
      elemento: campo("documento-tercero"),
      titulo: "Cliente",
      texto: `A quién va dirigido ${p.el}. Escribe parte del nombre, del código o del NIF y elige en la lista con ↑ ↓ e Intro (o con un clic). Con Alt+↓ ves la lista completa.\n\nAl elegirlo se copian sus datos y sus condiciones, su agente y su descuento habitual, y las líneas toman los precios de su tarifa. También puedes escribir un cliente que no está en el fichero.`,
      demo: "Abro la lista de tus clientes.",
      preparar: abrirListaClientes,
    });
    g({
      elemento: marca("buscador-cliente-resultados"),
      titulo: "Elegir el cliente",
      texto: "Cada fila muestra el código, el nombre, el NIF y la población. Al avanzar elijo el primero de la lista.",
      preparar: abrirListaClientes,
      soloDemo: true,
    });
    g({
      elemento: campo("documento-nif"),
      titulo: "NIF",
      texto:
        tipo === "factura"
          ? "Se rellena al elegir el cliente. En una factura es obligatorio: sin NIF no se puede emitir. Si el cliente es un particular sin NIF, hazle un tique."
          : "Se rellena al elegir el cliente. Aquí no es obligatorio, pero lo necesitarás si luego lo pasas a factura.",
      preparar: elegirPrimerCliente,
    });
  }
  if (tipo !== "tique") {
    g({
      elemento: campo("documento-direccion"),
      titulo: "Dirección",
      texto: `La dirección, el código postal, la población y la provincia ${c.compra ? "del proveedor" : "del cliente, que salen impresos en el documento"}. Si cambias algo aquí, cambia solo en este documento, no en la ficha.`,
      preparar: c.compra ? undefined : elegirPrimerCliente,
    });
  }

  // Condiciones.
  g({
    elemento: marca("documento-condiciones"),
    titulo: "Condiciones",
    texto: c.compra
      ? "Casillas que cambian cómo se calculan los impuestos de este documento."
      : `Casillas que cambian cómo se calculan los impuestos. ${tipo === "tique" ? "" : "Al elegir el cliente se marcan solas según su ficha; normalmente no tendrás que tocarlas."}`,
  });
  g({
    elemento: campo("documento-re"),
    titulo: "Recargo de equivalencia",
    texto: c.compra
      ? "Márcalo si tu empresa tributa en recargo de equivalencia (comercio minorista): el proveedor te cobra el recargo además del IVA. Viene marcado si así lo indica la ficha de tu empresa."
      : "Para clientes que son pequeños comercios en recargo de equivalencia: a cada tipo de IVA se le suma su recargo (5,2 % sobre el 21 %, 1,4 % sobre el 10 % y 0,5 % sobre el 4 %).",
  });
  g({
    elemento: campo("documento-retiene"),
    titulo: "Retención de IRPF",
    texto: c.compra
      ? "Márcalo si el proveedor es un profesional que te factura con retención (una gestoría, un abogado…) o es el alquiler del local. Lo retenido se resta del total y lo ingresas tú a Hacienda."
      : "Si eres profesional y le facturas a una empresa, el cliente te retiene un porcentaje para Hacienda. Al marcarlo aparece el porcentaje (el de tu empresa, normalmente el 15 %) y se resta del total.",
  });
  g({
    elemento: campo("documento-exento"),
    titulo: "Exento de IVA",
    texto: "Para operaciones sin IVA, como algunas ventas al extranjero: todas las líneas pasan al 0 %. No se puede combinar con el recargo. Si dudas, pregunta a tu asesor.",
  });
  g({
    elemento: campo("documento-iva-incluido"),
    titulo: "Precios con IVA incluido",
    texto: "Márcalo si los precios que escribes ya llevan el IVA dentro, como en una etiqueta de tienda. Factora saca la base hacia atrás: 12,10 € con el 21 % incluido son 10,00 € de base y 2,10 € de IVA.",
  });
  if (tipo === "gasto") {
    g({
      elemento: campo("documento-referencia"),
      titulo: "Nº de factura del proveedor",
      texto: "El número que trae la factura que te ha dado el proveedor. Es obligatorio: con él la encontrarás entre tus papeles y sale en el libro de facturas recibidas.",
      escribir: "F-2026/0457",
    });
    g({
      elemento: campo("documento-epigrafe"),
      titulo: "Epígrafe",
      texto: "Clasifica el gasto: compras, alquileres, suministros… Si el proveedor tiene un epígrafe habitual en su ficha, se pone solo al elegirlo. La lista de epígrafes es la de los datos de tu empresa. Sirve para ordenar los gastos en libros e informes; por ejemplo, con los alquileres se calculan las retenciones de arrendamientos (modelos 115 y 180).",
    });
    g({
      elemento: campo("documento-deducible"),
      titulo: "Deducible",
      texto: "Viene marcado. Desmárcalo si el gasto no es de tu actividad: seguirá apuntado en el libro, pero no restará IVA ni contará como gasto en el IRPF.",
    });
  }
  if (tipo === "pedido_proveedor") {
    g({
      elemento: campo("documento-referencia"),
      titulo: "Referencia del proveedor",
      texto: "La referencia que te da el proveedor para este pedido. Al facturar el pedido pasa al gasto como nº de factura (puedes cambiarla entonces).",
      escribir: "PED-0031",
    });
    g({
      elemento: campo("documento-recibido"),
      titulo: "Mercancía recibida",
      texto: "Márcalo cuando llegue la mercancía: las existencias de los artículos del pedido suben en el almacén. Mientras no lo marques, el pedido no mueve el almacén.",
    });
  }

  // Líneas.
  g({
    elemento: LINEAS,
    titulo: "Las líneas",
    texto: `Cada línea es un producto o un servicio. El importe de cada una se calcula solo.\n\nTeclas: Intro pasa a la casilla siguiente (y en la última crea otra línea), ↑ ↓ cambian de línea, Ins añade una línea y Ctrl+Supr borra la línea en la que estás.`,
  });
  g({
    elemento: entradaCelda(0, "codigo"),
    titulo: "Código",
    texto: c.compra
      ? "Escribe el código de un artículo (o pasa el lector por su código de barras) y la línea se rellena con su descripción, su precio de compra y su IVA. Si la línea no es de ningún artículo, déjalo vacío y escribe la descripción."
      : "Escribe el código de un artículo (o pasa el lector por su código de barras) y la línea se rellena con su descripción, el precio de la tarifa del cliente, su IVA y su descuento. Si la línea no es de ningún artículo, déjalo vacío y escribe la descripción. Las líneas con artículo descuentan existencias.",
  });
  g({
    elemento: entradaCelda(0, "descripcion"),
    titulo: "Descripción",
    texto: "Lo que vendes, tal como quieres que lo lea quien reciba el documento. Cada línea necesita al menos una descripción o un código.",
    escribir: ejemplo.linea1,
  });
  g({
    elemento: entradaCelda(0, "lote"),
    titulo: "Lote",
    texto: c.compra
      ? "Solo aparece si tu empresa lleva trazabilidad. El lote de la mercancía que entra, con su fecha de caducidad en la columna siguiente: así sabrás después a qué clientes fue cada lote."
      : "Solo aparece si tu empresa lleva trazabilidad. El lote del que sale la mercancía. Con el artículo puesto, Alt+↓ (o la flecha de la casilla) abre la lista de sus lotes con existencias, primero los que caducan antes, con su caducidad y las unidades que quedan; los caducados salen al final, en rojo. También puedes escribir el lote.",
  });
  g({
    elemento: entradaCelda(0, "cantidad"),
    titulo: "Cantidad",
    texto: "Cuántas unidades (u horas, metros…). Admite decimales, como 2,5 horas. Una cantidad negativa resta, por ejemplo, para una devolución.",
    escribir: "4",
  });
  g({
    elemento: entradaCelda(0, "precio"),
    titulo: "Precio",
    texto: "El precio de una unidad, sin IVA (salvo que hayas marcado «Precios con IVA incluido»).",
    escribir: "12,50",
  });
  g({
    elemento: entradaCelda(0, "descuento"),
    titulo: "Descuento de la línea",
    texto: "Un descuento en % solo para esta línea.\n\nEl importe de la línea, a la derecha, es cantidad × precio menos el descuento: 4 × 12,50 = 50,00 €, menos el 10 % = 45,00 €.",
    escribir: "10",
  });
  g({
    elemento: celda(0, "iva"),
    titulo: "Tipo de IVA",
    texto: "El IVA de esta línea. Sale el tipo habitual de tu empresa; si el producto lleva uno reducido, elígelo en la lista. Los tipos disponibles se configuran en los datos de la empresa.",
  });
  g({
    elemento: marca("documento-anadir-linea"),
    titulo: "Añadir línea",
    texto: "Añade una línea al final (también con Ins).",
    demo: "Hago clic para añadir la segunda línea.",
    preparar: dejarUnaLinea,
    clic: true,
  });
  g({
    elemento: entradaCelda(1, "descripcion"),
    titulo: "Segunda línea",
    texto: "Escribo otro producto: un libro, que en España lleva el IVA superreducido del 4 %.",
    escribir: ejemplo.linea2,
    soloDemo: true,
  });
  g({
    elemento: entradaCelda(1, "precio"),
    titulo: "Su precio",
    texto: "La cantidad se queda en 1; solo pongo el precio.",
    escribir: "30",
    soloDemo: true,
  });
  g({
    elemento: celda(1, "iva"),
    titulo: "Otro tipo de IVA",
    texto: "Le he puesto el 4 % (si tu empresa tiene ese tipo) para que veas cómo se separan los tipos en los totales.",
    preparar: ivaReducidoSegundaLinea,
    soloDemo: true,
  });
  g({
    elemento: marca("documento-comentario"),
    titulo: "Comentario",
    texto: "Añade una línea de solo texto, sin importe (Alt+Ins): para aclaraciones como «Material entregado en obra».",
  });

  // Totales.
  g({
    elemento: marca("documento-totales"),
    titulo: "Los totales",
    texto: `Factora suma las líneas por tipo de IVA y calcula la cuota de cada tipo. Con las líneas del ejemplo: 45,00 € al 21 % (9,45 € de IVA) y 30,00 € al 4 % (1,20 €). Base imponible 75,00 € + IVA 10,65 € = 85,65 € de total.\n\nSi hay recargo de equivalencia aparecen sus columnas y se suma; la retención se resta. Todo se recalcula al momento con cada cambio.`,
  });
  g({
    elemento: campo("documento-descuento"),
    titulo: "Descuento general",
    texto: "Un descuento en % sobre todo el documento, que se aplica a la suma de cada tipo de IVA antes de calcular los impuestos.",
    demo: "Escribo un 5 %: los 45,00 € al 21 % pasan a 42,75 € y los 30,00 € al 4 %, a 28,50 €. Mira cómo baja el total.",
    escribir: "5",
  });
  g({
    elemento: marca("documento-pendiente"),
    titulo: c.compra ? "Pendiente de pago" : "Pendiente de cobro",
    texto: `Lo que falta por ${p.cobrar} de este documento, según los plazos marcados en «Datos comerciales».`,
  });

  // Datos comerciales.
  g({
    elemento: "#pestana-comerciales",
    titulo: "Datos comerciales",
    texto: "La segunda pestaña: cómo se paga y las notas. También se llega con Ctrl+Tab.",
    demo: "Hago clic para verla.",
    clic: true,
  });
  com({
    elemento: campo("documento-forma-pago"),
    titulo: "Forma de pago",
    texto: c.cobros
      ? `Cómo ${c.compra ? "pagarás al proveedor" : "te pagará el cliente"}. Al guardar, el total se reparte en plazos: con «30/60 días», la mitad vence al mes de la fecha y la otra mitad a los dos meses. «Sin indicar» es al contado, un solo plazo con la fecha del documento.\n\nLas formas de pago de la lista se crean y cambian en Listas.\n\nEn las listas desplegables (forma de pago, agente…) puedes escribir para ir a una opción; si hay más de 15, lo que escribas filtra la lista (Retroceso borra y Esc quita el filtro).`
      : `Cómo se pagará. Aquí no se cobra nada, pero la forma de pago se copia al documento en que lo conviertas.`,
    demo: "Elijo «30/60 días».",
    preparar: () => elegirEnSelector("documento-forma-pago", (e) => e === "30/60 días").then(() => undefined),
  });
  if (!c.compra && tipo !== "tique") {
    com({
      elemento: marca("documento-agente"),
      titulo: "Agente y comisión",
      texto: "El agente comercial que se lleva comisión por este documento, con su porcentaje sobre la base. Al elegir el cliente se ponen su agente y su comisión; al cambiar de agente se propone la comisión del agente. Las comisiones se liquidan desde Listados. Para encontrar un agente en una lista larga, escribe parte de su nombre con la lista abierta.",
    });
  }
  com({
    elemento: marca("documento-plazos"),
    titulo: "Plazos",
    texto: c.cobros
      ? `Al guardar aparece cada plazo con su vencimiento y su importe. ${c.compra ? "Cuando pagues uno" : "Cuando te paguen uno"}, marca su casilla «${c.compra ? "Pagado" : "Cobrado"}»: así Factora sabe qué queda pendiente y te avisa de los vencidos. Se puede marcar aunque el documento ya no se pueda modificar.${tipo === "factura" ? "\n\nOjo: una factura al contado también queda pendiente hasta que marques su plazo como cobrado." : ""}`
      : "Los plazos se calculan al guardar, pero aquí solo son informativos: se cobran en el documento en que se convierta.",
  });
  com({
    elemento: campo("documento-notas"),
    titulo: "Observaciones",
    texto: "Un texto libre que sale impreso al pie del documento: condiciones de entrega, validez de la oferta, un agradecimiento…",
    escribir: tipo === "pedido_proveedor" ? "Confirmar el plazo de entrega por teléfono." : ejemplo.notas,
  });
  com({
    elemento: marca("documento-relaciones"),
    titulo: "Documentos relacionados",
    texto: "De qué documentos procede este (por ejemplo, los albaranes de una factura), en cuál se convirtió o qué factura rectifica.",
  });

  // Pie.
  com({
    elemento: marca("documento-editor-salida"),
    titulo: "Imprimir y enviar",
    texto: `Imprimir (Ctrl+P) abre el PDF ${p.del} para imprimirlo o guardarlo. En «Salida» puedes reimprimir un ejemplar al momento o enviarlo por correo.`,
  });
  com({
    elemento: marca("documento-convertir"),
    titulo: "Convertir",
    texto: CONVERTIR[tipo] ?? "Genera el documento siguiente con las mismas líneas.",
  });
  com({
    elemento: marca("documento-editor-rectificar"),
    titulo: "Rectificar",
    texto: "Corrige esta factura emitida con otra factura, la rectificativa, en la serie R: entera (anula todos los importes) o por líneas (devolución parcial). La original no cambia.",
  });
  com({
    elemento: marca("documento-editor-anular"),
    titulo: "Anular",
    texto: `Para ${p.el} que no debió hacerse (cliente equivocado, repetida…): conserva su número pero deja de contar en ventas e impuestos. Pide el motivo.${p.fiscal ? " Se anota en Veri*factu con un registro de anulación." : ""}`,
  });
  com({
    elemento: marca("documento-editor-borrar"),
    titulo: "Borrar",
    texto: `Borra ${p.el} tras pedirte confirmación.${p.fiscal ? " Solo aparece en los borradores." : ""}`,
  });
  if (p.fiscal) {
    com({
      elemento: marca("documento-guardar-borrador"),
      titulo: "Guardar borrador",
      texto: `Guarda ${p.el} sin número para ${c.femenino ? "terminarla" : "terminarlo"} después (Ctrl+G). Un borrador no cuenta para Hacienda y se puede cambiar o borrar.`,
    });
    com({
      elemento: marca("documento-guardar"),
      titulo: "Emitir",
      texto: `Emite ${p.el} (Ctrl+Intro): recibe su número definitivo, cuenta para Hacienda y Factora guarda su registro de Veri*factu a la vez que ${p.el}: o se guardan los dos o ninguno. Desde ese momento ya no se puede modificar ni borrar; ${tipo === "factura" ? "solo anular o rectificar" : "solo anular"}. Revisa bien antes de emitir.\n\nSi falta algo (el NIF, alguna línea…), el campo se marca en rojo y te dice qué falla.`,
      demo: "No lo pulsamos: es un ejemplo.",
    });
  } else {
    com({
      elemento: marca("documento-guardar"),
      titulo: "Guardar",
      texto: `Guarda ${p.el} con su número (Ctrl+Intro). Si falta algo${tipo === "gasto" ? " (el proveedor, el nº de factura, alguna línea…)" : " (el " + p.tercero + ", alguna línea…)"}, el campo se marca en rojo y te dice qué falla.`,
      demo: "No lo pulsamos: es un ejemplo.",
    });
  }
  com({
    elemento: marca("documento-cancelar"),
    titulo: "Cancelar",
    texto: "Cierra sin guardar (también con Esc).",
    demo: "Como era un ejemplo, lo cancelo: no queda nada grabado.",
    clic: true,
  });
  return pasos;
}

function capital(texto: string) {
  return texto.charAt(0).toUpperCase() + texto.slice(1);
}

function juntar(texto: string, extra?: string) {
  return extra ? `${texto}\n\n${extra}` : texto;
}

/** Pasos de la ficha para la demostración: abren el documento de ejemplo y escriben en él. */
function pasosDemostracion(tipo: TipoDocumento): Paso[] {
  return pasosFicha(tipo).map(({ pestana, demo, preparar, soloDemo: _, texto, ...paso }) => ({
    ...paso,
    texto: juntar(texto, demo),
    antes: async () => {
      await abrirNuevo();
      await irPestana(pestana);
      await preparar?.();
    },
  }));
}

/** Pasos de la ficha que abre el usuario: solo explican, sin escribir ni pulsar nada. */
function pasosExplicacion(tipo: TipoDocumento): Paso[] {
  return pasosFicha(tipo)
    .filter((paso) => !paso.soloDemo)
    .map(({ pestana, elemento, titulo, texto }) => ({ elemento, titulo, texto, antes: () => irPestana(pestana) }));
}

// --- Lista ---

function construirLista(tipo: TipoDocumento): DefinicionTutorial {
  const p = palabras(tipo);
  const { c } = p;
  const lista = (paso: Paso): Paso => ({ antes: cerrarDocumento, ...paso });
  const nombreNuevo = `${capital(p.nuevo)} ${c.singular}`;
  const pasos: Paso[] = [
    {
      titulo: c.titulo,
      texto: `${INTRO[tipo]}\n\nTe enseño cada parte y haremos juntos ${p.uno} ${c.singular}${tipo === "factura" ? " completa" : ""} de ejemplo, que no se guardará. Usa → para avanzar, ← para volver y Esc para salir.`,
    },
    lista({
      elemento: marca("documento-lista"),
      titulo: `La lista de ${c.titulo.toLowerCase()}`,
      texto: `Cada fila es ${p.uno} ${c.singular}. Muévete con ↑ ↓ (Av Pág y Re Pág saltan de 15 en 15); con Intro o doble clic lo abres para verlo o cambiarlo.`,
    }),
    lista({
      elemento: marca("documento-columnas"),
      titulo: "Columnas",
      texto: `Número, fecha, ${p.tercero} y su NIF; Base es el importe sin impuestos y Total, lo que se ${c.compra ? "paga" : "cobra"} con impuestos.${c.cobros ? ` Pendiente es lo que queda por ${p.cobrar}.` : ""}\n\nEl número empieza por los dos últimos dígitos del año y lleva delante la serie, si la tiene: A/2600012 es el número 12 de 2026 de la serie A.`,
    }),
    lista({ elemento: marca("documento-lista"), titulo: "Estados", texto: ESTADOS[tipo] }),
    lista({
      elemento: marca("documento-serie"),
      titulo: "Serie",
      texto: `Las series son numeraciones separadas: por ejemplo, una para la tienda y otra para la web, cada una con sus números desde el 1. «Todas las series» las muestra juntas; «Nueva serie…» crea otra (hasta 3 letras o números)${tipo === "factura" ? "; la R está reservada para las rectificativas" : ""}.\n\nLo que crees nuevo va a la serie elegida aquí (con «Todas», a la general).`,
    }),
    lista({
      elemento: marca("documento-ejercicio"),
      titulo: "Año",
      texto: "Al entrar ves el año en curso. «Todos los años» lo junta todo. La numeración empieza de nuevo cada año.",
    }),
    lista({
      elemento: marca("documento-fechas"),
      titulo: "Desde y hasta",
      texto: "Limita la lista a un periodo: del 1/1 al 31/3 ves el primer trimestre. Escribe la fecha o elígela en el calendario; vacías no limitan nada.",
    }),
    lista({
      elemento: marca("documento-buscar"),
      titulo: "Buscar",
      texto: `Escribe parte del número, del nombre del ${p.tercero} o de su NIF y la lista se filtra al momento. Para llegar aquí pulsa / o Ctrl+F; Esc borra la búsqueda.`,
    }),
    lista({
      elemento: marca("documento-filtros"),
      titulo: "Filtros rápidos",
      texto: [
        c.cobros ? `«${c.compra ? "Pendientes de pago" : "Pendientes de cobro"}» deja solo los que tienen algo por ${p.cobrar}; «Con plazos vencidos», los que tienen un plazo pasado de fecha sin ${c.compra ? "pagar" : "cobrar"}.` : "",
        c.sinConvertir ? `«${c.sinConvertir}» deja solo los que aún no se han convertido${tipo === "presupuesto" ? " en albarán o factura" : tipo === "pedido_proveedor" ? " en gasto" : " en factura"}.` : "",
        "Pulsa un filtro para activarlo y otra vez para quitarlo. A la derecha, cuántos documentos hay en la lista.",
      ]
        .filter(Boolean)
        .join("\n\n"),
    }),
    lista({
      elemento: marca("documento-totales-lista"),
      titulo: "Sumas",
      texto: `La suma de la base, del total${c.cobros ? " y de lo pendiente" : ""} de lo que hay en la lista (los anulados no suman). Combínalo con las fechas: del 1/1 al 31/3 tienes ${c.compra ? "lo gastado" : "lo vendido"} en el trimestre.`,
    }),
    lista({
      elemento: marca("documento-salida"),
      titulo: "Imprimir y enviar",
      texto: `Imprimir (Ctrl+P) abre el PDF ${p.del} seleccionado, con los ejemplares que elijas. En «Salida» lo reimprimes al momento (Ctrl+Mayús+P) o lo envías por correo.${p.fiscal ? `\n\nSi ${p.el} seleccionad${c.femenino ? "a" : "o"} está emitid${c.femenino ? "a" : "o"}, aparece además la etiqueta Veri*factu, que muestra su código QR. Al imprimir, el QR sale arriba y centrado, con el texto «QR tributario:» encima y «Factura verificable en la sede electrónica de la AEAT» debajo, como exige la Agencia Tributaria.` : ""}`,
    }),
  ];
  if (p.fiscal) {
    pasos.push(
      lista({
        elemento: marca("documento-emitir"),
        titulo: "Emitir",
        texto: `Aparece cuando ${p.el} seleccionad${c.femenino ? "a" : "o"} es un borrador: le da su número y ${c.femenino ? "la" : "lo"} hace definitiv${c.femenino ? "a" : "o"}.`,
      }),
    );
  }
  if (tipo === "factura") {
    pasos.push(
      lista({
        elemento: marca("documento-rectificar"),
        titulo: "Rectificar",
        texto: "Una factura emitida no se puede cambiar: si hay un error en los importes o el cliente devuelve algo, se hace una factura rectificativa en la serie R, entera o solo por las líneas devueltas. Atajo: F7.",
      }),
    );
  }
  if (p.fiscal) {
    pasos.push(
      lista({
        elemento: marca("documento-anular"),
        titulo: "Anular",
        texto: `Para ${p.el} que no debió hacerse (cliente equivocado, repetid${c.femenino ? "a" : "o"}…): conserva su número, pero deja de contar en ventas e impuestos. Pide el motivo. Atajo: F8.`,
      }),
      lista({
        titulo: tipo === "factura" ? "Si te equivocas en una factura" : "Si te equivocas en un tique",
        texto:
          tipo === "factura"
            ? "Mientras es borrador, ábrela y cámbiala. Una vez emitida, la ley no deja tocarla ni borrarla:\n• Si sobra entera (repetida, cliente equivocado): Anular.\n• Si cambia el importe o hay una devolución: Rectificar.\n\nLos botones aparecen al seleccionar una factura emitida."
            : "Mientras es borrador, ábrelo y cámbialo. Una vez emitido no se puede tocar ni borrar: si sobra, se anula. El botón aparece al seleccionar un tique emitido.",
      }),
    );
  }
  pasos.push(lista({ elemento: marca("documento-borrar"), titulo: "Borrar", texto: BORRAR_LISTA[tipo] }));
  if (c.facturar) {
    pasos.push(
      lista({
        elemento: marca("documento-facturar"),
        titulo: c.facturar.titulo,
        texto: `${FACTURAR[tipo]}\n\nEn la ventana buscas, marcas los documentos, los añades a «Seleccionados» y aceptas: no se genera nada hasta que aceptes. Atajo: F9.`,
      }),
    );
  }
  pasos.push(
    lista({
      elemento: marca("documento-nuevo"),
      titulo: nombreNuevo,
      texto: `Crea ${p.uno} ${c.singular} ${p.nuevo}. Atajo: Ins.\n\nPulsa «Hazlo por mí» y ${c.femenino ? "la" : "lo"} abro yo para enseñarte la ficha.`,
      clic: true,
    }),
    ...pasosDemostracion(tipo),
    lista({
      elemento: marca("atajos"),
      titulo: "Atajos de teclado",
      texto: "Abajo tienes siempre las teclas de la pantalla en la que estás. Con F1 vuelves a ver este tutorial cuando quieras; dentro de una ficha abierta, F1 explica la ficha.",
    }),
    {
      titulo: "¡Listo!",
      texto: RESUMEN[tipo],
    },
  );
  return { titulo: c.titulo, alSalir: cerrarDocumento, pasos };
}

const RESUMEN: Record<TipoDocumento, string> = {
  presupuesto:
    "Para hacer un presupuesto: Nuevo presupuesto → cliente → líneas → revisa los totales → Guardar. Cuando el cliente acepte, ábrelo y pulsa «Aceptar → factura» (o albarán).",
  albaran:
    "Para hacer un albarán: Nuevo albarán → cliente → líneas → Guardar. A fin de mes, «Facturar albaranes» los convierte en una factura por cliente.",
  factura:
    "Para hacer una factura: Nueva factura → elige el cliente → escribe las líneas (descripción, cantidad, precio, descuento e IVA) → revisa los totales → en «Datos comerciales», la forma de pago → Emitir.\n\nCuando te paguen, abre la factura y marca el plazo como cobrado.",
  tique: "Lo normal es cobrar los tiques en la pantalla Mostrador. Aquí los buscas, los imprimes, los anulas o los pasas a factura.",
  gasto:
    "Para apuntar un gasto: Nuevo gasto → proveedor y su NIF → nº de su factura → líneas tal como vienen en ella → Guardar. Cuando lo pagues, marca el plazo como pagado.",
  pedido_proveedor:
    "Para un pedido: Nuevo pedido → proveedor → líneas → Guardar. Cuando llegue la mercancía, márcalo como recibido; cuando llegue la factura, «Facturar pedidos».",
};

function construirFicha(tipo: TipoDocumento): DefinicionTutorial {
  const c = TIPOS[tipo];
  return { titulo: `Ficha de ${c.singular}`, pasos: pasosExplicacion(tipo) };
}

const TIPOS_DOCUMENTO = Object.keys(TIPOS) as TipoDocumento[];
const LISTAS = Object.fromEntries(TIPOS_DOCUMENTO.map((t) => [t, construirLista(t)])) as Record<TipoDocumento, DefinicionTutorial>;
const FICHAS = Object.fromEntries(TIPOS_DOCUMENTO.map((t) => [t, construirFicha(t)])) as Record<TipoDocumento, DefinicionTutorial>;

/** Tutorial de la lista de un tipo de documento, con la demostración de uno nuevo. */
export const tutorialDocumentos = (tipo: TipoDocumento) => LISTAS[tipo];
/** Tutorial del editor abierto por el usuario: solo explica, no toca su documento. */
export const tutorialEditorDocumento = (tipo: TipoDocumento) => FICHAS[tipo];

// Exportados uno a uno para que el test de tutoriales los recorra todos.
export const tutorialPresupuestos = LISTAS.presupuesto;
export const tutorialAlbaranes = LISTAS.albaran;
export const tutorialFacturas = LISTAS.factura;
export const tutorialTiques = LISTAS.tique;
export const tutorialGastos = LISTAS.gasto;
export const tutorialPedidos = LISTAS.pedido_proveedor;
export const tutorialEditorPresupuesto = FICHAS.presupuesto;
export const tutorialEditorAlbaran = FICHAS.albaran;
export const tutorialEditorFactura = FICHAS.factura;
export const tutorialEditorTique = FICHAS.tique;
export const tutorialEditorGasto = FICHAS.gasto;
export const tutorialEditorPedido = FICHAS.pedido_proveedor;

// --- Mostrador ---

const VENTA_EJEMPLO = "Pilas AA (pack de 4)";

/** Quita la línea de ejemplo de la venta y lo que el tutorial dejó escrito, sin tocar lo demás. */
async function limpiarMostrador() {
  for (let i = 0; i < 10 && pulsarYa(`button[aria-label="Quitar ${VENTA_EJEMPLO}"]`); i++) await esperar(20);
  const descripcion = document.querySelector<HTMLInputElement>("input#tpv-descripcion");
  if (descripcion?.value === VENTA_EJEMPLO) {
    await fijarCampo(descripcion, "");
    await fijarCampo(document.querySelector<HTMLInputElement>("input#tpv-cantidad"), "1");
    await fijarCampo(document.querySelector<HTMLInputElement>("input#tpv-precio"), "0");
  }
  const entregado = document.querySelector<HTMLInputElement>("input#tpv-entregado");
  if (entregado && /^20,00/.test(entregado.value)) await fijarCampo(entregado, "");
}

export const tutorialMostrador: DefinicionTutorial = {
  titulo: "Mostrador",
  alSalir: limpiarMostrador,
  pasos: [
    {
      titulo: "Bienvenido al Mostrador",
      texto: "El mostrador es tu caja registradora: para vender rápido a clientes de paso. Cada venta que cobras es un tique, una factura simplificada con su número que cuenta en tus ventas e impuestos.\n\nHaremos una venta de ejemplo sin cobrarla. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("mostrador-entrada"),
      titulo: "Añadir lo que vendes",
      texto: "Cada cosa que vendes se escribe en esta fila y se añade a la venta con Intro (estés en la casilla que estés).",
    },
    {
      elemento: campo("tpv-codigo"),
      titulo: "Código",
      texto: "Escribe el código del artículo (o pásale el lector de códigos de barras) y pulsa Intro: se añade a la venta con su descripción y su precio. Si vendes algo que no está en Artículos, déjalo vacío y escribe la descripción y el precio a mano.",
    },
    {
      elemento: campo("tpv-descripcion"),
      antes: limpiarMostrador,
      titulo: "Descripción",
      texto: "Lo que vendes. Escribo un ejemplo.",
      escribir: VENTA_EJEMPLO,
    },
    {
      elemento: campo("tpv-cantidad"),
      titulo: "Cantidad",
      texto: "Cuántas unidades. Sale 1; pongo 2.",
      escribir: "2",
    },
    {
      elemento: campo("tpv-precio"),
      titulo: "Precio con IVA",
      texto: "En el mostrador el precio ya lleva el IVA dentro: el que el cliente ve en la etiqueta.",
      escribir: "4,95",
    },
    {
      elemento: campo("tpv-iva"),
      titulo: "IVA",
      texto: "El tipo de IVA del producto. Se mantiene para las líneas siguientes hasta que lo cambies.",
    },
    {
      elemento: marca("mostrador-anadir"),
      titulo: "Añadir a la venta",
      texto: "Añade la línea a la venta (igual que Intro). Hago clic.",
      clic: true,
    },
    {
      elemento: marca("mostrador-lineas"),
      titulo: "La venta en curso",
      texto: "Lo que llevas vendido: cantidad, descripción, precio e importe. Haz clic en una línea para seleccionarla; Ctrl+Supr quita la seleccionada (o la última) y la X de la derecha quita esa línea.",
    },
    {
      elemento: marca("mostrador-total"),
      titulo: "Total",
      texto: "Lo que hay que cobrar, en grande. Debajo, cuánto es base y cuánto IVA de cada tipo: 2 × 4,95 = 9,90 €, que al 21 % son 8,18 € de base y 1,72 € de IVA.",
    },
    {
      elemento: marca("mostrador-medio"),
      titulo: "Medio de pago",
      texto: "Efectivo, tarjeta o Bizum. Con cualquiera de ellos el tique queda cobrado en el acto.",
    },
    {
      elemento: campo("tpv-entregado"),
      titulo: "Entregado",
      texto: "Si paga en efectivo, escribe lo que te da (F2 te trae aquí). Pongo 20 €.",
      escribir: "20",
    },
    {
      elemento: marca("mostrador-cambio"),
      titulo: "Cambio",
      texto: "Lo que tienes que devolver: con la venta de ejemplo, 20,00 − 9,90 = 10,10 €. Si lo entregado no llega, sale en rojo y no deja cobrar.",
    },
    {
      elemento: marca("mostrador-cobrar"),
      titulo: "Cobrar",
      texto: "Cobrar (F12) graba el tique ya emitido, con su número, y deja la caja lista para la siguiente venta.\n\nNo lo pulsamos: es un ejemplo.",
    },
    {
      elemento: marca("mostrador-vaciar"),
      titulo: "Vaciar la venta",
      texto: "Quita todas las líneas sin cobrar, para empezar de cero.",
    },
    {
      elemento: marca("mostrador-tiques-hoy"),
      titulo: "Tiques de hoy",
      texto: "Los tiques cobrados hoy y la suma del día (los anulados no suman): te sirve para cuadrar la caja al cerrar.",
    },
    {
      elemento: marca("mostrador-imprimir"),
      titulo: "Imprimir el último",
      texto: "Imprime el último tique cobrado (Ctrl+P). En «Salida» lo reimprimes al momento o lo envías por correo.",
    },
    {
      elemento: marca("mostrador-ver-tiques"),
      titulo: "Tiques",
      texto: "Abre la lista de todos los tiques: para buscar uno antiguo, imprimirlo o anularlo.",
    },
    {
      elemento: marca("mostrador-facturar"),
      titulo: "Facturar tiques",
      texto: "Si un cliente te pide factura de lo que compró, conviertes sus tiques en una factura a su nombre (F9). Los tiques facturados no cuentan dos veces en los impuestos.",
    },
    {
      elemento: marca("atajos"),
      titulo: "Atajos de teclado",
      texto: "Abajo tienes siempre las teclas del mostrador. Con F1 vuelves a ver este tutorial.",
    },
    {
      titulo: "¡Listo!",
      texto: "Para vender: descripción, cantidad y precio → Intro por cada producto → medio de pago → F12 para cobrar.\n\nAl salir quito la línea de ejemplo de la venta.",
    },
  ],
};

// --- Diálogos de la lista (solo explican: nada se genera hasta que el usuario acepta) ---

const ORIGEN_FACTURAR: Partial<Record<TipoDocumento, { origen: string; destino: string }>> = {
  presupuesto: { origen: "presupuestos", destino: "factura o albarán" },
  albaran: { origen: "albaranes", destino: "factura" },
  tique: { origen: "tiques", destino: "factura" },
  pedido_proveedor: { origen: "pedidos", destino: "gasto" },
};

function construirFacturar(tipo: TipoDocumento): DefinicionTutorial {
  const c = TIPOS[tipo];
  const { origen, destino } = ORIGEN_FACTURAR[tipo] ?? { origen: c.titulo.toLowerCase(), destino: "factura" };
  const titulo = c.facturar?.titulo ?? "Facturar";
  return {
    titulo,
    pasos: [
      {
        titulo,
        texto:
          tipo === "tique"
            ? "Esta ventana junta tiques en una sola factura a nombre de un cliente. Funciona en tres pasos: buscar, elegir y aceptar. Nada se genera hasta que pulses Aceptar."
            : `Esta ventana convierte ${origen} en ${destino}: se genera uno por ${c.compra ? "proveedor" : "cliente"} con todos sus documentos elegidos. Funciona en tres pasos: buscar, elegir y aceptar. Nada se genera hasta que pulses Aceptar.`,
      },
      {
        elemento: marca("facturar-filtros"),
        titulo: "1. Buscar",
        texto: `Limita la búsqueda por serie, ${tipo === "tique" ? "número" : `${c.tercero.toLowerCase()} o número`} y fechas, y pulsa Buscar (o Intro en el texto). Solo salen ${origen} emitidos y sin convertir; con «Solo los totalmente ${c.compra ? "pagados" : "cobrados"}» quedan fuera los que tienen algo pendiente.`,
      },
      {
        elemento: marca("facturar-disponibles"),
        titulo: "2. Elegir",
        texto: "Lo encontrado sale ya marcado. Desmarca lo que no quieras (o usa «Marcar todos») y pulsa Añadir (Ins) para pasarlo a la derecha.",
      },
      {
        elemento: marca("facturar-seleccionados"),
        titulo: "Seleccionados",
        texto: "Lo que se va a convertir, con su total y cuántos documentos se generarán. Quitar (Supr, o doble clic) devuelve uno a la izquierda.",
      },
      {
        elemento: marca("facturar-destino"),
        titulo: "Convertir en",
        texto: "Elige si los presupuestos se convierten en facturas o en albaranes.",
      },
      {
        elemento: campo("facturar-fecha"),
        titulo: "Fecha",
        texto: "La fecha de lo que se genera. Sale la de hoy.",
      },
      {
        elemento: campo("facturar-cliente"),
        titulo: "Cliente de la factura",
        texto: "Los tiques no llevan cliente, así que aquí eliges a nombre de quién sale la factura. Es obligatorio.",
      },
      {
        elemento: campo("facturar-cabeceras"),
        titulo: "Cabeceras",
        texto: "Si se juntan varios documentos, antes de las líneas de cada uno se añade un comentario con su número y su fecha, para saber de dónde viene cada cosa.",
      },
      {
        elemento: marca("facturar-aceptar"),
        titulo: "3. Aceptar",
        texto: `Genera los documentos (Ctrl+Intro)${destino.startsWith("factura") ? "; las facturas salen ya emitidas" : ""}. Lo convertido queda marcado y ya no se puede cambiar. Si todo estaba ${c.compra ? "pagado" : "cobrado"}, lo generado también. Cancelar (Esc) cierra sin hacer nada.`,
      },
    ],
  };
}

const FACTURAR_DIALOGO = Object.fromEntries(
  TIPOS_DOCUMENTO.filter((t) => TIPOS[t].facturar).map((t) => [t, construirFacturar(t)]),
) as Partial<Record<TipoDocumento, DefinicionTutorial>>;

/** Tutorial de la ventana «Facturar…» de un tipo de documento. */
export const tutorialFacturar = (tipo: TipoDocumento) => FACTURAR_DIALOGO[tipo] ?? construirFacturar(tipo);

export const tutorialFacturarPresupuestos = tutorialFacturar("presupuesto");
export const tutorialFacturarAlbaranes = tutorialFacturar("albaran");
export const tutorialFacturarTiques = tutorialFacturar("tique");
export const tutorialFacturarPedidos = tutorialFacturar("pedido_proveedor");

export const tutorialRectificar: DefinicionTutorial = {
  titulo: "Rectificar una factura",
  pasos: [
    {
      titulo: "Factura rectificativa",
      texto: "Una factura emitida no se puede modificar. Para corregirla se emite otra, la rectificativa, en la serie R y con fecha de hoy, que hace referencia a la original. La original no cambia.",
    },
    {
      elemento: marca("rectificar-modo"),
      titulo: "Total o por líneas",
      texto: "Total: repite todas las líneas en negativo y deja la factura a cero, por ejemplo si estaba mal entera.\nPor líneas: solo lo que te devuelve el cliente.",
    },
    {
      elemento: marca("rectificar-lineas"),
      titulo: "Cantidades a devolver",
      texto: "En «A devolver» escribe cuántas unidades de cada línea se devuelven; las que dejes a 0 no se incluyen. Si facturaste 4 vasos y te devuelven 1, escribe 1.",
    },
    {
      elemento: campo("rectificar-motivo"),
      titulo: "Motivo",
      texto: "Obligatorio: por qué se rectifica (devolución, precio equivocado…). Sale impreso en la rectificativa.",
    },
    {
      elemento: marca("rectificar-emitir"),
      titulo: "Emitir rectificativa",
      texto: "La emite al momento (Ctrl+Intro), con su número en la serie R. La original queda como «Rectificada». Cancelar (Esc) cierra sin hacer nada.",
    },
  ],
};

export const tutorialAnular: DefinicionTutorial = {
  titulo: "Anular",
  pasos: [
    {
      titulo: "Anular un documento emitido",
      texto: "La anulación es para lo que no debió hacerse: repetido, cliente equivocado… Conserva su número (la numeración no puede tener huecos), pero deja de contar en ventas e impuestos. Si procede de albaranes, estos quedan libres para facturarse otra vez.\n\nFactora anota la anulación en Veri*factu con un registro nuevo (el registro de la emisión no se borra) y lo manda a la AEAT como los demás.\n\nSi lo que falla es un importe o hay una devolución, usa Rectificar.",
    },
    {
      elemento: campo("anular-motivo"),
      titulo: "Motivo",
      texto: "Obligatorio: explica por qué se anula. Se guarda con el documento y sale impreso en él.",
    },
    {
      elemento: marca("anular-confirmar"),
      titulo: "Anular",
      texto: "Anula definitivamente: no se puede deshacer. Cancelar (Esc) cierra sin hacer nada.",
    },
  ],
};

export const tutorialSerie: DefinicionTutorial = {
  titulo: "Nueva serie",
  pasos: [
    {
      elemento: campo("serie-codigo"),
      titulo: "Código de la serie",
      texto: "Hasta 3 letras o números, por ejemplo W para las ventas por internet. Cada serie lleva su propia numeración desde el 1.",
    },
    {
      elemento: marca("serie-crear"),
      titulo: "Crear serie",
      texto: "Al crearla se abre un documento nuevo en esa serie. La serie aparecerá en la lista cuando guardes el primer documento en ella.",
    },
  ],
};
