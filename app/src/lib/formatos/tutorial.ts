// Tutorial del Editor de formatos (F1). Solo señala y explica: no cambia de formato, no escribe en
// la plantilla, no genera la vista previa ni guarda o restablece nada.

import { marca, type DefinicionTutorial } from "../tutorial/tutorial.svelte";

export const tutorialFormatos: DefinicionTutorial = {
  titulo: "Editor de formatos",
  pasos: [
    {
      titulo: "Bienvenido al Editor de formatos",
      texto: "Aquí se decide cómo quedan tus documentos impresos: dónde van tus datos y los del cliente, los colores, el tamaño de la letra, las columnas de las líneas…\n\nNo hace falta tocar nada: Factora trae un formato listo para usar. Esta pantalla es para quien quiera personalizarlo. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("formatos-tipos"),
      titulo: "Qué documento",
      texto: "Cada tipo de documento (factura, tique, albarán, presupuesto y pedido a proveedor) tiene su propio formato. Pulsa el que quieras ver o cambiar.\n\nSi tenías cambios sin guardar, Factora te pregunta antes de descartarlos.",
    },
    {
      elemento: "#formato-codigo",
      titulo: "La plantilla",
      texto: "El formato está escrito en Typst, un lenguaje sencillo para componer páginas. No hace falta entenderlo todo para hacer cambios pequeños. Por ejemplo:\n• En la línea «#let acento = rgb(\"#0F766E\")» puedes cambiar el color de los títulos.\n• En «#set text(… size: 9pt …)», el tamaño de la letra.\n\nTab y Mayús+Tab sangran las líneas, como en un editor de código.",
    },
    {
      elemento: marca("formatos-ayuda"),
      titulo: "Los datos del documento",
      texto: "La plantilla recibe los datos de cada documento ya preparados: el título, el número, la fecha, tu empresa, el cliente, las líneas, los totales, el QR de Veri*factu… Los importes llegan ya escritos en euros, con coma decimal.\n\nSi tu empresa usa tallas, colores o lotes, cada línea trae también su talla, color, lote y caducidad, y el formato incorporado los imprime en sus columnas cuando algún documento los lleva.",
    },
    {
      elemento: "#formato-codigo",
      titulo: "Cuidado con el QR de las facturas",
      texto: "La ley exige que las facturas lleven el código QR de Veri*factu arriba y centrado, con «QR tributario:» encima y «Factura verificable en la sede electrónica de la AEAT» debajo. Está en el bloque «if d.qr_svg != none» del formato.\n\nSi cambias el diseño, conserva ese bloque (puedes moverlo o cambiar su tamaño, de 30 a 40 mm) y no quites las dos frases. «Restablecer» devuelve el formato original.",
    },
    {
      elemento: "#formato-documento",
      titulo: "Datos de la vista previa",
      texto: "Con qué datos se prueba la plantilla: un documento de ejemplo o uno de tus documentos reales (salen los 30 más recientes de ese tipo).",
    },
    {
      elemento: marca("formatos-vista-previa"),
      titulo: "Vista previa",
      texto: "Prepara el PDF con la plantilla tal como está en el editor y lo abre en tu visor de PDF, sin guardar nada. Si hay un error en el código, aparece en rojo debajo del editor con la explicación. Atajo: F5.",
    },
    {
      elemento: marca("formatos-guardar"),
      titulo: "Guardar",
      texto: "Guarda la plantilla para que tus documentos se impriman con ella a partir de ahora. Antes comprueba que no tiene errores; si los tiene, no la guarda y te los enseña. Solo se activa cuando hay cambios («Sin guardar»). Atajo: Ctrl+G.",
    },
    {
      elemento: marca("formatos-restablecer"),
      titulo: "Restablecer",
      texto: "Si algo se ha estropeado o quieres volver a empezar, borra tu formato personalizado de ese documento y vuelve al que trae Factora. Te pide confirmación.",
    },
    {
      elemento: marca("atajos"),
      titulo: "Atajos de teclado",
      texto: "F5 abre la vista previa, Ctrl+G guarda y Tab / Mayús+Tab sangran las líneas.",
    },
    {
      titulo: "¡Listo!",
      texto: "Un consejo: cambia poco cada vez y mira la vista previa antes de guardar. Si te pierdes, «Restablecer» lo deja como al principio.",
    },
  ],
};
