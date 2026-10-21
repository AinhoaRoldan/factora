// Tutoriales paso a paso (F1): cada pantalla define sus pasos junto a su código y los registra
// mientras está montada; el componente <Tutorial /> de App los muestra resaltando cada elemento.
// Si hay varias pantallas registradas (p. ej. la lista y su editor abierto) manda la última.

import { onMount } from "svelte";

export interface Paso {
  /** Selector CSS del elemento a resaltar; sin elemento la burbuja sale centrada. */
  elemento?: string;
  titulo: string;
  texto: string;
  /** Deja la pantalla lista para el paso (abrir el editor…). Se ejecuta cada vez que se llega
   * al paso, también al volver atrás, así que debe poder repetirse sin efectos raros. */
  antes?: () => void | Promise<void>;
  /** Al avanzar, el puntero del tutorial hace clic en el elemento. */
  clic?: boolean;
  /** Texto de ejemplo que el puntero escribe en el campo (solo si está vacío o es distinto). */
  escribir?: string;
}

export interface DefinicionTutorial {
  titulo: string;
  pasos: Paso[];
  /** Deja la pantalla como estaba al salir (cerrar el editor que abrió el tutorial…). */
  alSalir?: () => void | Promise<void>;
}

class EstadoTutorial {
  #registrados = $state.raw<DefinicionTutorial[]>([]);
  /** Tutorial en curso. */
  activo = $state.raw<DefinicionTutorial | null>(null);

  /** El tutorial que abriría F1 en la pantalla actual. */
  get disponible(): DefinicionTutorial | null {
    return this.#registrados.at(-1) ?? null;
  }

  /** Registra un tutorial; devuelve la función que lo retira. */
  registrar(definicion: DefinicionTutorial): () => void {
    this.#registrados = [...this.#registrados, definicion];
    return () => (this.#registrados = this.#registrados.filter((d) => d !== definicion));
  }

  abrir() {
    if (!this.activo && this.disponible) this.activo = this.disponible;
  }

  async cerrar() {
    const activo = this.activo;
    this.activo = null;
    await activo?.alSalir?.();
  }
}

export const tutorial = new EstadoTutorial();

/** Registra el tutorial de un componente mientras está montado. */
export function usarTutorial(definicion: DefinicionTutorial) {
  onMount(() => tutorial.registrar(definicion));
}

// --- Ayudas para escribir pasos ---

/** Selector del bloque de un campo de formulario (etiqueta + control + mensaje) por el id del control. */
export const campo = (id: string) => `[data-campo="${id}"]`;

/** Selector de un elemento marcado con `data-tutorial`. */
export const marca = (nombre: string) => `[data-tutorial="${nombre}"]`;

export const esperar = (ms: number) => new Promise<void>((resolver) => setTimeout(resolver, ms));

/** Elemento visible que cumple el selector, esperando hasta `ms` a que aparezca. */
export async function esperarElemento(selector: string, ms = 1500): Promise<HTMLElement | null> {
  const limite = performance.now() + ms;
  for (;;) {
    const elemento = [...document.querySelectorAll<HTMLElement>(selector)].find(esVisible);
    if (elemento || performance.now() > limite) return elemento ?? null;
    await esperar(50);
  }
}

function esVisible(elemento: HTMLElement) {
  const caja = elemento.getBoundingClientRect();
  return caja.width > 0 && caja.height > 0;
}

// --- Fichas que se abren en el panel lateral (PanelEditor) ---

/** Selector del panel de edición abierto. */
export const EDITOR = '[role="dialog"][aria-labelledby="editor-titulo"]';

export const editorAbierto = () => document.querySelector(EDITOR) !== null;

/** Abre una ficha nueva pulsando el botón «Nuevo» del fichero, si no hay ya una abierta. */
export async function abrirEditorNuevo() {
  if (editorAbierto()) return;
  document.querySelector<HTMLButtonElement>(marca("nuevo"))?.click();
  await esperarElemento(EDITOR);
}

/** Cierra la ficha abierta con su botón Cancelar (sin guardar) y espera a que salga. */
export async function cerrarEditor() {
  document.querySelector<HTMLButtonElement>(`${EDITOR} footer button[type="button"]`)?.click();
  for (let i = 0; i < 20 && editorAbierto(); i++) await esperar(25);
}

// --- Acciones para preparar pasos (pantallas sin Fichero: documentos, mostrador…) ---
// Pensadas para `antes` y `alSalir`: no hacen nada si el elemento no está, así que se pueden
// repetir al volver atrás.

/** Espera hasta `ms` a que se cumpla la condición; devuelve si se ha cumplido. */
export async function esperarQue(condicion: () => boolean, ms = 1500): Promise<boolean> {
  const limite = performance.now() + ms;
  while (!condicion()) {
    if (performance.now() > limite) return false;
    await esperar(25);
  }
  return true;
}

/** Pulsa el primer elemento visible y habilitado que cumple el selector; devuelve si lo ha pulsado. */
export function pulsar(selector: string): boolean {
  const elemento = [...document.querySelectorAll<HTMLElement>(selector)].find(esVisible);
  if (!elemento || (elemento instanceof HTMLButtonElement && elemento.disabled)) return false;
  elemento.click();
  return true;
}

/**
 * Elige en una lista desplegable propia (`Selector`, por el id de su botón) la primera opción
 * cuya etiqueta cumpla `criterio`. Si ninguna lo cumple, la cierra sin cambiar nada.
 */
export async function elegirOpcion(id: string, criterio: (etiqueta: string) => boolean): Promise<boolean> {
  const boton = document.getElementById(id);
  if (!boton) return false;
  if (boton.getAttribute("aria-expanded") !== "true") boton.click();
  const lista = await esperarElemento(`#${CSS.escape(id)}-opciones`);
  const opciones = [...(lista?.querySelectorAll<HTMLElement>('[role="option"]') ?? [])];
  const opcion = opciones.find((o) => criterio(o.textContent?.trim() ?? ""));
  if (opcion) opcion.click();
  else if (boton.getAttribute("aria-expanded") === "true") boton.click();
  return Boolean(opcion);
}

/** Pone un valor en un campo de texto de golpe, avisando al formulario como si lo tecleara el
 * usuario (para deshacer lo que escribió el tutorial). */
export async function fijarCampo(campo: HTMLInputElement | HTMLTextAreaElement | null, valor: string) {
  if (!campo || campo.value === valor) return;
  campo.focus();
  await esperar(40);
  campo.value = valor;
  campo.dispatchEvent(new Event("input", { bubbles: true }));
  campo.dispatchEvent(new Event("change", { bubbles: true }));
  campo.blur();
}
