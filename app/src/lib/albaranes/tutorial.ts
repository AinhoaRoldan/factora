// Tutoriales del aviso de albaranes por facturar (F1 con el aviso abierto). Solo explica: no
// pulsa ningún botón.

import { marca, type DefinicionTutorial } from "../tutorial/tutorial.svelte";

export const tutorialAvisoAlbaranes: DefinicionTutorial = {
  titulo: "Albaranes por facturar",
  pasos: [
    {
      titulo: "Albaranes por facturar",
      texto:
        "Este aviso sale al abrir la empresa cuando tienes albaranes sin facturar a punto de pasar el plazo, o que ya lo han pasado.\n\nCuando entregas algo a una empresa o a un profesional, la factura de lo entregado en un mes tienes que hacerla antes del día 16 del mes siguiente. Si es un particular, en el momento de la entrega.",
    },
    {
      elemento: marca("aviso-albaranes-resumen"),
      titulo: "Resumen",
      texto: "Cuántos albaranes están en esa situación y si alguno ya ha pasado el plazo.",
    },
    {
      elemento: marca("aviso-albaranes-lista"),
      titulo: "Los albaranes",
      texto:
        "Cada albarán con su número y fecha, el cliente, el importe y el último día para hacer su factura. En rojo, los que ya han pasado el plazo; los más urgentes salen arriba.",
    },
    {
      elemento: marca("aviso-albaranes-ver"),
      titulo: "Ver albaranes",
      texto:
        "Te lleva a la lista de albaranes, desde donde los facturas con «Facturar albaranes». Cerrar solo quita el aviso: no cambia nada y volverá a salir la próxima vez que abras la empresa si siguen sin facturar.",
    },
    {
      titulo: "¡Listo!",
      texto: "Si no quieres este aviso, o lo quieres con más o menos días de margen, cámbialo en Configuración.",
    },
  ],
};
