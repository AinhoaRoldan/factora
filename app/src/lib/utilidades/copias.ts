// Filtro de la lista de copias de seguridad (de todas las empresas): texto, empresa, fecha y origen
// de la copia. Todo puro, para poder probarlo sin interfaz.

import { contieneTodas } from "../empresas/busqueda";
import type { InfoCopia } from "../tipos";

export type TipoCopia = "todas" | "manuales" | "programadas" | "ejercicio";

export interface FiltroCopias {
  /** Palabras que deben estar en la empresa (código, nombre, NIF) o en el nombre del fichero. */
  texto: string;
  /** Código de empresa; vacío = todas. */
  empresa: string;
  /** Fecha ISO («2026-10-01») inclusive; null = sin límite. */
  desde: string | null;
  hasta: string | null;
  tipo: TipoCopia;
}

export const SIN_FILTRO: FiltroCopias = { texto: "", empresa: "", desde: null, hasta: null, tipo: "todas" };

export const TIPOS_COPIA: { valor: TipoCopia; etiqueta: string }[] = [
  { valor: "todas", etiqueta: "Todas" },
  { valor: "manuales", etiqueta: "Manuales" },
  { valor: "programadas", etiqueta: "Programadas" },
  { valor: "ejercicio", etiqueta: "De ejercicio" },
];

export function nombreFichero(ruta: string): string {
  return ruta.split(/[\\/]/).pop() ?? ruta;
}

/** Qué es la copia: programada, de archivar un ejercicio o hecha a mano (completa). */
export function tipoDe(c: InfoCopia): Exclude<TipoCopia, "todas"> {
  if (c.manifiesto.programada) return "programadas";
  return c.manifiesto.ejercicio ? "ejercicio" : "manuales";
}

export function filtrarCopias(copias: InfoCopia[], f: FiltroCopias): InfoCopia[] {
  return copias.filter((c) => {
    const m = c.manifiesto;
    const dia = m.creada.slice(0, 10);
    return (
      (f.empresa === "" || m.empresa.codigo === f.empresa) &&
      (f.desde === null || dia >= f.desde) &&
      (f.hasta === null || dia <= f.hasta) &&
      (f.tipo === "todas" || tipoDe(c) === f.tipo) &&
      contieneTodas(`${m.empresa.codigo} ${m.empresa.nombre} ${m.empresa.nif} ${nombreFichero(c.ruta)}`, f.texto)
    );
  });
}

/** Empresas que tienen alguna copia, por código, con cuántas tienen. */
export function empresasConCopias(copias: InfoCopia[]): { codigo: string; nombre: string; copias: number }[] {
  const mapa = new Map<string, { codigo: string; nombre: string; copias: number }>();
  for (const c of copias) {
    const { codigo, nombre } = c.manifiesto.empresa;
    const actual = mapa.get(codigo) ?? { codigo, nombre, copias: 0 };
    actual.copias += 1;
    mapa.set(codigo, actual);
  }
  return [...mapa.values()].sort((a, b) => a.codigo.localeCompare(b.codigo));
}

/** True si algún filtro está puesto (para ofrecer «Quitar filtros»). */
export function hayFiltro(f: FiltroCopias): boolean {
  return f.texto.trim() !== "" || f.empresa !== "" || f.desde !== null || f.hasta !== null || f.tipo !== "todas";
}
