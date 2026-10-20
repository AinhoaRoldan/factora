// Presentación de importes, porcentajes y fechas de la contabilidad (solo formato: los cálculos
// los hace el backend).

import { errorDe, mensajeError } from "../errores";
import type { Decimal, Periodo, PeriodoFiscal } from "../tipos";

const EUROS = new Intl.NumberFormat("es-ES", { minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: true });
const PORCENTAJE = new Intl.NumberFormat("es-ES", { maximumFractionDigits: 4 });

export function importe(valor: Decimal | null | undefined): string {
  if (valor === null || valor === undefined || valor === "") return "";
  return EUROS.format(Number(valor));
}

export function porcentaje(valor: Decimal): string {
  return `${PORCENTAJE.format(Number(valor))} %`;
}

export function esNegativo(valor: Decimal): boolean {
  return Number(valor) < 0;
}

export function esCero(valor: Decimal): boolean {
  return Number(valor) === 0;
}

/** AAAA-MM-DD → DD/MM/AAAA. */
export function fecha(iso: string | null | undefined): string {
  if (!iso) return "";
  const [a, m, d] = iso.split("-");
  return `${d}/${m}/${a}`;
}

export const NOMBRES_PERIODO: Record<Periodo, string> = {
  "1T": "1.er trimestre",
  "2T": "2.º trimestre",
  "3T": "3.er trimestre",
  "4T": "4.º trimestre",
  "0A": "Año completo",
};

export function nombrePeriodo(p: PeriodoFiscal): string {
  return p.periodo === "0A" ? `Ejercicio ${p.ejercicio}` : `${p.periodo} ${p.ejercicio}`;
}

/** Primer y último día de un periodo en AAAA-MM-DD. */
export function limites(p: PeriodoFiscal): [string, string] {
  const meses: Record<Periodo, [string, string]> = {
    "1T": ["01-01", "03-31"],
    "2T": ["04-01", "06-30"],
    "3T": ["07-01", "09-30"],
    "4T": ["10-01", "12-31"],
    "0A": ["01-01", "12-31"],
  };
  const [desde, hasta] = meses[p.periodo];
  return [`${p.ejercicio}-${desde}`, `${p.ejercicio}-${hasta}`];
}

/** Texto de cualquier error del backend, también de los que traen `mensaje` (no permitido, sin empresa…). */
export function textoError(e: unknown): string {
  const error = errorDe(e) as { tipo: string; mensaje?: string };
  if (error.tipo === "sin_empresa") return "No hay ninguna empresa abierta.";
  if (error.tipo === "no_permitido" && error.mensaje) return error.mensaje.charAt(0).toUpperCase() + error.mensaje.slice(1) + ".";
  return mensajeError(e) ?? error.mensaje ?? String(e);
}
