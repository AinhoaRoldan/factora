// Tutorial de Veri*factu (F1). Explica qué es, cómo la cadena de huellas delata cualquier cambio
// en una factura ya registrada, verifica la cadena (solo lee) y enseña el QR de la factura
// elegida. No crea, cambia ni envía ningún registro.

import { abrirDialogo, cerrarDialogo, DIALOGO, marca, type DefinicionTutorial } from "../tutorial/tutorial.svelte";

const QR = "QR Veri*factu";

/** Abre el QR del registro elegido si el botón está disponible (hay un alta elegida). */
async function abrirQr() {
  const boton = document.querySelector<HTMLButtonElement>(marca("verifactu-qr"));
  if (boton && !boton.disabled) await abrirDialogo(marca("verifactu-qr"), QR);
}

export const tutorialVerifactu: DefinicionTutorial = {
  titulo: "Veri*factu",
  alSalir: cerrarDialogo,
  pasos: [
    {
      antes: cerrarDialogo,
      titulo: "¿Qué es Veri*factu?",
      texto: "Es el sistema que exige Hacienda a los programas de facturación para que las facturas no puedan alterarse ni borrarse a escondidas.\n\nCada vez que emites una factura o un tique, Factora crea un «registro de facturación» con sus datos principales. Esta pantalla te enseña esos registros. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("verifactu-aviso"),
      antes: cerrarDialogo,
      titulo: "Registros guardados en tu ordenador",
      texto: "Factora guarda los registros en los datos de tu empresa, pero todavía no los envía a la Agencia Tributaria (AEAT) ni los firma con certificado digital. Consulta con tu asesor qué te exige la ley según tu caso y sus plazos.",
    },
    {
      elemento: marca("verifactu-registros"),
      antes: cerrarDialogo,
      titulo: "La lista de registros",
      texto: "Uno por cada factura o tique emitido («Alta») y otro por cada factura anulada («Anulación»), en el orden en que se crearon.\n\nLa columna Tipo dice qué clase de factura es: F1 completa, F2 simplificada (tique), F3 factura que sustituye a tiques, y R1, R4 o R5 las rectificativas.",
    },
    {
      elemento: marca("verifactu-registros"),
      antes: cerrarDialogo,
      titulo: "La huella",
      texto: "La huella es un código de 64 letras y números que se calcula con los datos del registro: tu NIF, el número de factura, la fecha, la cuota de IVA, el importe…\n\nFunciona como una huella dactilar: si cambiara un solo céntimo, la huella saldría completamente distinta. Por eso basta compararla para saber si algo se ha tocado.",
    },
    {
      elemento: marca("verifactu-detalle"),
      antes: cerrarDialogo,
      titulo: "La cadena de huellas",
      texto: "Cada registro incluye en su cálculo la huella del registro anterior: es como una cadena en la que cada eslabón lleva una marca del anterior.\n\nSi alguien modificara una factura antigua, su huella cambiaría y ya no cuadraría con la que guarda el registro siguiente, y así hasta el final. Por eso una factura emitida no se cambia: si hay un error, se hace una rectificativa o se anula, y eso queda en un registro nuevo.",
    },
    {
      elemento: "#verifactu-desde",
      antes: cerrarDialogo,
      titulo: "Desde y hasta",
      texto: "Para ver solo los registros de unas fechas (por ejemplo, un trimestre). Vacío: todos. Solo cambia lo que se ve.",
    },
    {
      elemento: marca("verifactu-recuento"),
      antes: cerrarDialogo,
      titulo: "Recuento",
      texto: "Cuántos registros hay en la vista.",
    },
    {
      elemento: marca("verifactu-verificar"),
      antes: cerrarDialogo,
      clic: true,
      titulo: "Verificar la cadena",
      texto: "Vuelve a calcular la huella de todos los registros, desde el primero, y comprueba que cada uno enlaza con el anterior. Solo lee: no cambia nada. Atajo: F5.\n\nPulsa «Hazlo por mí» y la compruebo.",
    },
    {
      elemento: marca("verifactu-resultado"),
      antes: cerrarDialogo,
      titulo: "El resultado",
      texto: "Si todo cuadra verás «Cadena íntegra» en verde. Si algún registro se hubiera alterado por fuera de Factora, aparecería marcado en rojo.",
    },
    {
      elemento: marca("verifactu-qr"),
      antes: cerrarDialogo,
      clic: true,
      titulo: "El código QR",
      texto: "Cada factura impresa lleva un código QR con la dirección de la web de la AEAT donde se puede cotejar: tu NIF, el número, la fecha y el importe. Elige un registro de alta y pulsa aquí (o Intro) para verlo.\n\nSi hay uno elegido, lo abro yo.",
    },
    {
      elemento: DIALOGO,
      antes: abrirQr,
      titulo: "QR de la factura",
      texto: "Este es el mismo código que sale en la factura impresa. Debajo tienes la dirección que contiene. Mientras Factora no envíe los registros a la AEAT, su web no podrá encontrar la factura.",
    },
    {
      elemento: `${DIALOGO} footer .boton-primario`,
      antes: abrirQr,
      clic: true,
      titulo: "Cerrar",
      texto: "Cierra el QR (también con Esc).",
    },
    {
      elemento: marca("atajos"),
      antes: cerrarDialogo,
      titulo: "Atajos de teclado",
      texto: "↑ y ↓ recorren los registros, Intro muestra el QR y F5 verifica la cadena.",
    },
    {
      antes: cerrarDialogo,
      titulo: "¡Listo!",
      texto: "Ya sabes qué es Veri*factu y cómo comprobar que tus registros están intactos. No tienes que hacer nada especial: los registros se crean solos al emitir.",
    },
  ],
};
