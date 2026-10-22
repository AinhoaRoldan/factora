// Tutorial de Utilidades (F1). Recorre los ocho apartados cambiando de pestaña con el puntero.
// Abre las ventanas de restaurar y de archivar solo para enseñarlas y las cancela; no hace copias,
// no optimiza, no borra, no archiva ni importa (ni CSV ni certificados), no copia las demás empresas,
// no cambia las copias automáticas y no toca el almacén de certificados. Solo escribe un código de barras de prueba, que no se guarda en ningún sitio. Al
// salir vuelve al apartado que estaba abierto.

import {
  abrirCon,
  campo,
  cerrarCon,
  elegirPestana,
  marca,
  type DefinicionTutorial,
  type Paso,
} from "../tutorial/tutorial.svelte";

const RESTAURAR = `[role="dialog"]:has(${marca("utilidades-restaurar-modo")})`;
const ARCHIVAR = '[role="dialog"]:has([data-campo="archivar-destino"])';

/** Apartado abierto al empezar el tutorial, para volver a él al salir. */
let apartadoInicial: string | null = null;

function recordarApartado() {
  apartadoInicial ??= document.querySelector('[role="tab"][aria-controls="panel-utilidades"][aria-selected="true"]')?.id ?? null;
}

const cerrarRestaurar = () => cerrarCon(marca("utilidades-restaurar-cancelar"), RESTAURAR);
const cerrarArchivar = () => cerrarCon(marca("utilidades-archivar-cancelar"), ARCHIVAR);

async function cerrarTodo() {
  await cerrarRestaurar();
  await cerrarArchivar();
}

/** Al salir: sin ventanas abiertas y en el apartado en que estaba el usuario. */
async function salir() {
  await cerrarTodo();
  if (apartadoInicial) await elegirPestana(`#${apartadoInicial}`);
  apartadoInicial = null;
}

/** Deja la pantalla en un apartado, sin ventanas abiertas. */
const en = (id: string) => async () => {
  recordarApartado();
  await cerrarTodo();
  await elegirPestana(`#pestana-${id}`);
};

async function abrirRestaurar() {
  recordarApartado();
  await cerrarArchivar();
  await elegirPestana("#pestana-copias");
  await abrirCon(marca("utilidades-restaurar"), RESTAURAR);
}

async function abrirArchivar() {
  recordarApartado();
  await cerrarRestaurar();
  await elegirPestana("#pestana-ejercicios");
  await abrirCon(marca("utilidades-archivar-boton"), ARCHIVAR);
}

/** Pasos de la ventana de restaurar (sin acciones: solo explican). */
const PASOS_RESTAURAR: Paso[] = [
  {
    elemento: marca("utilidades-restaurar-datos"),
    titulo: "Qué hay en la copia",
    texto: "La empresa, el día y la hora en que se hizo, si es completa o el archivo de un ejercicio, y el fichero.",
  },
  {
    elemento: marca("utilidades-restaurar-modo"),
    titulo: "Cómo restaurar",
    texto:
      "«Como una empresa nueva» crea otra empresa con la copia y no toca la actual: lo más seguro si solo quieres consultar algo antiguo.\n\n«Sobrescribir» cambia los datos actuales de la empresa por los de la copia: lo que hiciste después de la copia se pierde. Por eso pide que marques una casilla de confirmación.",
  },
  {
    elemento: marca("utilidades-restaurar-confirmar"),
    titulo: "Restaurar",
    texto: "Restaura la copia y abre la empresa restaurada (también con Ctrl+Intro).",
  },
];

/** Tutorial de la ventana de restaurar abierta por el usuario. */
export const tutorialDialogoRestaurar: DefinicionTutorial = {
  titulo: "Restaurar copia",
  pasos: [
    {
      elemento: RESTAURAR,
      titulo: "Restaurar una copia",
      texto: "Devuelve los datos tal como estaban cuando se hizo la copia. Antes de hacerlo, lee bien las dos opciones.",
    },
    ...PASOS_RESTAURAR,
  ],
};

export const tutorialUtilidades: DefinicionTutorial = {
  titulo: "Utilidades",
  alSalir: salir,
  pasos: [
    {
      antes: recordarApartado,
      titulo: "Bienvenido a Utilidades",
      texto:
        "Aquí están las tareas de mantenimiento: copias de seguridad, reparar la base de datos, cerrar años antiguos, borrar documentos en bloque, probar códigos de barras, importar datos de FactuCont o de una hoja de cálculo y guardar tus certificados electrónicos.\n\nVamos a verlas todas, pero tranquilo: en esta demostración no se ejecuta ninguna. Al terminar volverás al apartado en que estabas.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("utilidades-pestanas"),
      antes: en("copias"),
      titulo: "Los apartados",
      texto: "Una pestaña por herramienta. Salta con Ctrl+1 a Ctrl+8, o con ← y → cuando una pestaña tiene el foco.",
    },

    // --- Copias ---
    {
      elemento: "#pestana-copias",
      antes: en("copias"),
      titulo: "Copias de seguridad",
      texto:
        "Una copia es una foto de todos los datos de la empresa guardada en un fichero. Si el ordenador se estropea, te lo roban o borras algo sin querer, con la copia lo recuperas.\n\nConsejo: haz una copia a menudo (por ejemplo, cada semana) y guarda alguna fuera del ordenador, en un pendrive o en la nube.",
    },
    {
      elemento: marca("utilidades-copia"),
      antes: en("copias"),
      titulo: "Copia de la empresa abierta",
      texto: "Se hace al momento, sin cerrar el programa. El resultado es un fichero .factora con todos los datos de la empresa.",
    },
    {
      elemento: marca("utilidades-hacer-copia"),
      antes: en("copias"),
      titulo: "Hacer copia",
      texto: "Guarda la copia en la carpeta de copias de Factora, con un nombre automático. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("utilidades-guardar-en"),
      antes: en("copias"),
      titulo: "Guardar en…",
      texto: "Igual, pero eligiendo tú dónde: un pendrive, un disco externo, una carpeta sincronizada con la nube…",
    },
    {
      elemento: marca("utilidades-copia-todas"),
      antes: en("copias"),
      titulo: "Copia de todas las empresas",
      texto:
        "Para una gestoría: hace una copia de cada empresa, una tras otra, sin cerrar el programa. Una barra te dice por cuál va; si alguna falla, sigue con las demás y al terminar te lista cuáles no se copiaron y por qué.\n\nNo pisa ninguna copia anterior.",
    },
    {
      elemento: marca("utilidades-copiar-todas"),
      antes: en("copias"),
      titulo: "Copiar todas",
      texto: "Lanza la copia de todas las empresas. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("utilidades-programadas"),
      antes: en("copias"),
      titulo: "Copias automáticas",
      texto:
        "Para no depender de acordarte: Factora hace solo la copia de todas las empresas mientras está abierto. Es un ajuste general del programa, no de una empresa.",
    },
    {
      elemento: marca("utilidades-programadas-activar"),
      antes: en("copias"),
      titulo: "Activarlas",
      texto: "Vienen desactivadas. Marca la casilla y pulsa Guardar para que empiecen.",
    },
    {
      elemento: marca("utilidades-programadas-frecuencia"),
      antes: en("copias"),
      titulo: "Cada día o cada semana",
      texto:
        "«Cada día» hace una copia por día natural; «Cada semana», una cada siete días. «No antes de las…» evita copiar en plena jornada: se hace cuando pasa esa hora y el programa está abierto.",
    },
    {
      elemento: marca("utilidades-programadas-conservar"),
      antes: en("copias"),
      titulo: "Cuántas conservar",
      texto:
        "De cada empresa se guardan las últimas N copias automáticas; al hacer una nueva se borra la más antigua que sobre. Solo se borran copias automáticas: las que haces tú y las de archivar un ejercicio no se borran nunca.",
    },
    {
      elemento: marca("utilidades-programadas-ahora"),
      antes: en("copias"),
      titulo: "Hacerla ahora",
      texto: "Para probar los ajustes sin esperar: hace ya la copia automática de todas las empresas. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("utilidades-programadas-estado"),
      antes: en("copias"),
      titulo: "Cómo fue la última vez",
      texto: "Cuándo se hizo la última copia automática y cuántas empresas se copiaron bien y cuántas con error.",
    },
    {
      elemento: marca("utilidades-copias"),
      antes: en("copias"),
      titulo: "Copias guardadas",
      texto:
        "Las copias de todas las empresas, de la más nueva a la más antigua: cuándo se hicieron, de qué empresa, si son completas, programadas o el archivo de un ejercicio, y su tamaño.\n\nCon muchas empresas, usa los filtros de arriba para encontrar la que buscas. Muévete por la lista con ↑ y ↓; Intro o doble clic abre la ventana para restaurarla.",
    },
    {
      elemento: marca("utilidades-copias-buscar"),
      antes: en("copias"),
      titulo: "Buscar una copia",
      texto:
        "Escribe parte del nombre de la empresa, su código, su NIF o el nombre del fichero; vale cualquier orden de palabras y no importan las tildes. Esc borra lo escrito.",
    },
    {
      elemento: marca("utilidades-copias-fechas"),
      antes: en("copias"),
      titulo: "Entre dos fechas",
      texto: "Deja solo las copias hechas entre esos días (ambos incluidos). Vacío es «cualquiera».",
    },
    {
      elemento: marca("utilidades-copias-tipo"),
      antes: en("copias"),
      titulo: "Qué tipo de copia",
      texto: "«Manuales» son las que haces tú, «Programadas» las automáticas y «De ejercicio» las que se hacen al archivar un año.",
    },
    {
      elemento: marca("utilidades-copias-empresa"),
      antes: en("copias"),
      titulo: "Solo una empresa",
      texto:
        "Aquí ves cuántas copias se muestran. Marca una copia y pulsa «Solo la empresa de la copia marcada» para ver únicamente las de esa empresa; la etiqueta se quita con su cruz. «Quitar filtros» lo deja todo como estaba.",
    },
    {
      elemento: marca("utilidades-restaurar-fichero"),
      antes: en("copias"),
      titulo: "Restaurar otro fichero…",
      texto: "Para restaurar una copia que no está en la lista, por ejemplo la que guardaste en un pendrive.",
    },
    {
      elemento: marca("utilidades-restaurar"),
      antes: en("copias"),
      clic: true,
      titulo: "Restaurar…",
      texto:
        "Restaura la copia seleccionada en la lista. Pulsa «Hazlo por mí» y abro la ventana para que la veas; no restauraremos nada.",
    },
    ...PASOS_RESTAURAR.map((paso) => ({ ...paso, antes: abrirRestaurar })),
    {
      elemento: marca("utilidades-restaurar-cancelar"),
      antes: abrirRestaurar,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra la ventana sin restaurar (también con Esc).",
    },

    // --- Optimizar ---
    {
      elemento: "#pestana-optimizar",
      antes: en("copias"),
      clic: true,
      titulo: "Optimizar",
      texto: "Pulsa «Hazlo por mí» y abro el apartado.",
    },
    {
      elemento: marca("utilidades-optimizar"),
      antes: en("optimizar"),
      titulo: "Revisar y ordenar los datos",
      texto:
        "Comprueba que la base de datos no tenga daños, recupera el espacio que dejó lo borrado y la deja más ágil. Úsalo si notas algo raro o el programa va lento.\n\nSi encuentra daños, no toca nada y te lo dice: entonces lo que toca es restaurar una copia.",
    },
    {
      elemento: marca("utilidades-optimizar-ahora"),
      antes: en("optimizar"),
      titulo: "Optimizar ahora",
      texto: "Lo ejecuta y muestra el tamaño antes y después y el espacio recuperado. No lo pulsamos: es solo una demostración.",
    },

    // --- Ejercicios ---
    {
      elemento: "#pestana-ejercicios",
      antes: en("optimizar"),
      clic: true,
      titulo: "Ejercicios",
      texto: "Un ejercicio es un año de tu negocio, del 1 de enero al 31 de diciembre. Pulsa «Hazlo por mí» y abro el apartado.",
    },
    {
      elemento: marca("utilidades-ejercicio-curso"),
      antes: en("ejercicios"),
      titulo: "Ejercicio en curso",
      texto: "El año que se propone en los documentos nuevos. Al empezar un año nuevo, cámbialo aquí para que las facturas salgan con el año correcto.",
    },
    {
      elemento: campo("ejercicio-en-curso"),
      antes: en("ejercicios"),
      titulo: "Nuevo ejercicio",
      texto: "Elige el año. No puede ser uno archivado.",
    },
    {
      elemento: marca("utilidades-cambiar-ejercicio"),
      antes: en("ejercicios"),
      titulo: "Cambiar",
      texto: "Aplica el cambio. Solo se activa si eliges un año distinto del actual.",
    },
    {
      elemento: marca("utilidades-archivar"),
      antes: en("ejercicios"),
      titulo: "Archivar un ejercicio",
      texto:
        "Cuando un año ya está cerrado y declarado, puedes archivarlo: Factora hace una copia y lo bloquea. Sus documentos se siguen viendo e imprimiendo, y puedes marcar cobros, pero ya no se pueden crear, cambiar ni borrar.\n\nNo se borra nada: las facturas hay que conservarlas varios años.",
    },
    {
      elemento: marca("utilidades-archivar-boton"),
      antes: en("ejercicios"),
      clic: true,
      titulo: "Archivar…",
      texto:
        "Solo aparece en los años anteriores al ejercicio en curso que aún no están archivados. Pulsa «Hazlo por mí» y abro la ventana para que la veas; no archivaremos nada.",
    },
    {
      elemento: marca("utilidades-cerrar-varias"),
      antes: en("ejercicios"),
      titulo: "Cerrar el ejercicio en varias empresas",
      texto:
        "Para una gestoría: en vez de archivar el año empresa por empresa, elige el año y las empresas (con buscador) y Factora te enseña antes qué pasaría con cada una. Solo si confirmas, hace la copia de seguridad de cada una y cierra el año; al final te da un informe por empresa.\n\nDentro de esa ventana, F1 explica cada parte. No la abrimos: es solo una demostración.",
    },
    {
      elemento: campo("archivar-destino"),
      antes: abrirArchivar,
      titulo: "Copia del ejercicio",
      texto: "Dónde se guarda la copia que se hace al archivar. Por omisión, en la carpeta de copias con un nombre automático.",
    },
    {
      elemento: marca("utilidades-archivar-elegir"),
      antes: abrirArchivar,
      titulo: "Elegir…",
      texto: "Para guardar esa copia en otro sitio.",
    },
    {
      elemento: marca("utilidades-archivar-confirmar"),
      antes: abrirArchivar,
      titulo: "Archivar",
      texto: "Hace la copia y cierra el año (también con Ctrl+Intro). Piénsalo bien: un año archivado ya no se puede modificar.",
    },
    {
      elemento: marca("utilidades-archivar-cancelar"),
      antes: abrirArchivar,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra la ventana sin archivar (también con Esc).",
    },

    // --- Borrar un rango ---
    {
      elemento: "#pestana-borrar",
      antes: en("ejercicios"),
      clic: true,
      titulo: "Borrar un rango",
      texto: "Para quitar de una vez muchos documentos que ya no te sirven, como presupuestos viejos. Pulsa «Hazlo por mí» y abro el apartado.",
    },
    {
      elemento: marca("utilidades-borrar"),
      antes: en("borrar"),
      titulo: "Qué se puede borrar",
      texto:
        "Las facturas y tiques emitidos nunca se borran (si hay un error, se anulan o rectifican). Tampoco los documentos ya convertidos en otro (un albarán ya facturado) ni los de años archivados: si caen en el rango, se listan como conservados. Las existencias se recalculan solas.",
    },
    {
      elemento: campo("rango-tipo"),
      antes: en("borrar"),
      titulo: "Documentos",
      texto: "Qué tipo de documento quieres borrar: albaranes, presupuestos, gastos, pedidos a proveedores…",
    },
    {
      elemento: campo("rango-serie"),
      antes: en("borrar"),
      titulo: "Serie",
      texto: "La serie de numeración. Vacía es la general.",
    },
    {
      elemento: campo("rango-ejercicio"),
      antes: en("borrar"),
      titulo: "Ejercicio",
      texto: "El año de los documentos.",
    },
    {
      elemento: campo("rango-desde-numero"),
      antes: en("borrar"),
      titulo: "Desde el nº",
      texto: "Primer número del rango. Por ejemplo, del 1 al 50 borra esos cincuenta presupuestos.",
    },
    {
      elemento: campo("rango-hasta-numero"),
      antes: en("borrar"),
      titulo: "Hasta el nº",
      texto: "Último número del rango.",
    },
    {
      elemento: campo("rango-desde"),
      antes: en("borrar"),
      titulo: "Desde la fecha",
      texto: "También puedes limitar por fechas, solas o junto con los números.",
    },
    {
      elemento: campo("rango-hasta"),
      antes: en("borrar"),
      titulo: "Hasta la fecha",
      texto: "Última fecha del rango.",
    },
    {
      elemento: marca("utilidades-previsualizar"),
      antes: en("borrar"),
      titulo: "Previsualizar",
      texto: "Primero, siempre: muestra qué se borraría y qué se conservaría, sin borrar nada. También con Intro desde cualquier campo.",
    },
    {
      elemento: marca("utilidades-borrar-rango"),
      antes: en("borrar"),
      titulo: "Borrar",
      texto:
        "Solo se activa después de previsualizar y pide confirmación. No se puede deshacer: haz antes una copia de seguridad. No lo pulsamos: es solo una demostración.",
    },

    // --- Códigos de barras ---
    {
      elemento: "#pestana-codigos",
      antes: en("borrar"),
      clic: true,
      titulo: "Códigos de barras",
      texto: "Para probar cómo quedará un código en las etiquetas antes de imprimirlas. Pulsa «Hazlo por mí» y abro el apartado.",
    },
    {
      elemento: campo("barras-simbologia"),
      antes: en("codigos"),
      titulo: "Simbología",
      texto:
        "El tipo de código. EAN-13 es el de los productos del súper; EAN-8, su versión corta; Code39 admite también letras. «Óptima» elige el que ocupa menos.",
    },
    {
      elemento: campo("barras-codigo"),
      antes: en("codigos"),
      titulo: "Código",
      texto:
        "Escribe el código. En EAN-13, si pones menos cifras se completa con ceros y se añade la última, el dígito de control que usan los lectores para detectar errores. Escribo uno de prueba: no se guarda en ningún sitio.",
      escribir: "123456",
    },
    {
      elemento: campo("barras-texto"),
      antes: en("codigos"),
      titulo: "Texto legible",
      texto: "Pone los números debajo de las barras, para poder teclearlos si el lector falla.",
    },
    {
      elemento: marca("utilidades-barras-muestra"),
      antes: en("codigos"),
      titulo: "Resultado",
      texto: "Así quedará: el dibujo, el código completo con su dígito de control y su anchura.",
    },

    // --- Importar ---
    {
      elemento: "#pestana-importar",
      antes: en("codigos"),
      clic: true,
      titulo: "Importar de FactuCont",
      texto: "Si vienes de FactuCont 5, puedes traer aquí tus datos. Pulsa «Hazlo por mí» y abro el apartado.",
    },
    {
      elemento: marca("utilidades-importar"),
      antes: en("importar"),
      titulo: "Cómo funciona",
      texto:
        "Son tres pasos: eliges la carpeta de datos de FactuCont, eliges la empresa que quieres traer y Factora la copia en una empresa nueva, con un informe al final.\n\nSi la carpeta tiene varias empresas, el botón «Importar todas» (aparece al analizarla) las trae todas de una vez: crea una empresa nueva por cada una, se salta las que ya tienes en Factora con el mismo NIF para no duplicarlas, sigue aunque alguna falle y al final da un informe por empresa.\n\nLos ficheros de FactuCont solo se leen y la empresa que tienes abierta no cambia.",
    },
    {
      elemento: campo("importar-carpeta"),
      antes: en("importar"),
      titulo: "Carpeta de FactuCont",
      texto: "La carpeta donde FactuCont guarda sus datos (la que contiene EMPRESA.dbf). Escríbela o búscala con «Examinar…» y pulsa «Analizar».\n\nSe traen también las tallas y colores de los artículos, con sus existencias, y los lotes con sus caducidades.",
    },

    // --- Importar un CSV ---
    {
      elemento: "#pestana-csv",
      antes: en("importar"),
      clic: true,
      titulo: "Importar un CSV",
      texto:
        "Un CSV es una hoja de cálculo guardada como texto: Excel, LibreOffice o casi cualquier programa lo saben guardar («Guardar como… CSV»). Sirve para traer de golpe tus clientes, proveedores, artículos o formas de pago. Pulsa «Hazlo por mí» y abro el apartado.",
    },
    {
      elemento: marca("utilidades-csv"),
      antes: en("csv"),
      titulo: "Cómo funciona",
      texto:
        "Eliges qué importas y el fichero, revisas la vista previa y, si todo está bien, importas. Se importa en la empresa que tienes abierta.\n\nNada se guarda hasta que pulsas «Importar» y lo confirmas.",
    },
    {
      elemento: marca("utilidades-csv-destino"),
      antes: en("csv"),
      titulo: "Qué importas",
      texto: "Clientes, proveedores, artículos o formas de pago. Un fichero trae una sola cosa: si tienes clientes y artículos, son dos ficheros.",
    },
    {
      elemento: marca("utilidades-csv-existentes"),
      antes: en("csv"),
      titulo: "Si ya existen",
      texto:
        "Qué hacer con las filas cuyo código ya tienes (en las formas de pago, el nombre). «Dejarlos como están» no toca nada de lo que ya había. «Actualizarlos» cambia solo las columnas que trae el fichero; el resto de la ficha se queda igual.",
    },
    {
      elemento: campo("csv-fichero"),
      antes: en("csv"),
      titulo: "Fichero CSV",
      texto:
        "La primera fila tiene que llevar los nombres de las columnas: Código, Nombre, NIF, Teléfono… Da igual si las columnas están separadas por punto y coma, por comas o por tabuladores, y si el fichero viene de Windows o de otro sistema: Factora lo averigua solo.",
    },
    {
      elemento: marca("utilidades-csv-examinar"),
      antes: en("csv"),
      titulo: "Examinar…",
      texto: "Abre la ventana para elegir el fichero; al elegirlo se analiza enseguida. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("utilidades-csv-analizar"),
      antes: en("csv"),
      titulo: "Analizar",
      texto: "Vuelve a leer el fichero, por ejemplo si lo has cambiado en la hoja de cálculo mientras tanto (también con Intro en la casilla del fichero).",
    },
    {
      antes: en("csv"),
      titulo: "La vista previa",
      texto:
        "Después de analizar verás:\n• Las columnas del fichero y a qué dato de Factora va cada una. Se reconocen por su nombre (también los de FactuCont); si alguna no te convence, cámbiala en su lista o elige «(no importar)».\n• Cuántas filas son nuevas, cuántas se actualizan o se saltan y cuántas se rechazan.\n• Las filas rechazadas, con el motivo (un NIF mal escrito, un IVA que no existe…), para que las corrijas en el fichero.\n\nCuando lo veas bien, «Importar» y confirmar.",
    },

    // --- Certificados ---
    {
      elemento: "#pestana-certificados",
      antes: en("csv"),
      clic: true,
      titulo: "Certificados",
      texto: "El certificado electrónico es tu firma digital: lo necesita Factora para enviar a Hacienda. Pulsa «Hazlo por mí» y abro el apartado.",
    },
    {
      elemento: marca("certificados-intro"),
      antes: en("certificados"),
      titulo: "Un almacén para todas las empresas",
      texto:
        "Los certificados se guardan una vez y los puede usar cualquier empresa: si llevas varias (por ejemplo, una asesoría), cada una elige el suyo.\n\nEl fichero se guarda cifrado con su contraseña. La contraseña, solo si lo pides, va al llavero del sistema (el mismo que usan el navegador y el correo), nunca a los ficheros de Factora.",
    },
    {
      elemento: marca("certificados-importar"),
      antes: en("certificados"),
      titulo: "Importar…",
      texto:
        "Elige el fichero .p12 o .pfx que exportaste del navegador o que te dio la FNMT y escribe su contraseña. Se comprueba al momento. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("certificados-importar-carpeta"),
      antes: en("certificados"),
      titulo: "Importar una carpeta",
      texto:
        "Si tienes muchos certificados, elige la carpeta donde están todos los .p12 y .pfx. Escribes una contraseña común: se prueba con cada fichero. Al terminar verás un informe: cuántos se han importado, cuántos ya estaban, cuáles tienen otra contraseña (los importas escribiendo la suya, uno a uno) y cuáles no se pueden leer.\n\nNo lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("aviso-certificados"),
      antes: en("certificados"),
      titulo: "El aviso de caducidad",
      texto:
        "Cuando algún certificado ha caducado o caduca en menos de 30 días, esta franja aparece arriba, en todas las pantallas, hasta que lo renueves o lo elimines. «Ver certificados» te trae aquí con el filtro puesto.\n\nSi no ves la franja, es que ningún certificado necesita atención.",
    },
    {
      elemento: marca("certificados-buscar"),
      antes: en("certificados"),
      titulo: "Buscar un certificado",
      texto:
        "Escribe parte del titular, del NIF, de la entidad que representa, del emisor o del número de serie, sin importar tildes ni mayúsculas. Con varias palabras salen los que las tienen todas. A la derecha, «N de M» te dice cuántos se ven de los que hay.\n\nCon ↑ y ↓ te mueves por los resultados sin salir del buscador, y Esc borra lo escrito.",
    },
    {
      elemento: marca("certificados-filtros"),
      antes: en("certificados"),
      titulo: "Filtros",
      texto:
        "• Todos.\n• Vigentes: los que se pueden usar hoy.\n• Caducan pronto: vigentes que caducan en 30 días o menos.\n• Caducados: ya no sirven.\n• Sin contraseña recordada: Factora tendrá que pedirla al enviar.\n\nEl número de cada filtro es cuántos hay. Se combinan con el buscador.",
    },
    {
      elemento: marca("certificados-empresa"),
      antes: en("certificados"),
      titulo: "Los de esta empresa",
      texto:
        "«Solo los de esta empresa» deja los certificados cuyo titular (o la entidad que representa) tiene el mismo NIF que la empresa abierta. Si solo hay uno y está vigente, aparece «Usar el que coincide con el NIF»: un clic y la empresa lo usa para enviar a la AEAT, sin buscarlo entre los demás.",
    },
    {
      elemento: marca("certificados-lista"),
      antes: en("certificados"),
      titulo: "Los certificados guardados",
      texto:
        "Cada uno con su titular, su NIF (y el de la empresa que representa, si es de representante), hasta cuándo vale, su estado, si la contraseña está recordada y a cuántas empresas sirve (columna «Usos»).\n\nPulsa Titular, Válido hasta o Estado para ordenar por esa columna; otra vez, al revés; y otra, vuelve al orden de siempre. Con ↑ ↓ Re Pág Av Pág Inicio y Fin recorres la lista con el teclado.\n\n«En uso» marca el de la empresa abierta.",
    },
    {
      elemento: marca("certificados-bloque"),
      antes: en("certificados"),
      titulo: "Acciones sobre varios",
      texto:
        "Sobre lo que se ve ahora (con el filtro y la búsqueda puestos):\n• Comprobar todos los que tienen la contraseña recordada.\n• Olvidar las contraseñas recordadas.\n• Eliminar los que se ven (por ejemplo «Eliminar los caducados…»), siempre con una confirmación que te dice a cuántas empresas afecta.\n\nNo hay que ir de uno en uno. No lo usamos aquí: es una demostración.",
    },
    {
      elemento: marca("certificados-detalle"),
      antes: en("certificados"),
      titulo: "El certificado elegido",
      texto:
        "Quién lo emitió, entre qué fechas vale, su número de serie y su huella. «Usado por» lista las empresas que lo tienen elegido: Factora lo va anotando cada vez que una empresa cambia de certificado, y «Recalcular» lo vuelve a comprobar abriendo todas las empresas (tarda un poco con cientos).",
    },
    {
      elemento: marca("certificados-acciones"),
      antes: en("certificados"),
      titulo: "Qué puedes hacer con uno",
      texto:
        "Con el certificado elegido en la lista:\n• Usar en esta empresa: será el que se use para enviar sus facturas (si solo uno coincide con su NIF, tienes además el botón rápido de arriba).\n• Comprobar: abre la clave con la contraseña y mira que siga vigente.\n• Recordar u olvidar la contraseña.\n• Eliminar: lo quita de Factora (tu fichero original no se toca).",
    },
    {
      elemento: marca("atajos"),
      antes: cerrarTodo,
      titulo: "Atajos de teclado",
      texto: "Abajo tienes siempre las teclas de esta pantalla. Con F1 vuelves a ver este tutorial cuando quieras.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya conoces las utilidades. Recuerda: una copia de seguridad a tiempo evita muchos disgustos. Pulsa F1 en cualquier pantalla para ver su tutorial.",
    },
  ],
};

/** Ventana «Cerrar el ejercicio en varias empresas». Solo explica: no simula ni archiva nada. */
export const tutorialCierreVarias: DefinicionTutorial = {
  titulo: "Cerrar el ejercicio en varias empresas",
  pasos: [
    {
      elemento: campo("cierre-ejercicio"),
      titulo: "Ejercicio a cerrar",
      texto: "El año que quieres archivar. Debe ser anterior al ejercicio en curso de cada empresa (salvo que marques la opción de pasarlo al siguiente).",
    },
    {
      elemento: marca("cierre-varias-avanzar"),
      titulo: "Pasar el ejercicio en curso al siguiente",
      texto:
        "En enero, el año que acabas de terminar sigue siendo el ejercicio en curso y un ejercicio en curso no se puede archivar. Con esta casilla, las empresas en ese caso pasan antes su ejercicio en curso al siguiente.",
    },
    {
      elemento: marca("elegir-empresas-buscar"),
      titulo: "Buscar empresas",
      texto: "Escribe parte del nombre, el código o el NIF para filtrar la lista. Lo que ya habías marcado se conserva al cambiar de filtro.",
    },
    {
      elemento: marca("elegir-empresas-lista"),
      titulo: "Elegir las empresas",
      texto: "Clic o Espacio marcan y desmarcan la empresa del cursor; ↑ y ↓ mueven el cursor. No hay «todas a ciegas»: tienes que elegir las empresas.",
    },
    {
      elemento: marca("elegir-empresas-acciones"),
      titulo: "Elegir las que se ven",
      texto: "Marca de golpe todas las empresas que cumplen el filtro (por ejemplo, las de un mismo gestor) o quita las que se ven.",
    },
    {
      elemento: marca("cierre-varias-simular"),
      titulo: "Ver qué pasaría",
      texto:
        "Comprueba cada empresa sin cambiar nada y dice si se puede archivar, si ya estaba archivado o por qué no se puede. Hay que pasar por aquí antes de archivar.",
    },
    {
      elemento: marca("cierre-varias-archivar"),
      titulo: "Archivar",
      texto:
        "Solo se activa después de ver qué pasaría y si no has cambiado nada desde entonces. Pide una confirmación aparte. Hace la copia de seguridad de cada empresa antes de cerrar el año y no borra nada. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("cierre-varias-informe"),
      titulo: "El informe",
      texto: "Una fila por empresa: archivada (con el nombre de su copia), ya archivada, no se puede (con el motivo) o error. Un error en una empresa no detiene a las demás.",
    },
  ],
};
