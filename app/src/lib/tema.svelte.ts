// Preferencia de tema (claro, oscuro o la del sistema), guardada en localStorage.
// `public/tema-inicial.js` la aplica antes del primer pintado.

export type PreferenciaTema = "sistema" | "claro" | "oscuro";

const CLAVE = "factora.tema";

function leer(): PreferenciaTema {
  try {
    const valor = localStorage.getItem(CLAVE);
    if (valor === "claro" || valor === "oscuro") return valor;
  } catch {
    // Sin almacenamiento local.
  }
  return "sistema";
}

class Tema {
  preferencia = $state<PreferenciaTema>(leer());

  cambiar(preferencia: PreferenciaTema) {
    this.preferencia = preferencia;
    const raiz = document.documentElement;
    try {
      if (preferencia === "sistema") localStorage.removeItem(CLAVE);
      else localStorage.setItem(CLAVE, preferencia);
    } catch {
      // Se aplica igualmente para esta sesión.
    }
    if (preferencia === "sistema") delete raiz.dataset.tema;
    else raiz.dataset.tema = preferencia;
  }
}

export const tema = new Tema();
