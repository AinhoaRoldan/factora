// Tutorial de Bancos (F1). Explica las cuentas y el extracto, abre una cuenta nueva y un apunte
// nuevo de ejemplo escribiendo datos de muestra y los cancela, así que no se guarda nada. El saldo
// a una fecha solo consulta.

import { abrirCon, campo, cerrarCon, marca, type DefinicionTutorial, type Paso } from "../tutorial/tutorial.svelte";

const CUENTA = '[role="dialog"]:has([data-campo="cuenta-nombre"])';
const APUNTE = '[role="dialog"]:has([data-campo="apunte-concepto"])';
const SALDO = '[role="dialog"]:has([data-campo="saldo-fecha"])';

const cerrarCuenta = () => cerrarCon(marca("bancos-cuenta-cancelar"), CUENTA);
const cerrarApunte = () => cerrarCon(marca("bancos-apunte-cancelar"), APUNTE);
const cerrarSaldo = () => cerrarCon(marca("bancos-saldo-cerrar"), SALDO);

/** Cierra sin guardar cualquier ventana que haya abierto el tutorial. */
async function cerrarTodo() {
  await cerrarCuenta();
  await cerrarApunte();
  await cerrarSaldo();
}

async function abrirCuenta() {
  await cerrarApunte();
  await cerrarSaldo();
  await abrirCon(marca("bancos-nueva-cuenta"), CUENTA);
}

async function abrirApunte() {
  await cerrarCuenta();
  await cerrarSaldo();
  await abrirCon(marca("bancos-nuevo-apunte"), APUNTE);
}

async function abrirSaldo() {
  await cerrarCuenta();
  await cerrarApunte();
  await abrirCon(marca("bancos-saldo-fecha"), SALDO);
}

/** Pasos de la ficha de una cuenta. Los ejemplos solo se escriben desde el tutorial completo. */
const PASOS_CUENTA: Paso[] = [
  {
    elemento: CUENTA,
    titulo: "La ficha de la cuenta",
    texto:
      "Una cuenta puede ser una cuenta del banco o la caja del negocio (el dinero en efectivo). Ctrl+Intro guarda y Esc cancela.\n\nVamos a rellenar una de ejemplo, que no se guardará.",
  },
  {
    elemento: campo("cuenta-nombre"),
    titulo: "Nombre",
    texto: "Cómo la llamas tú: el banco, los últimos números, «Caja»… No puede repetirse. Es lo único obligatorio.",
    escribir: "Banco Duero · cuenta principal",
  },
  {
    elemento: campo("cuenta-iban"),
    titulo: "IBAN",
    texto:
      "El número completo de la cuenta, el que empieza por ES y dos cifras. Factora comprueba que esté bien escrito. En la caja de efectivo se deja vacío.",
    escribir: "ES9121000418450200051332",
  },
  {
    elemento: campo("cuenta-bic"),
    titulo: "BIC",
    texto: "El código internacional del banco (8 u 11 letras y números). Es opcional.",
  },
  {
    elemento: campo("cuenta-saldo_inicial"),
    titulo: "Saldo inicial",
    texto:
      "El dinero que había en la cuenta el día que empiezas a llevarla en Factora. Míralo en tu banca en línea. A partir de él se calcula el saldo de cada movimiento.",
    escribir: "2.500,00",
  },
  {
    elemento: campo("cuenta-fecha_saldo_inicial"),
    titulo: "Fecha del saldo inicial",
    texto: "El día de ese saldo. No podrás anotar movimientos anteriores a esta fecha.",
  },
  {
    elemento: campo("cuenta-activa"),
    titulo: "Cuenta activa",
    texto: "Si cierras una cuenta en el banco, desmárcala: conserva su historial pero deja de proponerse. En la lista sale atenuada.",
  },
  {
    elemento: campo("cuenta-notas"),
    titulo: "Notas",
    texto: "Lo que quieras recordar: a qué se dedica, el gestor de la oficina…",
    escribir: "Aquí se cobran los recibos domiciliados.",
  },
  {
    elemento: marca("bancos-cuenta-guardar"),
    titulo: "Guardar",
    texto: "Guarda la cuenta (también con Ctrl+Intro). Si algo no está bien, el campo se marca en rojo y te dice qué falla.",
  },
];

/** Pasos de un apunte. Los ejemplos solo se escriben desde el tutorial completo. */
const PASOS_APUNTE: Paso[] = [
  {
    elemento: APUNTE,
    titulo: "El apunte",
    texto:
      "Un apunte es un movimiento de la cuenta: un dinero que entra o que sale, como cada línea del extracto del banco. Ctrl+Intro guarda y Esc cancela.\n\nVamos a anotar uno de ejemplo, que no se guardará.",
  },
  {
    elemento: campo("apunte-fecha"),
    titulo: "Fecha",
    texto: "El día del movimiento. Se propone el del apunte seleccionado o, si no hay ninguno, hoy.",
  },
  {
    elemento: marca("bancos-apunte-tipo"),
    titulo: "Ingreso o cargo",
    texto: "Ingreso es dinero que entra (un cliente te paga); cargo, dinero que sale (un recibo, una comisión). Atajos: Alt+I y Alt+C.",
  },
  {
    elemento: campo("apunte-concepto"),
    titulo: "Concepto",
    texto:
      "Qué es el movimiento, en pocas palabras (hasta 36 letras). Con ↓ eliges de la lista de conceptos habituales (Transferencia, Recibo, Comisiones…) o escribes el tuyo.",
    escribir: "Transferencia",
  },
  {
    elemento: campo("apunte-importe"),
    titulo: "Importe",
    texto: "La cantidad, siempre en positivo: si es ingreso o cargo ya lo dice el botón de arriba. No puede ser cero. Con F9 abres la calculadora.",
    escribir: "350,00",
  },
  {
    elemento: campo("apunte-notas"),
    titulo: "Notas",
    texto: "Un detalle que te ayude a reconocerlo: quién paga, qué factura… Sale en gris junto al concepto en el extracto.",
    escribir: "Ferretería López, factura 15",
  },
  {
    elemento: marca("bancos-apunte-guardar"),
    titulo: "Guardar",
    texto: "Añade el apunte (también con Ctrl+Intro) y el saldo de la cuenta se recalcula.",
  },
];

const sinEjemplos = (pasos: Paso[]) => pasos.map(({ escribir: _, ...paso }) => paso);

/** Tutoriales de las fichas abiertas por el usuario: solo explican, no escriben. */
export const tutorialEditorCuenta: DefinicionTutorial = { titulo: "Cuenta bancaria", pasos: sinEjemplos(PASOS_CUENTA) };
export const tutorialEditorApunte: DefinicionTutorial = { titulo: "Apunte bancario", pasos: sinEjemplos(PASOS_APUNTE) };

export const tutorialBancos: DefinicionTutorial = {
  titulo: "Bancos",
  alSalir: cerrarTodo,
  pasos: [
    {
      titulo: "Bienvenido a Bancos",
      texto:
        "Aquí llevas los movimientos de tus cuentas del banco y de la caja de efectivo, como una libreta: cada entrada y salida de dinero y el saldo que queda. Así sabes cuánto tienes y puedes comprobarlo con el extracto del banco.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("bancos-cuentas"),
      antes: cerrarTodo,
      titulo: "Tus cuentas",
      texto:
        "Cada cuenta con su saldo actual (en rojo si es negativo) y su número de apuntes. Pulsa una para ver sus movimientos; doble clic abre su ficha. Ctrl+↑ y Ctrl+↓ pasan de una a otra.",
    },
    {
      elemento: marca("bancos-buscar-cuentas"),
      antes: cerrarTodo,
      titulo: "Buscar una cuenta",
      texto:
        "Escribe parte del nombre, del IBAN (con o sin espacios), del BIC o de las notas y la lista se queda con las cuentas que coinciden. Es útil cuando llevas muchas. Si la cuenta que estás viendo no coincide, sigue abierta a la derecha.",
    },
    {
      elemento: marca("bancos-nueva-cuenta"),
      antes: cerrarTodo,
      clic: true,
      titulo: "Nueva cuenta",
      texto: "Da de alta una cuenta del banco o la caja. Pulsa «Hazlo por mí» y la abro yo para enseñarte la ficha.",
    },
    ...PASOS_CUENTA.map((paso) => ({ ...paso, antes: abrirCuenta })),
    {
      elemento: marca("bancos-cuenta-cancelar"),
      antes: abrirCuenta,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra la ficha sin guardar (también con Esc). Como era un ejemplo, la cancelamos.",
    },
    {
      elemento: marca("bancos-cabecera"),
      antes: cerrarTodo,
      titulo: "La cuenta elegida",
      texto: "Su nombre, el IBAN, el saldo inicial con su fecha y, a la derecha, el saldo actual: lo que debería haber hoy en la cuenta.",
    },
    {
      elemento: campo("extracto-desde"),
      antes: cerrarTodo,
      titulo: "Desde",
      texto:
        "Para ver solo los movimientos a partir de una fecha, por ejemplo los de este mes. La primera línea pasa a ser el «saldo anterior»: lo que había justo antes de ese día.",
    },
    {
      elemento: campo("extracto-hasta"),
      antes: cerrarTodo,
      titulo: "Hasta",
      texto: "Para no ver lo posterior a una fecha. Deja las dos vacías para ver todo.",
    },
    {
      elemento: marca("bancos-buscar-apuntes"),
      antes: cerrarTodo,
      titulo: "Buscar un apunte",
      texto:
        "Escribe parte del concepto o de las notas («luz», «recibo»), o un importe («25,50» o «-25,50» para un cargo) y el extracto se queda con los apuntes que coinciden. El saldo de cada línea sigue siendo el de la cuenta, no el de la búsqueda, y abajo verás «3 de 120 apuntes». Vacíalo para verlos todos.",
    },
    {
      elemento: marca("bancos-saldo-fecha"),
      antes: cerrarTodo,
      clic: true,
      titulo: "Saldo a una fecha",
      texto:
        "¿Cuánto tenía el 31 de diciembre? Esta ventana te lo dice al momento. Atajo: F5.\n\nPulsa «Hazlo por mí» y la abro.",
    },
    {
      elemento: campo("saldo-fecha"),
      antes: abrirSaldo,
      titulo: "Elige el día",
      texto: "Cambia la fecha y debajo aparece el saldo al final de ese día, contando sus movimientos. Solo consulta: no cambia nada.",
    },
    {
      elemento: marca("bancos-saldo-cerrar"),
      antes: abrirSaldo,
      clic: true,
      titulo: "Cerrar",
      texto: "Cierra la ventana (también con Esc).",
    },
    {
      elemento: marca("bancos-editar-cuenta"),
      antes: cerrarTodo,
      titulo: "Editar la cuenta",
      texto: "Abre la ficha de la cuenta elegida para cambiar su nombre, IBAN, saldo inicial…",
    },
    {
      elemento: marca("bancos-borrar-cuenta"),
      antes: cerrarTodo,
      titulo: "Borrar la cuenta",
      texto: "Elimina la cuenta tras pedirte confirmación. Solo se puede si no tiene apuntes; si ya no la usas, mejor márcala como inactiva.",
    },
    {
      elemento: marca("bancos-extracto"),
      antes: cerrarTodo,
      titulo: "El extracto",
      texto:
        "Los movimientos por orden de fecha: los ingresos en verde, los cargos en rojo y, a la derecha, el saldo después de cada uno. Compáralo con el extracto del banco: si el saldo coincide, todo está apuntado.\n\nMuévete con ↑ y ↓ (Inicio y Fin van al primero y al último). Intro o doble clic edita el apunte; Supr lo borra tras confirmar.",
    },
    {
      elemento: marca("bancos-totales"),
      antes: cerrarTodo,
      titulo: "Totales",
      texto: "Cuántos apuntes ves, la suma de ingresos y de cargos, y el saldo al final del último.",
    },
    {
      elemento: marca("bancos-nuevo-apunte"),
      antes: cerrarTodo,
      clic: true,
      titulo: "Nuevo apunte",
      texto: "Anota un movimiento en la cuenta elegida. Atajo: Ins.\n\nPulsa «Hazlo por mí» y lo abro yo.",
    },
    ...PASOS_APUNTE.map((paso) => ({ ...paso, antes: abrirApunte })),
    {
      elemento: marca("bancos-apunte-cancelar"),
      antes: abrirApunte,
      clic: true,
      titulo: "Cancelar",
      texto: "Cierra sin guardar (también con Esc). Como era un ejemplo, lo cancelamos.",
    },
    {
      elemento: marca("atajos"),
      antes: cerrarTodo,
      titulo: "Atajos de teclado",
      texto: "Abajo tienes siempre las teclas de esta pantalla; F9 abre la calculadora. Con F1 vuelves a ver este tutorial cuando quieras.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes llevar tus cuentas. Pulsa F1 en cualquier pantalla para ver su tutorial.",
    },
  ],
};
