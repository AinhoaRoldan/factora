// Tutoriales de empresas (F1): la pantalla de bienvenida (elegir o crear empresa), el asistente
// de empresa nueva y los datos de la empresa abierta.
//
// Datos de la empresa guarda sobre la empresa real: su tutorial solo resalta y explica, no
// escribe ni pulsa nada. En la bienvenida el ejemplo se escribe en un asistente que abre el propio
// tutorial y que se cancela al final, así que no se crea ninguna empresa.

import { campo, esperarElemento, esperarQueDesaparezca, marca, pulsar, type DefinicionTutorial, type Paso } from "../tutorial/tutorial.svelte";

// ---------------------------------------------------------------- Asistente de empresa nueva

const ASISTENTE = marca("asistente");

/** Muestra el paso `i` (0, 1 o 2) del asistente pulsando su botón en la cabecera. Cambiar de paso
 * no borra nada de lo escrito. Entre los pasos hay separadores, de ahí el 2·i + 1. */
const irPaso = (i: number) => async () => {
  await pulsar(`${marca("asistente-pasos")} > li:nth-child(${2 * i + 1}) > button`);
};

/** Pasos del asistente. Los datos de ejemplo solo se escriben desde el tutorial de bienvenida. */
const PASOS_ASISTENTE: Paso[] = [
  {
    elemento: marca("asistente-pasos"),
    antes: irPaso(0),
    titulo: "Tres pasos",
    texto:
      "El alta se hace en tres pasos: identificación, impuestos y dirección y banco. Pulsa cualquiera para ir directo a él; no se pierde nada de lo escrito.\n\nIntro salta al campo siguiente (y al acabar un paso, al siguiente). Solo el primer paso es imprescindible: lo demás lo puedes completar después en Datos de la empresa.",
  },
  {
    elemento: campo("empresa-nombre"),
    antes: irPaso(0),
    titulo: "Nombre de la empresa",
    texto: "El nombre con el que la reconoces: el de tu negocio o el tuyo si eres autónomo. Es obligatorio.",
    escribir: "Talleres Ribera",
  },
  {
    elemento: campo("empresa-nombre_fiscal"),
    antes: irPaso(0),
    titulo: "Razón social",
    texto: "El nombre oficial que figura en tu NIF y que saldrá en las facturas, por ejemplo con «S.L.» al final. Si es igual que el nombre, déjalo vacío.",
    escribir: "Talleres Ribera, S.L.",
  },
  {
    elemento: campo("empresa-nif"),
    antes: irPaso(0),
    titulo: "NIF",
    texto: "Tu NIF (autónomos) o CIF (sociedades). Es obligatorio y Factora comprueba que la letra o cifra de control sea correcta.",
    escribir: "B09123456",
  },
  {
    elemento: campo("empresa-ejercicio"),
    antes: irPaso(0),
    titulo: "Ejercicio en curso",
    texto: "El año con el que vas a trabajar; se propone el actual. Las listas de documentos se abren mostrando este año.",
  },
  {
    elemento: marca("asistente-siguiente"),
    antes: irPaso(0),
    titulo: "Siguiente",
    texto: "Pasa al paso siguiente. También llegas con Intro desde el último campo del paso.",
  },
  {
    elemento: campo("empresa-tipos_iva"),
    antes: irPaso(1),
    titulo: "Tipos de IVA",
    texto:
      "Los porcentajes de IVA que usas. Ya vienen los de España (21, 10, 4 y 0 %).\n\nEl primero, marcado como «habitual», es el que se propone; pulsa otro para hacerlo habitual. La × quita un tipo, y en la casilla del final puedes escribir uno nuevo y añadirlo con Intro o con +.",
  },
  {
    elemento: campo("empresa-retencion"),
    antes: irPaso(1),
    titulo: "Retención de IRPF",
    texto: "Si eres profesional (abogado, diseñador, fontanero autónomo que factura a empresas…), tus clientes te retienen un porcentaje: normalmente el 15 %. Ese es el que se propondrá.",
  },
  {
    elemento: campo("empresa-recargo"),
    antes: irPaso(1),
    titulo: "Recargo de equivalencia",
    texto: "Márcalo solo si eres un pequeño comercio en este régimen: tus proveedores te cobran un recargo además del IVA, y tus gastos lo propondrán. Si no sabes qué es, seguramente no te afecta; pregúntale a tu asesor.",
  },
  {
    elemento: campo("empresa-direccion"),
    antes: irPaso(2),
    titulo: "Dirección",
    texto: "Calle y número. Sale en la cabecera de tus facturas.",
    escribir: "Avenida del Ferial, 12",
  },
  {
    elemento: campo("empresa-codigo_postal"),
    antes: irPaso(2),
    titulo: "Código postal",
    texto: "Si lo pones, debe tener 5 cifras.",
    escribir: "09400",
  },
  {
    elemento: campo("empresa-poblacion"),
    antes: irPaso(2),
    titulo: "Población",
    texto: "Tu localidad.",
    escribir: "Aranda de Duero",
  },
  {
    elemento: campo("empresa-provincia"),
    antes: irPaso(2),
    titulo: "Provincia",
    texto: "Tu provincia.",
    escribir: "Burgos",
  },
  {
    elemento: campo("empresa-telefono"),
    antes: irPaso(2),
    titulo: "Teléfono",
    texto: "Para que tus clientes te localicen.",
    escribir: "947 51 00 00",
  },
  {
    elemento: campo("empresa-email"),
    antes: irPaso(2),
    titulo: "Correo electrónico",
    texto: "Tu dirección de correo. Si la pones, Factora comprueba que tenga arroba.",
    escribir: "info@talleresribera.es",
  },
  {
    elemento: campo("empresa-iban"),
    antes: irPaso(2),
    titulo: "IBAN",
    texto: "Tu cuenta bancaria. Puede salir en las facturas para que te paguen por transferencia y hace falta para cobrar con recibos domiciliados. Factora comprueba que sea correcta.",
    escribir: "ES9121000418450200051332",
  },
  {
    elemento: marca("asistente-atras"),
    antes: irPaso(2),
    titulo: "Atrás",
    texto: "Vuelve al paso anterior para revisar algo.",
  },
  {
    elemento: marca("asistente-crear"),
    titulo: "Crear empresa",
    texto:
      "Crea la empresa y la abre para empezar a trabajar (también con Ctrl+Intro, desde cualquier paso). Si algún dato no vale, te lleva al paso que lo tiene y lo marca en rojo.",
  },
];

/** Tutorial del asistente abierto por el usuario: explica y cambia de paso, pero no escribe. */
export const tutorialAsistenteEmpresa: DefinicionTutorial = {
  titulo: "Empresa nueva",
  pasos: [
    {
      elemento: ASISTENTE,
      titulo: "Crear una empresa",
      texto: "Aquí das de alta la empresa con la que vas a facturar. Te explico cada dato; no escribo nada en tu ficha.",
    },
    ...PASOS_ASISTENTE.map(({ escribir: _, ...paso }) => paso),
  ],
};

// ---------------------------------------------------------------- Bienvenida

const asistenteAbierto = () => document.querySelector(ASISTENTE) !== null;

/** Abre el asistente desde la lista de empresas, si no está ya abierto. */
async function abrirAsistente() {
  if (asistenteAbierto()) return;
  if (await pulsar(marca("bienvenida-nueva"))) await esperarElemento(ASISTENTE);
}

/** Cierra el asistente con su botón Cancelar (solo existe si ya hay empresas a las que volver). */
async function cerrarAsistente() {
  if (!asistenteAbierto()) return;
  document.querySelector<HTMLButtonElement>(marca("asistente-cancelar"))?.click();
  await esperarQueDesaparezca(ASISTENTE);
}

export const tutorialBienvenida: DefinicionTutorial = {
  titulo: "Bienvenida",
  alSalir: cerrarAsistente,
  pasos: [
    {
      titulo: "Bienvenido a Factora",
      texto:
        "Factora guarda los datos de cada negocio por separado: a cada uno lo llamamos «empresa». Si llevas las cuentas de dos negocios, tendrás dos empresas, cada una con sus clientes, artículos y facturas.\n\nTe enseño esta pantalla. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("selector-empresa-buscar"),
      antes: cerrarAsistente,
      titulo: "Buscar una empresa",
      texto: "Escribe parte del nombre, del código o del NIF y la lista se reduce al momento. Da igual las mayúsculas, las tildes o los puntos del NIF, y puedes escribir varias palabras en cualquier orden («ribera duero»). Si llevas muchas empresas, es la forma rápida de llegar a la tuya. Esc borra lo escrito.",
    },
    {
      elemento: marca("selector-empresa-lista"),
      antes: cerrarAsistente,
      titulo: "Tus empresas",
      texto: "Cada fila es una empresa con su nombre, su código de 5 cifras, su NIF, su ejercicio en curso y la fecha en que se escribió en ella por última vez («Modificada»). Elige una con un clic o con ↑ y ↓ (Re Pág y Av Pág saltan de ocho en ocho) y ábrela con Intro o doble clic.\n\nSi tienes muchas, las últimas que has abierto salen arriba, en «Últimas abiertas».",
    },
    {
      elemento: marca("selector-empresa-orden"),
      antes: cerrarAsistente,
      titulo: "Ordenar las empresas",
      texto: "«Código» las pone por su número, «Nombre» por orden alfabético (sin contar tildes ni mayúsculas) y «Recientes» primero las que se han tocado hace menos: la fecha es la última vez que se escribió en el fichero de la empresa, sea un documento o un ajuste. Factora recuerda tu elección. Mientras buscas, mandan las mejores coincidencias.",
    },
    {
      elemento: marca("bienvenida-abrir"),
      antes: cerrarAsistente,
      titulo: "Abrir empresa",
      texto: "Entra a trabajar con la empresa elegida. También con Intro o con doble clic sobre ella.",
    },
    {
      elemento: marca("bienvenida-importar"),
      antes: cerrarAsistente,
      titulo: "Importar desde FactuCont",
      texto: "Si venías usando FactuCont, este asistente trae sus datos a una empresa nueva de Factora, para no tener que teclearlos otra vez. Si tu carpeta de FactuCont tiene varias empresas, «Importar todas» las trae de una vez: salta las que ya tienes (mismo NIF) y te da un informe por empresa.",
    },
    {
      elemento: marca("bienvenida-importar-csv"),
      antes: cerrarAsistente,
      titulo: "Importar empresas desde un CSV",
      texto: "Para dar de alta muchas empresas de golpe desde una hoja de cálculo guardada como CSV (nombre y NIF obligatorios, y opcionalmente dirección, teléfono, correo, IBAN, ejercicio…). Antes de crear nada ves qué pasará con cada fila; las empresas cuyo NIF ya existe no se duplican. Pulsa F1 dentro del asistente para el detalle.",
    },
    {
      elemento: marca("bienvenida-nueva"),
      antes: cerrarAsistente,
      clic: true,
      titulo: "Nueva empresa",
      texto: "Da de alta una empresa desde cero. Atajo: Ins.\n\nPulsa «Hazlo por mí» y abro el asistente para enseñártelo. Rellenaremos uno de ejemplo que no se creará.",
    },
    ...PASOS_ASISTENTE.map((paso) => ({
      ...paso,
      antes: async () => {
        await abrirAsistente();
        await paso.antes?.();
      },
    })),
    {
      elemento: marca("asistente-importar"),
      antes: abrirAsistente,
      titulo: "Importar desde aquí",
      texto: "Lo tienes también aquí, por si empezaste a crear la empresa y prefieres traerla de FactuCont.",
    },
    {
      elemento: marca("asistente-importar-csv"),
      antes: abrirAsistente,
      titulo: "Importar CSV desde aquí",
      texto: "También puedes dar de alta muchas empresas de golpe desde un CSV, sin pasar por el asistente de una sola empresa.",
    },
    {
      elemento: marca("asistente-cancelar"),
      antes: abrirAsistente,
      clic: true,
      titulo: "Cancelar",
      texto: "Vuelve a la lista sin crear nada (también con Esc). Como era un ejemplo, lo cancelamos y se borra lo escrito.",
    },
    {
      titulo: "¡Listo!",
      texto: "Cuando tengas una empresa abierta, cada pantalla tendrá su propio tutorial: pulsa F1 en cualquiera de ellas.",
    },
  ],
};

// ---------------------------------------------------------------- Datos de la empresa

export const tutorialEmpresa: DefinicionTutorial = {
  titulo: "Datos de la empresa",
  pasos: [
    {
      titulo: "Datos de la empresa",
      texto:
        "Aquí están los datos de tu propio negocio: los que salen en la cabecera de tus facturas y los que Factora usa para proponer impuestos.\n\nTe explico cada apartado sin cambiar nada. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("datos-empresa-codigo"),
      titulo: "Código de la empresa",
      texto: "Número de 5 cifras que identifica la empresa en Factora. Lo pone Factora al crearla y no se cambia.",
    },
    {
      elemento: campo("datos-nombre"),
      titulo: "Nombre",
      texto: "El nombre con el que reconoces la empresa en la lista de empresas. Es obligatorio.",
    },
    {
      elemento: campo("datos-nombre_fiscal"),
      titulo: "Razón social",
      texto: "El nombre oficial que figura en tu NIF, por ejemplo «Talleres Ribera, S.L.». Es el que sale en las facturas; si lo dejas vacío, sale el nombre.",
    },
    {
      elemento: campo("datos-nif"),
      titulo: "NIF",
      texto: "Tu NIF o CIF. Es obligatorio y Factora comprueba que sea correcto. Sale en todas tus facturas.",
    },
    {
      elemento: campo("datos-ejercicio"),
      titulo: "Ejercicio en curso",
      texto:
        "El año con el que estás trabajando; aparece en la barra lateral, bajo el nombre de la empresa, y las listas de documentos se abren mostrando ese año.\n\nPara pasar de año con orden (y cerrar el anterior) tienes Utilidades › Ejercicios.",
    },
    {
      elemento: campo("datos-direccion"),
      titulo: "Dirección",
      texto: "Calle y número de tu negocio. Con el resto de datos de contacto, sale en la cabecera de tus documentos para que te localicen.",
    },
    {
      elemento: campo("datos-codigo_postal"),
      titulo: "Código postal",
      texto: "Si lo pones, debe tener 5 cifras.",
    },
    {
      elemento: campo("datos-poblacion"),
      titulo: "Población y provincia",
      texto: "Tu localidad y, al lado, tu provincia.",
    },
    {
      elemento: campo("datos-telefono"),
      titulo: "Teléfono",
      texto: "El teléfono de contacto que quieres dar a tus clientes.",
    },
    {
      elemento: campo("datos-email"),
      titulo: "Correo electrónico",
      texto: "Tu dirección de correo. Factora comprueba que tenga arroba.",
    },
    {
      elemento: campo("datos-web"),
      titulo: "Web",
      texto: "Tu página web, si tienes, por ejemplo «www.talleresribera.es».",
    },
    {
      elemento: campo("datos-tipos_iva"),
      titulo: "Tipos de IVA",
      texto:
        "Los porcentajes de IVA que usas. El primero, marcado como «habitual», es el que se propone; pulsa otro tipo para hacerlo habitual.\n\nLa × quita un tipo y la casilla del final añade uno nuevo (escríbelo y pulsa Intro o +). Debe quedar al menos uno.",
    },
    {
      elemento: campo("datos-retencion"),
      titulo: "Retención de IRPF",
      texto: "Si eres profesional y facturas a empresas, te retienen un porcentaje (lo normal es el 15 %). Es el que se propone en los documentos de clientes que retienen.",
    },
    {
      elemento: campo("datos-recargo"),
      titulo: "Recargo de equivalencia",
      texto: "Márcalo si eres un pequeño comercio en este régimen: tus proveedores te cobran un recargo además del IVA, y tus gastos y pedidos lo propondrán.",
    },
    {
      elemento: campo("datos-iban"),
      titulo: "IBAN",
      texto: "La cuenta de tu empresa. Puede imprimirse en las facturas para que te paguen por transferencia, y es imprescindible para cobrar con recibos domiciliados (remesas).",
    },
    {
      elemento: campo("datos-bic"),
      titulo: "BIC",
      texto: "El código internacional de tu banco (8 u 11 letras y números). Lo encontrarás junto al IBAN en tu banca en línea.",
    },
    {
      elemento: campo("datos-identificador_sepa"),
      titulo: "Identificador de acreedor SEPA",
      texto:
        "Solo hace falta si cobras con recibos domiciliados: es el código que te identifica ante los bancos de tus clientes, por ejemplo «ES9800012345671F». Si tu banco te ha dado uno, escribe ese. Las tres letras o números que van tras los dos dígitos de control (el sufijo) salen en las remesas de Configuración → «Sufijo de recibos bancarios».",
    },
    {
      elemento: marca("datos-empresa-calcular-sepa"),
      titulo: "Calcular",
      texto: "Si no te han dado ninguno, este botón lo calcula a partir de tu NIF con el sufijo de recibos de la configuración («000» si no lo has cambiado). Necesita que el NIF esté relleno, y no se guarda hasta que pulses Guardar.",
    },
    {
      elemento: marca("datos-empresa-epigrafes"),
      titulo: "Epígrafes de gasto",
      texto:
        "Diez apartados para clasificar tus gastos: compras, sueldos, suministros, alquileres… Al registrar un gasto eliges uno, y así el libro de facturas recibidas sale ordenado.\n\nCuidado: cada gasto recuerda el número de su epígrafe, no el nombre. Si cambias el nombre del 4, todos los gastos que estaban en el 4 pasan a llamarse así.",
    },
    {
      elemento: marca("datos-empresa-descartar"),
      titulo: "Descartar cambios",
      texto: "Si has tocado algo y te arrepientes, vuelve a dejar los datos como estaban guardados. Solo se activa cuando hay cambios.",
    },
    {
      elemento: marca("datos-empresa-guardar"),
      titulo: "Guardar",
      texto: "Guarda los datos (también con Ctrl+Intro). Si alguno no vale, se marca en rojo y te dice por qué.",
    },
    {
      elemento: marca("atajos"),
      titulo: "Atajos de teclado",
      texto: "Abajo tienes las teclas de esta pantalla: Intro salta al campo siguiente y Ctrl+Intro guarda. Con F1 vuelves a ver este tutorial.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya conoces los datos de tu empresa. Cada pantalla tiene su propio tutorial: pulsa F1 en cualquiera de ellas.",
    },
  ],
};

/** Ventana «Cambiar de empresa» (Ctrl+K). Solo explica: no abre ninguna empresa. */
const CAMBIAR = '[role="dialog"][aria-labelledby="cambiar-empresa-titulo"]';

export const tutorialCambiarEmpresa: DefinicionTutorial = {
  titulo: "Cambiar de empresa",
  pasos: [
    {
      elemento: CAMBIAR,
      titulo: "Cambiar de empresa sin salir",
      texto: "Para saltar de una empresa a otra desde cualquier pantalla, con el botón de arriba a la izquierda o con Ctrl+K, sin pasar por la pantalla de bienvenida. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("selector-empresa-buscar"),
      titulo: "Escribe para buscar",
      texto: "Por nombre, código o NIF. Con ↑ y ↓ eliges y con Intro abres. La empresa en la que estás sale marcada como «Abierta».",
    },
    {
      elemento: marca("selector-empresa-lista"),
      titulo: "La lista",
      texto: "Las últimas empresas que has abierto salen arriba, en «Últimas abiertas». Con «Ordenar por» eliges si el resto va por código, por nombre o por actividad reciente. Al abrir otra, la actual se cierra: lo que ya has guardado queda guardado.",
    },
    {
      elemento: marca("cambiar-empresa-todas"),
      titulo: "Nueva empresa o importar",
      texto: "Te lleva a la pantalla de bienvenida, donde puedes crear una empresa nueva o traerla desde FactuCont.",
    },
  ],
};

// ---------------------------------------------------------------- Importar empresas desde un CSV

/** Asistente «Importar empresas desde un CSV» de la bienvenida. Solo explica: no examina ficheros ni crea empresas. */
export const tutorialCsvEmpresas: DefinicionTutorial = {
  titulo: "Importar empresas desde un CSV",
  pasos: [
    {
      elemento: campo("csv-empresas-ruta"),
      titulo: "El fichero",
      texto:
        "Una hoja de cálculo guardada como CSV («Guardar como… CSV» en Excel o LibreOffice). La primera fila lleva los nombres de las columnas. Hacen falta el nombre y el NIF; son opcionales el código (5 cifras; vacío lo asigna Factora), la razón social, la dirección, el código postal, la población, la provincia, el teléfono, el correo, el IBAN, el ejercicio y el recargo de equivalencia.",
    },
    {
      elemento: marca("csv-empresas-examinar"),
      titulo: "Examinar…",
      texto: "Elige el fichero y lo analiza al momento. Analizar no crea ninguna empresa.",
    },
    {
      elemento: campo("csv-empresas-ejercicio"),
      titulo: "Ejercicio en curso",
      texto: "Es el año que se pone a las empresas cuyo fichero no trae columna de ejercicio. Si la trae, manda la del fichero.",
    },
    {
      elemento: marca("csv-empresas-analizar"),
      titulo: "Analizar",
      texto: "Lee el fichero y te enseña qué pasará con cada fila (también con Intro). Todavía no se crea nada.",
    },
    {
      elemento: marca("csv-empresas-lectura"),
      titulo: "Separador y codificación",
      texto: "Se detectan solos. Si ves columnas mal partidas o letras raras (acentos mal), cámbialos aquí y se vuelve a leer.",
    },
    {
      elemento: marca("csv-empresas-columnas"),
      titulo: "Columnas",
      texto: "A qué dato de la empresa va cada columna. Se reconocen por su nombre (Nombre, CIF, Teléfono, Localidad…); si alguna no se reconoce, elígela a mano. «(no importar)» la ignora.",
    },
    {
      elemento: marca("csv-empresas-resumen"),
      titulo: "El resumen",
      texto: "Cuántas filas hay y cuántas se crearán (nuevas), cuántas se saltan porque la empresa ya existe o se repite en el fichero (duplicadas) y cuántas no valen (rechazadas).",
    },
    {
      elemento: marca("csv-empresas-filas"),
      titulo: "Vista previa",
      texto: "Fila a fila: la acción, el código que tendrá la empresa y sus datos.",
    },
    {
      elemento: marca("csv-empresas-problemas"),
      titulo: "Las que no se importan",
      texto: "Cada fila duplicada o rechazada con su motivo: «ya existe la empresa 00005 con este NIF», «NIF no válido»… Corrige el fichero y vuelve a analizarlo si quieres que entren.",
    },
    {
      elemento: marca("csv-empresas-importar"),
      titulo: "Crear las empresas",
      texto: "Crea las nuevas, con su configuración por omisión, después de pedirte confirmación. Ninguna queda abierta. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("csv-empresas-informe"),
      titulo: "El informe",
      texto: "Cuántas empresas se han creado y cuáles no entraron y por qué. Importar otra vez el mismo fichero no duplica nada: las que ya existen se saltan.",
    },
  ],
};
