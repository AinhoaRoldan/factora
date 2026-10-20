// Estado global de la calculadora: abierta o no y, si se abrió desde un campo, dónde volcar el
// resultado (Ctrl+Intro).

class Calculadora {
  abierta = $state(false);
  /** Valor con el que se abre (texto decimal con punto). */
  inicial = $state("");
  /** Etiqueta del campo de destino, para mostrarla. */
  destino = $state<string | null>(null);
  #volcar: ((valor: string) => void) | null = null;

  abrir(inicial = "", destino?: { etiqueta: string; volcar: (valor: string) => void }) {
    this.inicial = inicial;
    this.destino = destino?.etiqueta ?? null;
    this.#volcar = destino?.volcar ?? null;
    this.abierta = true;
  }

  cerrar() {
    this.abierta = false;
    this.destino = null;
    this.#volcar = null;
  }

  /** Entrega el resultado al campo de destino y cierra. */
  volcar(valor: string) {
    const volcar = this.#volcar;
    this.cerrar();
    volcar?.(valor);
  }
}

export const calculadora = new Calculadora();
