// Pantalla activa, guardada en el fragmento de la URL (#facturas, #clientes…) para que la barra
// lateral sean enlaces normales y la pantalla se conserve al recargar.

const INICIAL = "facturas";

function leer(): string {
  return decodeURIComponent(location.hash.replace(/^#/, "")) || INICIAL;
}

class Navegacion {
  ruta = $state(leer());

  constructor() {
    window.addEventListener("hashchange", () => (this.ruta = leer()));
  }

  ir(ruta: string) {
    if (ruta === this.ruta) return;
    location.hash = ruta;
  }
}

export const navegacion = new Navegacion();
