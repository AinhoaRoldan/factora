// Reparto de los errores del backend entre los campos de un formulario.

import { tick } from "svelte";
import { enfocables } from "./acciones";
import { capitalizar, errorDe, mensajeError } from "./errores";

export interface ErroresFormulario<C extends string> {
  campos: Partial<Record<C, string>>;
  general: string;
}

/**
 * Asigna cada error de validación (o de duplicado) a su campo; lo que no corresponde a ningún
 * campo va al mensaje general, que si no indica cuántos campos revisar.
 */
export function repartirErrores<C extends string>(e: unknown, esCampo: (campo: string) => campo is C): ErroresFormulario<C> {
  const error = errorDe(e);
  const campos: Partial<Record<C, string>> = {};
  const sueltos: string[] = [];
  if (error.tipo === "validacion") {
    for (const { campo, mensaje } of error.errores) {
      if (!esCampo(campo)) sueltos.push(capitalizar(mensaje));
      else campos[campo] = campos[campo] ? `${campos[campo]}. ${mensaje}` : capitalizar(mensaje);
    }
  } else if (error.tipo === "duplicado" && esCampo(error.campo)) {
    campos[error.campo] = `Ya lo usa otro ${error.entidad}`;
  } else {
    sueltos.push(mensajeError(error));
  }
  const cuantos = Object.keys(campos).length;
  const general = sueltos.join(" ") || (cuantos === 1 ? "Revisa el campo marcado." : `Revisa los ${cuantos} campos marcados.`);
  return { campos, general };
}

/** Lleva el foco al primer control marcado como no válido dentro de `contenedor`. */
export async function enfocarPrimerError(contenedor: HTMLElement | undefined) {
  await tick();
  if (!contenedor) return;
  enfocables(contenedor)
    .find((e) => e.getAttribute("aria-invalid") === "true")
    ?.focus();
}

/** Atributos ARIA de un control según su error y si tiene texto de ayuda. */
export function ariaCampo(prefijo: string, campo: string, error: string | undefined, conAyuda = false) {
  return {
    "aria-invalid": error ? ("true" as const) : undefined,
    "aria-describedby": error || conAyuda ? `${prefijo}-${campo}-mensaje` : undefined,
  };
}
