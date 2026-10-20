// Acciones de Svelte reutilizables.

const ENFOCABLES =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

export function enfocables(contenedor: HTMLElement): HTMLElement[] {
  return [...contenedor.querySelectorAll<HTMLElement>(ENFOCABLES)].filter((e) => e.offsetParent !== null);
}

/** Mantiene el foco del tabulador dentro de un diálogo modal. */
export function atraparFoco(nodo: HTMLElement) {
  function teclado(e: KeyboardEvent) {
    if (e.key !== "Tab") return;
    const lista = enfocables(nodo);
    if (lista.length === 0) return;
    const primero = lista[0];
    const ultimo = lista[lista.length - 1];
    if (e.shiftKey && document.activeElement === primero) {
      e.preventDefault();
      ultimo.focus();
    } else if (!e.shiftKey && document.activeElement === ultimo) {
      e.preventDefault();
      primero.focus();
    }
  }
  // Si el foco se ha perdido (p. ej. el botón pulsado se ha deshabilitado y el foco ha caído en
  // <body>), el tabulador vuelve al diálogo en lugar de ir a la barra lateral.
  function recuperar(e: KeyboardEvent) {
    if (e.key !== "Tab" || (document.activeElement !== document.body && document.activeElement !== null)) return;
    const lista = enfocables(nodo);
    if (lista.length === 0) return;
    e.preventDefault();
    (e.shiftKey ? lista[lista.length - 1] : lista[0]).focus();
  }
  nodo.addEventListener("keydown", teclado);
  window.addEventListener("keydown", recuperar);
  return {
    destroy: () => {
      nodo.removeEventListener("keydown", teclado);
      window.removeEventListener("keydown", recuperar);
    },
  };
}

/** Indica si el elemento recibe texto (así las teclas de edición no disparan atajos). */
export function esEditable(destino: EventTarget | null): boolean {
  if (!(destino instanceof HTMLElement)) return false;
  return destino.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(destino.tagName);
}
