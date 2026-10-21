// Lotes que se ofrecen en la celda «Lote» de las ventas. El backend (`lotes_disponibles`) ya los
// da con existencias y por orden FEFO; aquí solo se filtran por lo escrito y se preparan los textos.

import { formatearFecha, formatearNumero } from "../numeros";
import type { ExistenciaLote } from "../tipos";

export interface OpcionLote {
  lote: string;
  /** «Cad. 05/11/2026» o «Sin caducidad». */
  caducidad: string;
  /** «12 uds.» */
  existencias: string;
  caducado: boolean;
}

export function opcionLote(l: ExistenciaLote): OpcionLote {
  const cantidad = formatearNumero(l.existencias);
  return {
    lote: l.lote,
    caducidad: l.caducidad ? `Cad. ${formatearFecha(l.caducidad)}` : "Sin caducidad",
    existencias: `${cantidad} ${cantidad === "1" ? "ud." : "uds."}`,
    caducado: l.estado === "caducado",
  };
}

/** Lotes cuyo nombre contiene lo escrito (sin distinguir mayúsculas); sin texto, todos. Se
 * conserva el orden FEFO del backend. */
export function filtrarLotes(lotes: ExistenciaLote[], texto: string): ExistenciaLote[] {
  const buscado = texto.trim().toLocaleUpperCase();
  if (!buscado) return lotes;
  return lotes.filter((l) => l.lote.toLocaleUpperCase().includes(buscado));
}
