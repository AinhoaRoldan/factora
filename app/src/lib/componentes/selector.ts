// Lógica pura del desplegable propio (Selector.svelte): escribir para saltar a una opción y,
// cuando la lista es larga, para filtrarla. Aquí no hay DOM, para poder probarlo.

/** A partir de cuántas opciones lo escrito filtra la lista en vez de solo saltar. */
export const UMBRAL_FILTRO = 15;
/** Pausa que reinicia lo escrito cuando la lista es corta (solo salta). */
export const PAUSA_BUSQUEDA_MS = 700;

export interface Busqueda {
  texto: string;
  /** Instante (ms) de la última pulsación. */
  instante: number;
}

export const BUSQUEDA_VACIA: Busqueda = { texto: "", instante: 0 };

/** Minúsculas y sin tildes: «Peninsula» encuentra «Península». */
export function normalizar(texto: string): string {
  return texto.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase();
}

/** ¿Debe filtrarse la lista con esta cantidad de opciones? */
export function filtraLista(cantidad: number): boolean {
  return cantidad > UMBRAL_FILTRO;
}

/**
 * Añade una tecla a lo escrito. En listas cortas (`persistente = false`) una pausa larga empieza
 * de nuevo; en las que filtran, lo escrito se queda hasta borrarlo.
 */
export function anadirTecla(previa: Busqueda, tecla: string, ahora: number, persistente: boolean): Busqueda {
  const vigente = persistente || ahora - previa.instante <= PAUSA_BUSQUEDA_MS;
  return { texto: (vigente ? previa.texto : "") + tecla, instante: ahora };
}

/** Quita la última letra escrita. */
export function borrarTecla(previa: Busqueda, ahora: number): Busqueda {
  return { texto: Array.from(previa.texto).slice(0, -1).join(""), instante: ahora };
}

/** Una pulsación de texto: un carácter imprimible sin Ctrl ni Meta (Alt+letra es de otros atajos). */
export function esTeclaDeTexto(e: { key: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean }): boolean {
  return Array.from(e.key).length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey;
}

/**
 * Opciones que contienen todas las palabras escritas (sin mayúsculas ni tildes), en su orden;
 * las que empiezan por lo escrito van primero.
 */
export function filtrar<O extends { etiqueta: string }>(opciones: O[], texto: string): O[] {
  const palabras = normalizar(texto).split(/\s+/).filter(Boolean);
  if (palabras.length === 0) return opciones;
  const coinciden = opciones.filter((o) => {
    const etiqueta = normalizar(o.etiqueta);
    return palabras.every((p) => etiqueta.includes(p));
  });
  const empieza = (o: O) => normalizar(o.etiqueta).startsWith(normalizar(texto).trimStart());
  return [...coinciden.filter(empieza), ...coinciden.filter((o) => !empieza(o))];
}

/**
 * Índice de la opción a la que saltar al escribir `texto`, o -1 si ninguna empieza por ello.
 * Una sola letra (o la misma repetida) recorre las opciones que empiezan por ella a partir de la
 * activa; varias letras distintas buscan, desde la activa, la primera que empieza por todas.
 */
export function saltar(etiquetas: string[], activo: number, texto: string): number {
  const buscado = normalizar(texto);
  if (buscado === "" || etiquetas.length === 0) return -1;
  const repetida = [...buscado].every((c) => c === buscado[0]);
  const prefijo = repetida ? buscado[0] : buscado;
  const inicio = repetida ? activo + 1 : Math.max(activo, 0);
  for (let paso = 0; paso < etiquetas.length; paso++) {
    const i = (inicio + paso) % etiquetas.length;
    if (normalizar(etiquetas[i]).startsWith(prefijo)) return i;
  }
  return -1;
}

/** Aviso para lectores de pantalla sobre la lista filtrada. */
export function resumenFiltro(visibles: number, total: number): string {
  if (visibles === 0) return "Ninguna opción coincide";
  if (visibles === total) return `${total} opciones`;
  return `${visibles} de ${total} opciones`;
}
