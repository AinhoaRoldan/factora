// Cuentas de la lista con muchas filas (Fichero.svelte): qué filas se pintan y hasta dónde hay que
// desplazar para que la elegida quede a la vista. Puro, para poder probarlo.

export interface EntradaVentana {
  /** Filas que tiene la lista. */
  total: number;
  /** Píxeles desplazados desde arriba. */
  desplazamiento: number;
  /** Alto de la zona visible. */
  altoVisible: number;
  altoFila: number;
  /** Cabecera fija de la tabla: tapa los primeros píxeles de la zona visible. */
  altoCabecera: number;
  /** Filas extra que se pintan por arriba y por abajo para que el desplazamiento rápido no enseñe huecos. */
  margen: number;
}

/** Filas `[inicio, fin)` que hay que pintar. */
export function ventanaDeFilas(e: EntradaVentana): { inicio: number; fin: number } {
  if (e.total <= 0 || e.altoFila <= 0) return { inicio: 0, fin: Math.max(0, e.total) };
  const primera = Math.floor(Math.max(0, e.desplazamiento - e.altoCabecera) / e.altoFila);
  const ultima = Math.ceil((e.desplazamiento + e.altoVisible) / e.altoFila);
  const inicio = Math.min(e.total, Math.max(0, primera - e.margen));
  const fin = Math.min(e.total, Math.max(inicio, ultima + e.margen));
  return { inicio, fin };
}

/** Desplazamiento que deja a la vista la fila `posicion` moviendo lo mínimo (el actual si ya se ve). */
export function desplazamientoParaVer(posicion: number, desplazamiento: number, altoVisible: number, altoFila: number, altoCabecera: number): number {
  const arriba = posicion * altoFila;
  const abajo = arriba + altoFila + altoCabecera;
  if (arriba < desplazamiento) return Math.max(0, arriba);
  if (abajo > desplazamiento + altoVisible) return Math.max(0, abajo - altoVisible);
  return desplazamiento;
}
