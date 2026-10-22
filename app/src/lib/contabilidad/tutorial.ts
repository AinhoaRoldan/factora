// Tutorial de Contabilidad (F1). Recorre los siete apartados cambiando de pestaña con el puntero,
// explica cada modelo y sus casillas en lenguaje llano y abre un bien de inversión de ejemplo que
// se cancela al final. No guarda liquidaciones, no exporta ni guarda PDF o ficheros de la AEAT, no
// reordena: solo señala y explica.

import {
  abrirCon,
  campo,
  cerrarCon,
  elegirPestana,
  marca,
  type DefinicionTutorial,
  type Paso,
} from "../tutorial/tutorial.svelte";

const BIEN = '[role="dialog"][aria-labelledby="bien-titulo"]';
const CANCELAR_BIEN = `${BIEN} footer button[type="button"]`;
const EXPORTAR = '[role="dialog"][aria-labelledby="exportar-titulo"]';

const pestana = (id: string) => `#pestana-${id}`;

/** Cierra lo que el tutorial pueda haber abierto (ficha de bien, diálogo de exportar) sin guardar. */
async function cerrarTodo() {
  await cerrarCon(CANCELAR_BIEN, BIEN);
  await cerrarCon(marca("contabilidad-exportar-cancelar"), EXPORTAR);
}

/** Deja la pantalla en un apartado, sin diálogos abiertos. */
const en = (id: string) => async () => {
  await cerrarTodo();
  await elegirPestana(pestana(id));
};

/** Apartado de resúmenes anuales con un modelo concreto elegido. */
const enResumen = (modelo: string) => async () => {
  await en("anuales")();
  await elegirPestana(`#resumen [data-valor="${modelo}"]`);
};

/** Libro registro de facturas emitidas o recibidas. */
const enLibro = (libro: string) => async () => {
  await en("libros")();
  await elegirPestana(`#libro [data-valor="${libro}"]`);
};

async function abrirExportar() {
  await cerrarCon(CANCELAR_BIEN, BIEN);
  await elegirPestana(pestana("libros"));
  await abrirCon(marca("contabilidad-exportar-libro"), EXPORTAR);
}

async function abrirBien() {
  await cerrarCon(marca("contabilidad-exportar-cancelar"), EXPORTAR);
  await elegirPestana(pestana("bienes"));
  await abrirCon(marca("contabilidad-bienes-nuevo"), BIEN);
}

/** Pasos de la ficha de un bien de inversión. Los ejemplos solo se escriben desde el tutorial completo. */
const PASOS_BIEN: Paso[] = [
  {
    elemento: BIEN,
    titulo: "La ficha del bien",
    texto:
      "Aquí se describe el bien y cómo se amortiza. Ctrl+Intro guarda y Esc cancela.\n\nVamos a rellenar uno de ejemplo, un ordenador portátil, que no se guardará.",
  },
  {
    elemento: campo("bien-descripcion"),
    titulo: "Descripción",
    texto: "Qué es el bien, de forma que lo reconozcas dentro de unos años: marca, modelo, matrícula…",
    escribir: "Ordenador portátil de la oficina",
  },
  {
    elemento: campo("bien-fecha_adquisicion"),
    titulo: "Fecha de adquisición",
    texto: "El día que lo compraste (la fecha de la factura). Es obligatoria. Si el bien no está enlazado a un gasto, su IVA se imputa al trimestre de esta fecha.",
  },
  {
    elemento: campo("bien-fecha_inicio_uso"),
    titulo: "Inicio de uso",
    texto: "El día que empezaste a usarlo. La amortización cuenta desde aquí. Si lo dejas vacío, se toma la fecha de adquisición.",
  },
  {
    elemento: campo("bien-valor_adquisicion"),
    titulo: "Valor de adquisición",
    texto: "Lo que te costó sin IVA, sumando lo necesario para ponerlo en marcha (transporte, instalación…). Es la cantidad que se irá repartiendo en los años de amortización.",
    escribir: "1.200,00",
  },
  {
    elemento: campo("bien-iva"),
    titulo: "IVA soportado",
    texto: "El tipo de IVA que pagaste al comprarlo. Se usa para la línea de bienes de inversión del 303 cuando el bien no está enlazado a una factura recibida.",
  },
  {
    elemento: "#bien-modo",
    titulo: "Porcentaje o años",
    texto: "La amortización es lineal: cada año se descuenta la misma parte. Puedes decir qué porcentaje al año (25 % = cuatro años) o cuántos años de vida útil le das (Factora calcula el porcentaje: 100 entre los años).",
  },
  {
    elemento: campo("bien-porcentaje_anual"),
    titulo: "Porcentaje anual",
    texto: "Qué parte del valor se descuenta cada año. Con 1.200 € al 25 % son 300 € al año.\n\nNo puedes poner el que quieras: Hacienda publica unas tablas con el máximo para cada tipo de bien. Si dudas, pregunta a tu asesor.",
    escribir: "25",
  },
  {
    elemento: campo("bien-anios"),
    titulo: "Años de vida útil",
    texto: "Cuántos años vas a usar el bien. Factora calcula el porcentaje anual dividiendo 100 entre los años.",
  },
  {
    elemento: campo("bien-gasto"),
    titulo: "Factura recibida de origen",
    texto: "Si registraste la compra como gasto, elígela aquí. Así su IVA pasa a la línea de bienes de inversión del 303 y su base deja de contar como gasto en el 130 (se descuenta poco a poco con la amortización, no de golpe).",
  },
  {
    elemento: campo("bien-proveedor"),
    titulo: "Proveedor",
    texto: "A quién se lo compraste. Es informativo y aparece en el cuadro de amortización.",
    escribir: "Informática Duero, S.L.",
  },
  {
    elemento: campo("bien-referencia_factura"),
    titulo: "Nº de factura",
    texto: "El número de la factura de compra, para encontrarla si te la piden.",
    escribir: "F-118",
  },
  {
    elemento: campo("bien-fecha_baja"),
    titulo: "Fecha de baja",
    texto: "Cuando vendes, tiras o regalas el bien, pon aquí la fecha: la amortización se para ese día. Mientras lo sigas usando, déjala vacía.",
  },
  {
    elemento: campo("bien-importe_venta"),
    titulo: "Importe de venta",
    texto: "Si lo vendes, por cuánto (solo se admite con fecha de baja). Factora calcula la ganancia o pérdida (venta menos lo que quedaba por amortizar), pero no la registra sola: haz también la factura de venta.",
  },
  {
    elemento: campo("bien-motivo_baja"),
    titulo: "Motivo de la baja",
    texto: "Una nota breve: «vendido», «averiado», «robado»…",
  },
  {
    elemento: `${BIEN} button[type="submit"]`,
    titulo: "Guardar",
    texto: "Da de alta el bien (también con Ctrl+Intro). Si falta algo, el campo se marca en rojo con el motivo.",
  },
];

/** Tutorial de la ficha abierta por el usuario: solo explica, no escribe en ella. */
export const tutorialEditorBien: DefinicionTutorial = {
  titulo: "Bien de inversión",
  pasos: PASOS_BIEN.map(({ escribir: _, ...paso }) => paso),
};

export const tutorialContabilidad: DefinicionTutorial = {
  titulo: "Contabilidad",
  alSalir: cerrarTodo,
  pasos: [
    {
      titulo: "Bienvenido a Contabilidad",
      texto:
        "Aquí Factora calcula los impuestos a partir de tus facturas, tiques y gastos: el IVA, el IRPF, las retenciones y los resúmenes de fin de año. No tienes que teclear nada: los datos salen de lo que ya registraste.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("contabilidad-aviso"),
      antes: en("303"),
      titulo: "Calcula, no presenta",
      texto:
        "Factora te prepara las cifras de cada modelo, pero no lo envía a Hacienda (la AEAT). Los modelos se presentan en la sede electrónica de la AEAT, tú o tu asesor, copiando estas cifras. Revísalas siempre antes.",
    },
    {
      elemento: marca("contabilidad-periodo"),
      antes: en("303"),
      titulo: "¿De qué periodo?",
      texto:
        "Todo lo que ves se refiere al año y al trimestre elegidos aquí. Al entrar se propone el trimestre que toca declarar: el último que ya terminó.",
    },
    {
      elemento: marca("contabilidad-ejercicio"),
      antes: en("303"),
      titulo: "Ejercicio",
      texto: "El año que quieres consultar. El «ejercicio» es el año fiscal: del 1 de enero al 31 de diciembre.",
    },
    {
      elemento: "#contabilidad-periodo",
      antes: en("303"),
      titulo: "Trimestre o año",
      texto:
        "1T es enero-marzo, 2T abril-junio, 3T julio-septiembre y 4T octubre-diciembre. «Año» suma todo el ejercicio.\n\nLas flechas de los lados (o Alt+← y Alt+→) pasan al periodo anterior o siguiente, cambiando de año si hace falta. En los apartados anuales el trimestre no se usa y sale atenuado.",
    },
    {
      elemento: marca("contabilidad-pestanas"),
      antes: en("303"),
      titulo: "Los apartados",
      texto:
        "Cada pestaña es un impuesto o una herramienta. Puedes saltar con Ctrl+1 a Ctrl+8. Vamos a verlas una a una.",
    },

    // --- 303 ---
    {
      elemento: pestana("303"),
      antes: en("303"),
      titulo: "IVA · modelo 303",
      texto:
        "Cuando vendes, cobras IVA a tu cliente; cuando compras, te lo cobran a ti. Ese IVA no es tuyo: cada trimestre le cuentas a Hacienda cuánto cobraste y cuánto pagaste, y le ingresas la diferencia. Eso es el 303.\n\nEjemplo: vendes 10.000 € + 2.100 € de IVA y compras 4.000 € + 840 € de IVA. Ingresas 2.100 − 840 = 1.260 €.\n\nSe presenta del 1 al 20 de abril, julio y octubre; el del 4.º trimestre, hasta el 30 de enero.",
    },
    {
      elemento: campo("iva-tiques"),
      antes: en("303"),
      titulo: "Computar ventas en mostrador",
      texto:
        "Incluye el IVA de los tiques (ventas en mostrador o facturas simplificadas). Déjala marcada: también es IVA que has cobrado. Al cambiar una casilla, el cálculo se rehace al momento.",
    },
    {
      elemento: campo("iva-bienes"),
      antes: en("303"),
      titulo: "Computar bienes de inversión",
      texto:
        "Incluye el IVA que pagaste al comprar bienes de inversión (ordenadores, maquinaria, vehículos…), que se descuenta como cualquier otro IVA de compras pero en una línea aparte.",
    },
    {
      elemento: campo("iva-devolucion"),
      antes: en("303"),
      titulo: "Solicitar devolución",
      texto:
        "Solo aparece en el 4.º trimestre. Si al final del año Hacienda te debe IVA, puedes pedir que te lo devuelva en vez de dejarlo para el año siguiente.",
    },
    {
      elemento: marca("contabilidad-303-devengado"),
      antes: en("303"),
      titulo: "IVA devengado",
      texto:
        "El IVA que has cobrado en tus ventas del trimestre, separado por tipos (21 %, 10 %, 4 %…). La «base imponible» es el precio sin IVA; la «cuota», el IVA.\n\nSi vendes a comercios con recargo de equivalencia, ese recargo sale en líneas aparte. Las ventas exentas o al 0 % se muestran solo como información: no llevan IVA.",
    },
    {
      elemento: marca("contabilidad-303-c27"),
      antes: en("303"),
      titulo: "Casilla 27 · total devengado",
      texto: "La suma de todo el IVA (y recargo) cobrado. En el ejemplo, 2.100 €.",
    },
    {
      elemento: marca("contabilidad-303-deducible"),
      antes: en("303"),
      titulo: "IVA deducible",
      texto:
        "El IVA que has pagado en tus compras y gastos y que puedes descontar. Solo cuentan los gastos marcados como deducibles; el recargo de equivalencia que te cobren no se descuenta.",
    },
    {
      elemento: marca("contabilidad-303-c28"),
      antes: en("303"),
      titulo: "Casillas 28 y 29 · compras corrientes",
      texto: "Base y cuota de las compras y gastos del día a día: mercancía, suministros, asesoría…",
    },
    {
      elemento: marca("contabilidad-303-c30"),
      antes: en("303"),
      titulo: "Casillas 30 y 31 · bienes de inversión",
      texto: "Base y cuota de lo que compraste para usar varios años. Salen del apartado «Bienes de inversión».",
    },
    {
      elemento: marca("contabilidad-303-c45"),
      antes: en("303"),
      titulo: "Casilla 45 · total a deducir",
      texto: "Todo el IVA que puedes descontar. En el ejemplo, 840 €.",
    },
    {
      elemento: marca("contabilidad-303-liquidacion"),
      antes: en("303"),
      titulo: "Liquidación",
      texto: "Aquí se hace la cuenta final: lo cobrado menos lo pagado, y lo que quede de trimestres anteriores.",
    },
    {
      elemento: marca("contabilidad-303-c46"),
      antes: en("303"),
      titulo: "Casilla 46 · resultado",
      texto: "Casilla 27 menos casilla 45. Positivo: debes IVA. Negativo: has pagado más IVA del que has cobrado.",
    },
    {
      elemento: marca("contabilidad-303-compensar"),
      antes: en("303"),
      titulo: "Cuotas a compensar",
      texto:
        "Si un trimestre te sale negativo, Hacienda no te lo devuelve en ese momento: queda «a compensar», es decir, a tu favor para restarlo de lo que debas en los trimestres siguientes.\n\nEjemplo: en el 1T sale −300 €. En el 2T sale +500 €: se aplican los 300 € y solo ingresas 200 €.\n\nDentro del mismo año, Factora lo arrastra sola. De un año al siguiente, solo si guardaste la liquidación del 4.º trimestre.",
    },
    {
      elemento: marca("contabilidad-303-final"),
      antes: en("303"),
      titulo: "Resultado de la liquidación",
      texto: "La casilla 46 menos las cuotas a compensar aplicadas. Es lo que de verdad se ingresa (o queda a tu favor).",
    },
    {
      elemento: marca("contabilidad-303-quedan"),
      antes: en("303"),
      titulo: "Quedan para compensar",
      texto: "Lo que sigue a tu favor después de este trimestre y pasa al siguiente.",
    },
    {
      elemento: marca("contabilidad-303-resultado"),
      antes: en("303"),
      titulo: "Qué hacer con el resultado",
      texto:
        "«A ingresar»: es lo que pagas a Hacienda al presentar el 303.\n«A compensar»: no pagas nada y el saldo pasa al trimestre siguiente.\n«A devolver»: en el 4.º trimestre, si pediste la devolución.",
    },
    {
      elemento: marca("contabilidad-303-guardar"),
      antes: en("303"),
      titulo: "Guardar liquidación",
      texto:
        "Cuando hayas presentado el 303, guárdalo aquí: Factora apunta el resultado tal como lo presentaste y lo usa para arrastrar las cuotas a compensar, incluso al año siguiente. Si después cambias facturas de ese trimestre, lo guardado no cambia.\n\nNo lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("contabilidad-303-olvidar"),
      antes: en("303"),
      titulo: "Olvidar",
      texto: "Borra la liquidación guardada de este trimestre; a partir de entonces se vuelve a calcular con los datos actuales.",
    },
    {
      elemento: marca("contabilidad-303-pdf"),
      antes: en("303"),
      titulo: "Imprimir (PDF)",
      texto:
        "Guarda un PDF con el resumen del 303 del trimestre: casillas, importes y avisos. Te sirve para revisarlo con calma o archivarlo junto a lo presentado; no es el impreso oficial.\n\nNo lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("contabilidad-303-aeat"),
      antes: en("303"),
      titulo: "Fichero para la AEAT",
      texto: "Prepara el fichero del 303 del trimestre con las opciones que tengas marcadas (ventas en mostrador, bienes de inversión, devolución). Factora no envía nada a Hacienda: el fichero se importa en el formulario del modelo de la Sede electrónica de la AEAT, donde lo revisas y lo presentas tú. Al guardarlo te avisa de lo que no puede saber.\n\nNo lo pulsamos: es solo una demostración.",
    },

    // --- 130 ---
    {
      elemento: pestana("130"),
      antes: en("303"),
      clic: true,
      titulo: "IRPF · modelo 130",
      texto:
        "Si eres autónomo y calculas tu rendimiento por estimación directa, cada trimestre adelantas a Hacienda una parte del IRPF del año: el 20 % de lo que llevas ganado. Es el «pago fraccionado».\n\nSe presenta en los mismos plazos que el 303. Solo sirve con un trimestre elegido arriba.\n\nPulsa «Hazlo por mí» y abro la pestaña.",
    },
    {
      elemento: campo("irpf-tiques"),
      antes: en("130"),
      titulo: "Incluir ventas en mostrador",
      texto: "Suma a los ingresos lo vendido con tiques. Lo normal es dejarla marcada: también son ingresos tuyos.",
    },
    {
      elemento: marca("contabilidad-130-tarjeta"),
      antes: en("130"),
      titulo: "Acumulado desde el 1 de enero",
      texto:
        "Ojo: el 130 no mira solo el trimestre, sino todo lo que va de año. Luego resta lo que ya adelantaste en trimestres anteriores, para no pagar dos veces.",
    },
    {
      elemento: marca("contabilidad-130-c01"),
      antes: en("130"),
      titulo: "Casilla 01 · ingresos",
      texto: "Lo facturado en el año hasta el final del trimestre, sin IVA.",
    },
    {
      elemento: marca("contabilidad-130-c02"),
      antes: en("130"),
      titulo: "Casilla 02 · gastos",
      texto:
        "Los gastos deducibles, sin IVA, más la amortización de tus bienes de inversión. Lo que compras para usar varios años no cuenta de golpe: entra poco a poco como amortización.",
    },
    {
      elemento: marca("contabilidad-130-c03"),
      antes: en("130"),
      titulo: "Casilla 03 · rendimiento neto",
      texto: "Ingresos menos gastos: lo que has ganado. Ejemplo: 20.000 € − 8.000 € = 12.000 €.",
    },
    {
      elemento: marca("contabilidad-130-c04"),
      antes: en("130"),
      titulo: "Casilla 04 · el 20 %",
      texto: "El 20 % del rendimiento, si es positivo. En el ejemplo, 2.400 €.",
    },
    {
      elemento: marca("contabilidad-130-c05"),
      antes: en("130"),
      titulo: "Casilla 05 · pagos anteriores",
      texto: "Lo que ya ingresaste con los 130 de los trimestres anteriores de este año. Si en el 1T pagaste 1.000 €, aquí se restan.",
    },
    {
      elemento: marca("contabilidad-130-c06"),
      antes: en("130"),
      titulo: "Casilla 06 · retenciones",
      texto: "Si tus clientes te retienen IRPF en tus facturas (por ejemplo, como profesional), ese dinero ya lo adelantaron ellos por ti y se resta.",
    },
    {
      elemento: marca("contabilidad-130-c07"),
      antes: en("130"),
      titulo: "Casilla 07 · resultado",
      texto: "Casilla 04 menos 05 menos 06. En el ejemplo: 2.400 − 1.000 − 0 = 1.400 €.",
    },
    {
      elemento: marca("contabilidad-130-resultado"),
      antes: en("130"),
      titulo: "A ingresar",
      texto: "Si sale positivo, es lo que pagas este trimestre. Si sale negativo o cero, no pagas nada (pero el 130 se presenta igualmente).",
    },
    {
      elemento: marca("contabilidad-130-guardar"),
      antes: en("130"),
      titulo: "Guardar pago fraccionado",
      texto:
        "Guarda el resultado presentado para que la casilla 05 de los trimestres siguientes use esa cifra. «Olvidar» lo borra si te equivocaste.\n\nNo lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("contabilidad-130-pdf"),
      antes: en("130"),
      titulo: "Imprimir (PDF)",
      texto: "Guarda en PDF el resumen del 130 del trimestre, casilla por casilla, para revisarlo o archivarlo.",
    },
    {
      elemento: marca("contabilidad-130-aeat"),
      antes: en("130"),
      titulo: "Fichero para la AEAT",
      texto: "Prepara el fichero del 130 del trimestre con las opciones marcadas. Factora no envía nada a Hacienda: el fichero se importa en el formulario del modelo de la Sede electrónica de la AEAT, donde lo revisas y lo presentas tú. Al guardarlo te avisa de lo que no puede saber.\n\nNo lo pulsamos: es solo una demostración.",
    },

    // --- Retenciones ---
    {
      elemento: pestana("retenciones"),
      antes: en("130"),
      clic: true,
      titulo: "Retenciones · 111 y 115",
      texto:
        "Cuando pagas a un trabajador, a un profesional (abogado, asesor…) o el alquiler del local, la ley te obliga a quedarte una parte (la retención) e ingresarla tú a Hacienda en nombre de quien cobra.\n\nPulsa «Hazlo por mí» y abro la pestaña.",
    },
    {
      elemento: marca("contabilidad-retenciones-nota"),
      antes: en("retenciones"),
      titulo: "¿Qué modelo toca?",
      texto:
        "Lo decide el epígrafe que pusiste en cada gasto con retención: alquiler va al 115; nóminas y profesionales, al 111.",
    },
    {
      elemento: marca("contabilidad-111"),
      antes: en("retenciones"),
      titulo: "Modelo 111",
      texto:
        "Retenciones de nóminas (rendimientos del trabajo) y de facturas de profesionales (actividades económicas).\n\nEjemplo: tu asesor te factura 1.000 € + 210 € de IVA con un 15 % de retención. Le pagas 1.060 € y los 150 € retenidos los ingresas tú con el 111.\n\nDebajo, la lista de perceptores: a quién retuviste y cuánto.",
    },
    {
      elemento: marca("contabilidad-115"),
      antes: en("retenciones"),
      titulo: "Modelo 115",
      texto:
        "Retenciones del alquiler de locales u oficinas. Ejemplo: alquiler de 800 € con un 19 % de retención: pagas 152 € menos al casero y se los ingresas a Hacienda.\n\nEl 111 y el 115 se presentan en los 20 primeros días del mes siguiente a cada trimestre (también el del 4.º, en enero).",
    },
    {
      elemento: marca("contabilidad-retenciones-pdf"),
      antes: en("retenciones"),
      titulo: "PDF del 111 y del 115",
      texto: "Cada botón guarda en PDF el resumen de su modelo con la lista de perceptores, para revisarlo o archivarlo.",
    },
    {
      elemento: marca("contabilidad-retenciones-aeat"),
      antes: en("retenciones"),
      titulo: "Ficheros del 111 y del 115",
      texto: "Cada botón prepara el fichero de su modelo del trimestre. Factora no envía nada a Hacienda: el fichero se importa en el formulario del modelo de la Sede electrónica de la AEAT, donde lo revisas y lo presentas tú. Al guardarlo te avisa de lo que no puede saber.\n\nNo lo pulsamos: es solo una demostración.",
    },

    // --- Libros ---
    {
      elemento: pestana("libros"),
      antes: en("retenciones"),
      clic: true,
      titulo: "Libros registro",
      texto:
        "Las listas oficiales de todas tus facturas: las que emites (ventas) y las que recibes (gastos). Hacienda puede pedírtelos y tu asesor los usa para la contabilidad.\n\nPulsa «Hazlo por mí» y abro la pestaña.",
    },
    {
      elemento: "#libro",
      antes: enLibro("emitidas"),
      titulo: "Emitidas o recibidas",
      texto: "Elige qué libro ver. Muestra los documentos del periodo elegido arriba (trimestre o año).",
    },
    {
      elemento: marca("contabilidad-libro-tabla"),
      antes: enLibro("emitidas"),
      titulo: "Facturas emitidas",
      texto:
        "Una fila por factura o tique, con su base, IVA, recargo, retención y total. «tique» marca las ventas en mostrador y «rect.» las facturas rectificativas (las que corrigen otra). Abajo, las sumas.",
    },
    {
      elemento: `#libro [data-valor="recibidas"]`,
      antes: enLibro("emitidas"),
      clic: true,
      titulo: "Facturas recibidas",
      texto: "Pulsa «Hazlo por mí» y cambio al libro de gastos.",
    },
    {
      elemento: marca("contabilidad-libro-tabla"),
      antes: enLibro("recibidas"),
      titulo: "El libro de gastos",
      texto:
        "Igual que el de ventas, con el número de la factura del proveedor. Un asterisco rojo delante del número indica un gasto no deducible: está en el libro pero su IVA no se descuenta en el 303.",
    },
    {
      elemento: marca("contabilidad-libro-tipos"),
      antes: enLibro("recibidas"),
      titulo: "Totales por tipo de IVA",
      texto: "La suma de bases y cuotas de cada tipo de IVA. Te sirve para comprobar el 303 de un vistazo.",
    },
    {
      elemento: marca("contabilidad-libro-contable"),
      antes: enLibro("recibidas"),
      titulo: "Libro para el contable",
      texto: "Un fichero con una fila por documento y una columna para cada tipo de IVA, recargo y retención: el formato que suelen pedir las gestorías.",
    },
    {
      elemento: marca("contabilidad-libro-pdf"),
      antes: enLibro("recibidas"),
      titulo: "Imprimir (PDF)",
      texto:
        "Guarda el libro que estás viendo en un PDF listo para imprimir: una fila por documento, los totales y el desglose por tipo de IVA. Es la forma cómoda de archivar los libros de cada trimestre.",
    },
    {
      elemento: marca("contabilidad-exportar-libro"),
      antes: enLibro("recibidas"),
      clic: true,
      titulo: "Exportar libro (CSV)",
      texto:
        "Guarda el libro en un fichero CSV que se abre con Excel o LibreOffice. Pulsa «Hazlo por mí» y abro la ventana para que la veas; no exportaremos nada.",
    },
    {
      elemento: campo("exportar-ruta"),
      antes: abrirExportar,
      titulo: "Dónde se guarda",
      texto:
        "Factora propone un nombre en tu carpeta de documentos; puedes cambiarlo. El fichero usa punto y coma entre columnas y coma decimal, como espera una hoja de cálculo en español.",
    },
    {
      elemento: marca("contabilidad-exportar-cancelar"),
      antes: abrirExportar,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra la ventana sin exportar (también con Esc). Como era un ejemplo, la cancelamos.",
    },

    // --- Resúmenes anuales ---
    {
      elemento: pestana("anuales"),
      antes: en("libros"),
      clic: true,
      titulo: "Resúmenes anuales",
      texto:
        "Al acabar el año se presentan unos resúmenes que repiten lo declarado en los trimestres. Usan el ejercicio completo: el trimestre de arriba no cuenta.\n\nPulsa «Hazlo por mí» y abro la pestaña.",
    },
    {
      elemento: "#resumen",
      antes: enResumen("390"),
      titulo: "Elige el resumen",
      texto: "390 (IVA), 347 (clientes y proveedores), 190 (retenciones del 111) y 180 (retenciones del 115).",
    },
    {
      elemento: marca("contabilidad-resumen-pdf"),
      antes: enResumen("390"),
      titulo: "Imprimir (PDF)",
      texto: "Guarda en PDF el resumen elegido (390, 347, 190 o 180) para revisarlo o archivarlo.",
    },
    {
      elemento: marca("contabilidad-resumen-aeat"),
      antes: enResumen("390"),
      titulo: "Fichero para la AEAT",
      texto:
        "Prepara el fichero oficial del modelo elegido para presentarlo tú en la Sede electrónica de la AEAT: el 347, el 190 y el 180 con su diseño de registro, y el 390 para importarlo en su formulario.\n\nAl guardarlo, Factora te avisa de lo que falta (un código postal, el teléfono de contacto, datos de las nóminas…). Revísalo antes de presentar: Factora no envía nada a Hacienda.\n\nNo lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("contabilidad-390-anual"),
      antes: enResumen("390"),
      titulo: "390 · IVA del año",
      texto:
        "El resumen anual de los cuatro 303: todo el IVA cobrado y pagado del año. También el «volumen de operaciones», la suma de tus ventas sin IVA.\n\nSe presenta del 1 al 30 de enero del año siguiente.",
    },
    {
      elemento: marca("contabilidad-390-trimestres"),
      antes: enResumen("390"),
      titulo: "Los 303 del año",
      texto:
        "El resultado de cada trimestre. «Guardado» significa que sale de la liquidación que guardaste; «Calculado», que se calcula con los datos actuales. La suma debe cuadrar con lo que presentaste.",
    },
    {
      elemento: `#resumen [data-valor="347"]`,
      antes: enResumen("390"),
      clic: true,
      titulo: "347 · Operaciones con terceros",
      texto: "Pulsa «Hazlo por mí» y abro el 347.",
    },
    {
      elemento: marca("contabilidad-347-tabla"),
      antes: enResumen("347"),
      titulo: "Quién supera 3.005,06 €",
      texto:
        "Hacienda quiere saber con quién has tenido operaciones de más de 3.005,06 € en el año, IVA incluido, para cruzar tus datos con los suyos. Clave B son clientes y clave A proveedores, con el desglose por trimestres.\n\nNo entran los tiques, lo que ya lleva retención (va al 190 o al 180), las nóminas ni la Seguridad Social. Se presenta en febrero.",
    },
    {
      elemento: marca("contabilidad-347-totales"),
      antes: enResumen("347"),
      titulo: "Totales",
      texto: "La suma de lo declarado de clientes y de proveedores.",
    },
    {
      elemento: `#resumen [data-valor="190"]`,
      antes: enResumen("347"),
      clic: true,
      titulo: "190 y 180",
      texto: "Pulsa «Hazlo por mí» y abro el 190.",
    },
    {
      elemento: marca("contabilidad-190-180"),
      antes: enResumen("190"),
      titulo: "Resúmenes de retenciones",
      texto:
        "El 190 resume los 111 del año y el 180 los 115, con el detalle de cada perceptor. Las retenciones de cada trimestre deben coincidir con lo que presentaste.\n\nEn el 190, la clave A es trabajo (nóminas) y la G, profesionales. Ambos se presentan en enero.",
    },

    // --- Bienes de inversión ---
    {
      elemento: pestana("bienes"),
      antes: en("anuales"),
      clic: true,
      titulo: "Bienes de inversión",
      texto:
        "Lo que compras para usar varios años (ordenadores, maquinaria, una furgoneta…) no es un gasto de golpe: se reparte en varios años. Eso es «amortizar». Aquí llevas esos bienes y su libro.\n\nPulsa «Hazlo por mí» y abro la pestaña.",
    },
    {
      elemento: marca("contabilidad-bienes-lista"),
      antes: en("bienes"),
      titulo: "La lista de bienes",
      texto:
        "Cada bien con su valor, su porcentaje, lo amortizado en el año elegido y lo que queda pendiente. Muévete con ↑ y ↓; Intro o doble clic abre la ficha.",
    },
    {
      elemento: campo("bienes-solo"),
      antes: en("bienes"),
      titulo: "Solo con amortización en el año",
      texto: "Oculta los bienes ya amortizados del todo o que aún no se usaban ese año.",
    },
    {
      elemento: marca("contabilidad-bienes-cuadro"),
      antes: en("bienes"),
      titulo: "Cuadro de amortización",
      texto:
        "El plan del bien elegido, año a año: días de uso, cuota de ese año, lo acumulado y lo pendiente. El primer y el último año se cuentan por días: si empiezas a usarlo el 1 de julio, ese año amortizas más o menos la mitad.",
    },
    {
      elemento: marca("contabilidad-bienes-exportar"),
      antes: en("bienes"),
      titulo: "Exportar libro",
      texto: "Guarda el libro de bienes de inversión del año en un fichero CSV para tu asesor.",
    },
    {
      elemento: marca("contabilidad-bienes-pdf"),
      antes: en("bienes"),
      titulo: "Imprimir (PDF)",
      texto: "El libro de bienes de inversión del año en PDF, con lo amortizado en el año, lo acumulado y lo pendiente de cada bien.",
    },
    {
      elemento: marca("contabilidad-bienes-editar"),
      antes: en("bienes"),
      titulo: "Editar",
      texto: "Abre la ficha del bien seleccionado. Atajo: Intro.",
    },
    {
      elemento: marca("contabilidad-bienes-borrar"),
      antes: en("bienes"),
      titulo: "Borrar",
      texto:
        "Elimina el bien y su cuadro tras pedirte confirmación. Si lo has vendido o retirado, mejor no lo borres: ponle fecha de baja. Atajo: Supr.",
    },
    {
      elemento: marca("contabilidad-bienes-nuevo"),
      antes: en("bienes"),
      clic: true,
      titulo: "Nuevo bien",
      texto: "Da de alta un bien de inversión. Atajo: Ins.\n\nPulsa «Hazlo por mí» y lo abro yo para enseñarte la ficha.",
    },
    ...PASOS_BIEN.map((paso) => ({ ...paso, antes: abrirBien })),
    {
      elemento: CANCELAR_BIEN,
      antes: abrirBien,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra la ficha sin guardar (también con Esc). Como era un ejemplo, la cancelamos.",
    },

    // --- Utilidades ---
    {
      elemento: pestana("utilidades"),
      antes: en("bienes"),
      clic: true,
      titulo: "Utilidades",
      texto: "Dos herramientas para poner orden antes de declarar. Pulsa «Hazlo por mí» y abro la pestaña.",
    },
    {
      elemento: '[aria-labelledby="titulo-reordenar"]',
      antes: en("utilidades"),
      titulo: "Reordenar gastos",
      texto:
        "Los gastos se numeran según los vas registrando, que no siempre es el orden de sus fechas. Esta herramienta los vuelve a numerar por fecha, para que el libro de recibidas quede ordenado. No cambia el número de la factura del proveedor ni toca las ventas.",
    },
    {
      elemento: campo("reordenar-serie"),
      antes: en("utilidades"),
      titulo: "Serie",
      texto: "La serie de gastos a reordenar (vacía = la general). Se reordenan los del año elegido arriba.",
    },
    {
      elemento: campo("reordenar-inicial"),
      antes: en("utilidades"),
      titulo: "Primer número",
      texto: "Desde qué número empezar a contar. Lo normal es 1.",
    },
    {
      elemento: marca("contabilidad-ver-cambios"),
      antes: en("utilidades"),
      titulo: "Ver cambios",
      texto: "Muestra qué número pasaría a tener cada gasto, sin cambiar nada todavía.",
    },
    {
      elemento: marca("contabilidad-reordenar"),
      antes: en("utilidades"),
      titulo: "Reordenar",
      texto: "Aplica los cambios que viste. Solo se activa después de «Ver cambios». No lo pulsamos: es una demostración.",
    },
    {
      elemento: '[aria-labelledby="titulo-superan"]',
      antes: en("utilidades"),
      titulo: "Clientes y proveedores que superan una cantidad",
      texto:
        "Como el 347 pero a tu medida: el periodo elegido arriba (un trimestre o el año) y la cantidad que tú digas. Útil para revisar el 347 antes de presentarlo.",
    },
    {
      elemento: campo("superan-umbral"),
      antes: en("utilidades"),
      titulo: "Cantidad a superar",
      texto: "Importe con IVA incluido. Viene puesto el del 347: 3.005,06 €.",
    },
    {
      elemento: marca("contabilidad-buscar-terceros"),
      antes: en("utilidades"),
      titulo: "Buscar",
      texto: "Lista quién supera esa cantidad en el periodo, con cuántos documentos y por qué importe. Solo consulta, no cambia nada.",
    },

    // --- Varias empresas ---
    {
      elemento: pestana("varias"),
      antes: en("utilidades"),
      clic: true,
      titulo: "Varias empresas",
      texto: "Para una gestoría: lo que hay que ingresar en cada una de tus empresas en el trimestre elegido arriba, de un vistazo. Pulsa «Hazlo por mí» y abro la pestaña.",
    },
    {
      elemento: marca("contabilidad-varias"),
      antes: en("varias"),
      titulo: "Impuestos pendientes de todas las empresas",
      texto:
        "Una fila por empresa y una columna por modelo: IVA (303), IRPF (130), retenciones (111) y alquileres (115), con el total a ingresar. Factora abre cada empresa un momento para calcularlo, con los mismos cálculos de cada pestaña, y no guarda nada.\n\n«—» significa que ese modelo no se presenta en esa empresa (el 303 con recargo de equivalencia, el 130 en una sociedad). Un ✓ junto al importe indica que ya guardaste ese modelo como presentado.",
    },
    {
      elemento: marca("contabilidad-varias-calcular"),
      antes: en("varias"),
      titulo: "Calcular en todas las empresas",
      texto:
        "Calcula el trimestre y ejercicio elegidos arriba (hace falta un trimestre, no «Año»). Con muchas empresas tarda unos segundos y una barra te dice por cuál va. Si cambias el periodo, vuelve a calcular. No lo pulsamos: es solo una demostración.",
    },
    {
      elemento: marca("contabilidad-varias-buscar"),
      antes: en("varias"),
      titulo: "Buscar una empresa",
      texto: "Una vez calculado, escribe parte del nombre, el código o el NIF para ver solo esas empresas.",
    },
    {
      elemento: marca("contabilidad-varias-filtro"),
      antes: en("varias"),
      titulo: "Con algo que pagar o con problemas",
      texto:
        "«Con algo que pagar» deja las empresas con importe en algún modelo y «Con problemas», las que no se han podido calcular (con el motivo en su fila). A la derecha puedes ordenar por código o por mayor importe.",
    },
    {
      elemento: marca("contabilidad-varias-tabla"),
      antes: en("varias"),
      titulo: "Abrir una empresa",
      texto: "El botón «Abrir» de cada fila cambia a esa empresa para revisar sus modelos y guardarlos o exportarlos desde las otras pestañas.",
    },
    {
      elemento: marca("atajos"),
      antes: cerrarTodo,
      titulo: "Atajos de teclado",
      texto:
        "Ctrl+1 a Ctrl+8 cambian de apartado y Alt+← / Alt+→ de periodo. En Bienes de inversión, además, Ins, Intro, Supr y las flechas. Con F1 vuelves a ver este tutorial cuando quieras.",
    },
    {
      titulo: "¡Listo!",
      texto:
        "Ya sabes dónde mirar cada impuesto. Un consejo: revisa los números con tu asesor las primeras veces. Pulsa F1 en cualquier pantalla para ver su tutorial.",
    },
  ],
};
