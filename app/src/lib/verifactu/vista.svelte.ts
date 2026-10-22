// Vista de Veri*factu que se muestra al entrar. Al abrir otra empresa desde «Todas las empresas» la
// pantalla se vuelve a crear; así la nueva empresa se abre directamente en «Envío a la AEAT».

export type VistaVerifactu = "registros" | "envio" | "empresas" | "declaracion";

class VistaInicial {
  private pedida: VistaVerifactu | null = null;

  /** Pide que la próxima vez que se abra Veri*factu empiece en `vista`. */
  pedir(vista: VistaVerifactu) {
    this.pedida = vista;
  }

  /** La vista pedida (una sola vez) o la de por omisión. */
  tomar(): VistaVerifactu {
    const vista = this.pedida ?? "registros";
    this.pedida = null;
    return vista;
  }
}

export const vistaInicial = new VistaInicial();
