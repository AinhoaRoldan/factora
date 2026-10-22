// Filtro de la lista de registros Veri*factu (puro, para poder probarlo). La consulta la resuelve
// la base de datos; aquí solo se arma lo que se le pide.

import type { EstadoAeatFiltro, FiltroRegistros } from "../tipos";

/** Registros que se piden de una vez («Ver más» trae otros tantos). */
export const POR_PAGINA = 200;

export type FiltroEstado = EstadoAeatFiltro | "todos";

export const FILTROS_ESTADO: { valor: FiltroEstado; etiqueta: string }[] = [
  { valor: "todos", etiqueta: "Todos" },
  { valor: "pendiente", etiqueta: "Pendientes" },
  { valor: "aceptado", etiqueta: "Aceptados" },
  { valor: "con_errores", etiqueta: "Con errores" },
  { valor: "rechazado", etiqueta: "Rechazados" },
];

/** Fechas de todo el ejercicio (por omisión se ve solo el de la empresa); sin ejercicio, sin límite. */
export function ejercicioCompleto(ejercicio: number | undefined): { desde: string | null; hasta: string | null } {
  if (!ejercicio) return { desde: null, hasta: null };
  return { desde: `${ejercicio}-01-01`, hasta: `${ejercicio}-12-31` };
}

/** Lo que se pide al backend: el texto sin espacios sobrantes y «todos» como sin filtro de estado. */
export function filtroRegistros(
  campos: { desde: string | null; hasta: string | null; texto: string; estado: FiltroEstado },
  limite: number,
  desplazamiento: number,
): FiltroRegistros {
  const texto = campos.texto.trim();
  return {
    desde: campos.desde || null,
    hasta: campos.hasta || null,
    texto: texto === "" ? null : texto,
    estado: campos.estado === "todos" ? null : campos.estado,
    entorno: "pruebas",
    limite,
    desplazamiento,
  };
}

/** ¿Hay algún filtro de texto o estado aplicado (que «Quitar filtros» pueda deshacer)? */
export function hayFiltro(texto: string, estado: FiltroEstado): boolean {
  return texto.trim() !== "" || estado !== "todos";
}

/** «200 de 1.534 registros» / «1 registro». */
export function textoRecuento(cargados: number, total: number): string {
  const palabra = total === 1 ? "registro" : "registros";
  if (cargados >= total) return `${total.toLocaleString("es-ES")} ${palabra}`;
  return `${cargados.toLocaleString("es-ES")} de ${total.toLocaleString("es-ES")} ${palabra}`;
}
