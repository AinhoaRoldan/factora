// Avisos breves («Guardada la factura…») que se muestran abajo a la derecha y desaparecen solos.

class Avisos {
  texto = $state<string | null>(null);
  private temporizador: ReturnType<typeof setTimeout> | undefined;

  avisar(texto: string, duracion = 2800) {
    this.texto = texto;
    clearTimeout(this.temporizador);
    this.temporizador = setTimeout(() => (this.texto = null), duracion);
  }
}

export const avisos = new Avisos();
