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

// --- Pulsar pestañas, pasos de asistentes o botones para preparar un paso ---

/** Pulsa el elemento visible que cumple el selector (si lo hay) y deja que la pantalla se
 * actualice. Pensado para lo que se puede pulsar varias veces sin efecto: pestañas, pasos de un
 * asistente o el botón que abre un diálogo. Devuelve si lo encontró. */
export async function pulsar(selector: string, espera = 0): Promise<boolean> {
  const elemento = await esperarElemento(selector, espera);
  elemento?.click();
  await esperar(60);
  return elemento !== null;
}

/** Espera (hasta `ms`) a que no quede ningún elemento que cumpla el selector. */
export async function esperarQueDesaparezca(selector: string, ms = 500) {
  const limite = performance.now() + ms;
  while (document.querySelector(selector) && performance.now() < limite) await esperar(25);
}

// --- Diálogos modales (Dialogo), grupos de opciones (Segmentado) y campos de prueba ---

/** Selector del diálogo modal abierto (configuración, plantillas, QR…). */
export const DIALOGO = '[role="dialog"][aria-labelledby="dialogo-titulo"]';

/** Título del diálogo abierto, o `null` si no hay ninguno. */
export function dialogoAbierto(): string | null {
  const dialogos = document.querySelectorAll(DIALOGO);
  return dialogos.length ? (dialogos[dialogos.length - 1].querySelector("#dialogo-titulo")?.textContent?.trim() ?? "") : null;
}

/** Cierra el diálogo abierto con su botón ✕ (como Cancelar: no guarda) y espera a que salga. */
export async function cerrarDialogo() {
  for (let i = 0; i < 40 && dialogoAbierto() !== null; i++) {
    if (i % 10 === 0) document.querySelector<HTMLButtonElement>(`${DIALOGO} header button[aria-label="Cerrar"]`)?.click();
    await esperar(25);
  }
}

/** Abre el diálogo `titulo` pulsando `boton`, cerrando antes otro diálogo si lo hubiera. */
export async function abrirDialogo(boton: string, titulo: string) {
  if (dialogoAbierto() === titulo) return;
  await cerrarDialogo();
  document.querySelector<HTMLButtonElement>(boton)?.click();
  await esperarElemento(DIALOGO);
}

/** Texto de la opción elegida en el grupo de opciones (Segmentado) que hay dentro de `grupo`. */
export function opcionElegida(grupo: string): string | null {
  return document.querySelector(`${grupo} [role="radio"][aria-checked="true"]`)?.textContent?.trim() ?? null;
}

/** Elige en el grupo de opciones la que tiene ese texto, si no lo está ya. */
export async function elegirOpcion(grupo: string, etiqueta: string) {
  const boton = [...document.querySelectorAll<HTMLButtonElement>(`${grupo} [role="radio"]`)].find((b) => b.textContent?.trim() === etiqueta);
  if (!boton || boton.getAttribute("aria-checked") === "true") return;
  boton.click();
  await esperar(60);
}

/** Recuerda la opción de un grupo al empezar el tutorial para devolverla al salir. */
export function recordarOpcion(grupo: string) {
  let inicial: string | null = null;
  return {
    guardar: () => void (inicial ??= opcionElegida(grupo)),
    restaurar: async () => {
      if (inicial) await elegirOpcion(grupo, inicial);
      inicial = null;
    },
  };
}

/** Vacía un campo de texto en el que escribió el tutorial (avisando al formulario). */
export function vaciarCampo(selector: string) {
  const campo = document.querySelector<HTMLInputElement | HTMLTextAreaElement>(selector);
  if (!campo || campo.value === "") return;
  campo.value = "";
  campo.dispatchEvent(new Event("input", { bubbles: true }));
}

// --- Pestañas y diálogos que abre el tutorial (Contabilidad, Bancos, Recibos, Utilidades) ---
// Pensadas para `antes`: no hacen nada si la pantalla ya está como se pide, así que pueden
// repetirse al ir y volver entre pasos.

/** Pulsa el botón si existe y no está deshabilitado. */
export function pulsarSiHay(selector: string) {
  const boton = document.querySelector<HTMLButtonElement>(selector);
  if (boton && !boton.disabled) boton.click();
}

/** Selecciona una pestaña o una opción (`aria-selected` / `aria-checked`) si no lo está ya. */
export async function elegirPestana(selector: string) {
  const pestana = document.querySelector<HTMLElement>(selector);
  if (!pestana || pestana.getAttribute("aria-selected") === "true" || pestana.getAttribute("aria-checked") === "true") return;
  pestana.click();
  await esperar(80);
}

/** Abre un diálogo pulsando `boton` si `abierto` (un elemento de dentro) no está a la vista. */
export async function abrirCon(boton: string, abierto: string) {
  if (document.querySelector(abierto)) return;
  pulsarSiHay(boton);
  await esperarElemento(abierto);
}

/** Cierra un diálogo pulsando `boton` (su Cancelar, sin guardar) y espera a que `abierto` desaparezca. */
export async function cerrarCon(boton: string, abierto: string) {
  if (!document.querySelector(abierto)) return;
  pulsarSiHay(boton);
  for (let i = 0; i < 20 && document.querySelector(abierto); i++) await esperar(25);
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
export function pulsarYa(selector: string): boolean {
  const elemento = [...document.querySelectorAll<HTMLElement>(selector)].find(esVisible);
  if (!elemento || (elemento instanceof HTMLButtonElement && elemento.disabled)) return false;
  elemento.click();
  return true;
}

/**
 * Elige en una lista desplegable propia (`Selector`, por el id de su botón) la primera opción
 * cuya etiqueta cumpla `criterio`. Si ninguna lo cumple, la cierra sin cambiar nada.
 */
export async function elegirEnSelector(id: string, criterio: (etiqueta: string) => boolean): Promise<boolean> {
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
