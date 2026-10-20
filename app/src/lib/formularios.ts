// Reparto de los errores del backend entre los campos de un formulario.

import { capitalizar, errorDe, mensajeError } from "./errores";

export interface ErroresFormulario {
  /** Mensaje por campo (los nombres son los del backend). */
  campos: Record<string, string>;
  /** Mensaje general para mostrar encima del formulario. */
  general: string;
}

/** `campos` son los nombres que el formulario sabe mostrar junto a un control. */
export function erroresFormulario(e: unknown, campos: readonly string[]): ErroresFormulario {
  const error = errorDe(e);
  const porCampo: Record<string, string> = {};
  const sueltos: string[] = [];
  if (error.tipo === "validacion") {
    for (const { campo, mensaje } of error.errores) {
      if (!campos.includes(campo)) sueltos.push(capitalizar(mensaje));
      else porCampo[campo] = porCampo[campo] ? `${porCampo[campo]}. ${mensaje}` : capitalizar(mensaje);
    }
  } else if (error.tipo === "duplicado" && campos.includes(error.campo)) {
    porCampo[error.campo] = `Ya lo usa otra ${error.entidad}`;
  } else {
    sueltos.push(mensajeError(error));
  }
  const cuantos = Object.keys(porCampo).length;
  const general = sueltos.join(" ") || (cuantos === 1 ? "Revisa el campo marcado." : `Revisa los ${cuantos} campos marcados.`);
  return { campos: porCampo, general };
}
