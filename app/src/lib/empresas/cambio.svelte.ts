// Ventana «Cambiar de empresa» (Ctrl+K o el botón de la barra lateral): elegir otra empresa sin
// pasar por la pantalla de bienvenida.

class CambioEmpresa {
  abierto = $state(false);

  abrir() {
    this.abierto = true;
  }

  cerrar() {
    this.abierto = false;
  }
}

export const cambioEmpresa = new CambioEmpresa();
