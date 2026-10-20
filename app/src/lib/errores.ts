// Presentación de los errores del backend.

import { FalloApp } from "./api";
import type { ErrorApp } from "./tipos";

export function errorDe(e: unknown): ErrorApp {
  return e instanceof FalloApp ? e.error : { tipo: "interno", mensaje: String(e) };
}

export function capitalizar(texto: string): string {
  return texto.charAt(0).toUpperCase() + texto.slice(1);
}

/** Texto para el usuario de un error que no se muestra junto a un campo. */
export function mensajeError(e: unknown): string {
  const error = errorDe(e);
  switch (error.tipo) {
    case "validacion":
      return error.errores.map((c) => capitalizar(c.mensaje)).join(". ");
    case "no_encontrado":
      return `El ${error.entidad} ya no existe; puede que se haya borrado.`;
    case "duplicado":
      return `Ya existe otro ${error.entidad} con ${error.campo} «${error.valor}».`;
    case "almacenamiento":
      return `Error de la base de datos: ${error.mensaje}`;
    case "no_permitido":
      return capitalizar(error.mensaje) + ".";
    case "sin_empresa":
      return "No hay ninguna empresa abierta.";
    case "interno":
      return `Error inesperado: ${error.mensaje}`;
  }
}
