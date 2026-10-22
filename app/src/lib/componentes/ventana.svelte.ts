// Estado de una lista con muchas filas que solo pinta las que se ven (Fichero.svelte, listado de
// documentos…). Las cuentas están en ventana.ts; aquí va el estado reactivo y la medida en pantalla.

import { desplazamientoParaVer, ventanaDeFilas } from "./ventana";

/** Con más filas que estas se pintan solo las visibles. */
export const FILAS_PARA_VENTANA = 150;
const FILAS_DE_MARGEN = 12;

export class VentanaFilas {
  /** Píxeles desplazados desde arriba (lo pone el `onscroll` del contenedor). */
  desplazamiento = $state(0);
  /** Alto de la zona visible (`bind:clientHeight` del contenedor). */
  altoVisible = $state(600);
  /** Alto de una fila y de la cabecera: se miden en pantalla (dependen del tamaño de letra). */
  altoFila = $state(30);
  altoCabecera = $state(36);

  /** ¿Se pintan solo las visibles con esta cantidad de filas? */
  activa(total: number): boolean {
    return total > FILAS_PARA_VENTANA;
  }

  /** Filas `[inicio, fin)` que se pintan: todas si son pocas. */
  rango(total: number): { inicio: number; fin: number } {
    if (!this.activa(total)) return { inicio: 0, fin: total };
    return ventanaDeFilas({
      total,
      desplazamiento: this.desplazamiento,
      altoVisible: this.altoVisible,
      altoFila: this.altoFila,
      altoCabecera: this.altoCabecera,
      margen: FILAS_DE_MARGEN,
    });
  }

  /** Alto de las filas que no se pintan antes y después del rango (para los rellenos de la tabla). */
  rellenos(total: number, rango: { inicio: number; fin: number }): { antes: number; despues: number } {
    return { antes: rango.inicio * this.altoFila, despues: (total - rango.fin) * this.altoFila };
  }

  /** Mide una fila y la cabecera reales de la tabla (la primera fila con `id`). */
  medir(tabla: HTMLElement | undefined) {
    const alto = tabla?.querySelector<HTMLElement>("tbody tr[id]")?.getBoundingClientRect().height ?? 0;
    if (alto > 0 && Math.abs(alto - this.altoFila) > 0.01) this.altoFila = alto;
    const altoTh = tabla?.querySelector<HTMLElement>("thead th")?.getBoundingClientRect().height ?? 0;
    if (altoTh > 0 && Math.abs(altoTh - this.altoCabecera) > 0.01) this.altoCabecera = altoTh;
  }

  /** Desplaza el contenedor lo justo para que la fila `posicion` quede a la vista, esté o no pintada. */
  mostrar(contenedor: HTMLElement, posicion: number) {
    contenedor.scrollTop = desplazamientoParaVer(posicion, contenedor.scrollTop, contenedor.clientHeight, this.altoFila, this.altoCabecera);
    this.desplazamiento = contenedor.scrollTop;
  }
}
