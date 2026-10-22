// Tutorial (F1) de la ventana de contraseña del certificado (al importarlo, comprobarlo o
// recordar su contraseña). Solo explica: no escribe nada, no comprueba ni guarda ninguna contraseña.

import { campo, marca, type DefinicionTutorial } from "../tutorial/tutorial.svelte";

const VENTANA = '[role="dialog"][aria-labelledby="clave-certificado-titulo"]';

export const tutorialDialogoClaveCertificado: DefinicionTutorial = {
  titulo: "Contraseña del certificado",
  pasos: [
    {
      elemento: VENTANA,
      titulo: "La contraseña de tu certificado",
      texto:
        "El certificado electrónico es un fichero protegido con una contraseña: la que pusiste al pedirlo o al exportarlo desde el navegador. Sin ella nadie puede usarlo, ni siquiera quien tenga el fichero.\n\nUsa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: campo("certificado-clave"),
      titulo: "Escríbela aquí",
      texto:
        "Se comprueba al momento. Si no es la correcta, el campo se marca en rojo y puedes probar otra vez. Factora no la guarda en sus ficheros: solo la usa para abrir el certificado.\n\nSi importas una carpeta, esta contraseña se prueba con todos sus ficheros: los que tengan otra quedan en el informe para importarlos aparte.",
    },
    {
      elemento: campo("certificado-recordar"),
      titulo: "Recordarla",
      texto:
        "Si lo marcas, la contraseña queda guardada en el llavero de tu sistema (el mismo que usa el navegador). Así Factora no la pide cada vez y puede enviar solo a la AEAT. Si no hay llavero en tu equipo, esta opción no aparece.",
    },
    {
      elemento: marca("certificados-clave-aceptar"),
      titulo: "Aceptar",
      texto: "Comprueba la contraseña y sigue (también con Intro). Si es un certificado caducado, se guarda pero no se podrá usar.",
    },
  ],
};
