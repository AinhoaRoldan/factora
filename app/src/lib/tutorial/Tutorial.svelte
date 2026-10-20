<script lang="ts">
  import { tick, untrack } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { prefersReducedMotion, Tween } from "svelte/motion";
  import { fade } from "svelte/transition";
  import Icono from "../componentes/Icono.svelte";
  import { esperar, esperarElemento, tutorial, type Paso } from "./tutorial.svelte";

  // Capa del tutorial: oscurece la ventana dejando un hueco sobre el elemento del paso, una burbuja
  // con la explicación y un puntero que hace clic y escribe ejemplos. Mientras está abierto, la
  // aplicación no recibe teclas ni clics: → / Intro avanzan, ← retrocede y Esc sale.

  const MARGEN = 6;
  const SEPARACION = 14;
  const BORDE_VENTANA = 12;

  type Caja = { x: number; y: number; ancho: number; alto: number };

  const definicion = $derived(tutorial.activo);
  const pasos = $derived(definicion?.pasos ?? []);

  let indice = $state(0);
  let elemento = $state<HTMLElement | null>(null);
  let ocupado = $state(false);
  let anchoBurbuja = $state(0);
  let altoBurbuja = $state(0);
  let anchoVentana = $state(window.innerWidth);
  let altoVentana = $state(window.innerHeight);
  let cursorVisible = $state(false);
  let pulsando = $state(false);
  /** El usuario ha pulsado → mientras el puntero escribía: se termina de golpe. */
  let prisa = false;
  let ultimaCaja: Caja | null = null;

  const duracion = (ms: number) => (prefersReducedMotion.current ? 0 : ms);
  const hueco = new Tween<Caja | null>(null, { duration: 350, easing: cubicInOut, interpolate: interpolarCaja });
  const cursor = new Tween({ x: 0, y: 0 }, { duration: 550, easing: cubicInOut });

  const paso = $derived<Paso | undefined>(pasos[indice]);
  const ultimo = $derived(indice === pasos.length - 1);
  // Sin elemento, el hueco se encoge hasta un punto en el centro y la burbuja sale centrada.
  const burbuja = $derived(colocar(elemento ? hueco.current : null, anchoBurbuja, altoBurbuja, anchoVentana, altoVentana));
  const resaltado = $derived(hueco.current && hueco.current.ancho > 2 ? hueco.current : null);

  // Al abrir un tutorial se empieza por el primer paso; el puntero sale desde el centro de abajo.
  $effect(() => {
    if (!definicion) return;
    untrack(() => {
      indice = 0;
      elemento = null;
      cursorVisible = false;
      hueco.set(centro(), { duration: 0 });
      cursor.set({ x: anchoVentana / 2, y: altoVentana - 80 }, { duration: 0 });
      mostrar(0, 1);
    });
  });

  // El hueco sigue al elemento si se mueve o cambia de tamaño (paneles que se deslizan, scroll…).
  $effect(() => {
    if (!definicion) return;
    let fotograma = requestAnimationFrame(function seguir() {
      if (!ocupado && elemento) {
        const caja = medir(elemento);
        if (!ultimaCaja || distinta(caja, ultimaCaja)) {
          ultimaCaja = caja;
          hueco.set(caja, { duration: 0 });
        }
      }
      fotograma = requestAnimationFrame(seguir);
    });
    return () => cancelAnimationFrame(fotograma);
  });

  function centro(): Caja {
    return { x: anchoVentana / 2, y: altoVentana / 2, ancho: 0, alto: 0 };
  }

  function interpolarCaja(a: Caja | null, b: Caja | null) {
    if (!a || !b) return () => b;
    return (t: number) => ({
      x: a.x + (b.x - a.x) * t,
      y: a.y + (b.y - a.y) * t,
      ancho: a.ancho + (b.ancho - a.ancho) * t,
      alto: a.alto + (b.alto - a.alto) * t,
    });
  }

  function medir(el: HTMLElement): Caja {
    const r = el.getBoundingClientRect();
    return { x: r.left - MARGEN, y: r.top - MARGEN, ancho: r.width + MARGEN * 2, alto: r.height + MARGEN * 2 };
  }

  function distinta(a: Caja, b: Caja) {
    return Math.abs(a.x - b.x) > 0.5 || Math.abs(a.y - b.y) > 0.5 || Math.abs(a.ancho - b.ancho) > 0.5 || Math.abs(a.alto - b.alto) > 0.5;
  }

  /** Posición de la burbuja junto al hueco: a la derecha, debajo, a la izquierda o encima, donde quepa. */
  function colocar(caja: Caja | null, ancho: number, alto: number, vw: number, vh: number) {
    const limitar = (x: number, y: number) => ({
      x: Math.max(BORDE_VENTANA, Math.min(x, vw - ancho - BORDE_VENTANA)),
      y: Math.max(BORDE_VENTANA, Math.min(y, vh - alto - BORDE_VENTANA)),
    });
    if (!caja) return limitar((vw - ancho) / 2, (vh - alto) / 2);
    const centroX = caja.x + caja.ancho / 2 - ancho / 2;
    const centroY = caja.y + caja.alto / 2 - alto / 2;
    const opciones = [
      { cabe: caja.x + caja.ancho + SEPARACION + ancho < vw - BORDE_VENTANA, x: caja.x + caja.ancho + SEPARACION, y: centroY },
      { cabe: caja.y + caja.alto + SEPARACION + alto < vh - BORDE_VENTANA, x: centroX, y: caja.y + caja.alto + SEPARACION },
      { cabe: caja.x - SEPARACION - ancho > BORDE_VENTANA, x: caja.x - SEPARACION - ancho, y: centroY },
      { cabe: caja.y - SEPARACION - alto > BORDE_VENTANA, x: centroX, y: caja.y - SEPARACION - alto },
    ];
    // Los elementos anchos (listas, barras) se explican mejor por debajo o por encima.
    if (caja.ancho > vw * 0.45) opciones.push(opciones.shift()!);
    const elegida = opciones.find((o) => o.cabe);
    return elegida ? limitar(elegida.x, elegida.y) : limitar(vw - ancho - BORDE_VENTANA, vh - alto - BORDE_VENTANA);
  }

  /** Prepara y muestra el paso `i`; si su elemento no aparece, salta al siguiente en `direccion`. */
  async function mostrar(i: number, direccion: 1 | -1) {
    ocupado = true;
    prisa = false;
    try {
      const actual = pasos[i];
      await actual.antes?.();
      await tick();
      const el = actual.elemento ? await esperarElemento(actual.elemento) : null;
      if (actual.elemento && !el) {
        const otro = i + direccion;
        if (otro >= 0 && otro < pasos.length) return await mostrar(otro, direccion);
      }
      indice = i;
      elemento = el;
      if (el) {
        el.scrollIntoView({ block: "nearest", inline: "nearest", behavior: prefersReducedMotion.current ? "auto" : "smooth" });
        await esperar(duracion(220));
        ultimaCaja = medir(el);
      } else {
        ultimaCaja = centro();
      }
      await hueco.set(ultimaCaja, { duration: duracion(350) });
      if (el && actual.escribir) await escribir(el, actual.escribir);
    } finally {
      ocupado = false;
    }
  }

  async function moverCursor(el: HTMLElement) {
    const r = el.getBoundingClientRect();
    cursorVisible = true;
    await cursor.set({ x: r.left + Math.min(r.width / 2, 48), y: r.top + r.height / 2 }, { duration: duracion(550) });
  }

  async function pulsar() {
    pulsando = true;
    await esperar(duracion(260));
    pulsando = false;
  }

  /** Escribe `texto` en el campo letra a letra, avisando al formulario como si tecleara el usuario. */
  async function escribir(el: HTMLElement, texto: string) {
    const campo = el.matches("input, textarea") ? el : el.querySelector<HTMLInputElement | HTMLTextAreaElement>("input, textarea");
    if (!(campo instanceof HTMLInputElement || campo instanceof HTMLTextAreaElement) || campo.value === texto) return;
    if (!prisa) {
      await moverCursor(campo);
      await pulsar();
    }
    campo.focus();
    // Algunos campos (importes) reescriben su texto al recibir el foco: se espera a que lo hagan.
    await esperar(40);
    campo.value = "";
    campo.dispatchEvent(new Event("input", { bubbles: true }));
    for (const letra of texto) {
      campo.value = prisa ? texto : campo.value + letra;
      campo.dispatchEvent(new Event("input", { bubbles: true }));
      if (prisa) break;
      await esperar(duracion(38));
    }
    campo.dispatchEvent(new Event("change", { bubbles: true }));
    // Al salir del campo se confirma el valor (los importes recalculan lo que dependa de ellos).
    campo.blur();
    setTimeout(() => (cursorVisible = false), 500);
  }

  async function siguiente() {
    if (ocupado) prisa = true;
    if (ocupado || !paso) return;
    if (paso.clic && elemento) {
      ocupado = true;
      await moverCursor(elemento);
      await pulsar();
      elemento.click();
      await esperar(duracion(350));
      cursorVisible = false;
      ocupado = false;
    }
    if (ultimo) await tutorial.cerrar();
    else await mostrar(indice + 1, 1);
  }

  async function anterior() {
    if (ocupado || indice === 0) return;
    cursorVisible = false;
    await mostrar(indice - 1, -1);
  }

  function teclado(e: KeyboardEvent) {
    if (!definicion) return;
    // Ninguna tecla llega a la aplicación mientras dura el tutorial.
    e.preventDefault();
    e.stopImmediatePropagation();
    if (e.key === "Escape" || e.key === "F1") tutorial.cerrar();
    else if (e.key === "ArrowRight" || e.key === "Enter" || e.key === " ") siguiente();
    else if (e.key === "ArrowLeft") anterior();
  }
</script>

<svelte:window onkeydowncapture={teclado} bind:innerWidth={anchoVentana} bind:innerHeight={altoVentana} />

{#if definicion && paso}
  <div class="fixed inset-0 z-50 select-none" transition:fade={{ duration: duracion(150) }} role="presentation">
    {#if hueco.current}
      {@const h = hueco.current}
      <!-- Velo en cuatro piezas alrededor del hueco (las máscaras y sombras enormes no se pintan
           en todos los WebKit). -->
      <div class="velo" aria-hidden="true" style:left="0" style:top="0" style:right="0" style:height="{Math.max(0, h.y)}px"></div>
      <div class="velo" aria-hidden="true" style:left="0" style:right="0" style:bottom="0" style:top="{h.y + h.alto}px"></div>
      <div class="velo" aria-hidden="true" style:left="0" style:top="{h.y}px" style:height="{h.alto}px" style:width="{Math.max(0, h.x)}px"></div>
      <div class="velo" aria-hidden="true" style:right="0" style:top="{h.y}px" style:height="{h.alto}px" style:left="{h.x + h.ancho}px"></div>
    {/if}
    {#if resaltado}
      <div
        class="anillo"
        aria-hidden="true"
        style:left="{resaltado.x}px"
        style:top="{resaltado.y}px"
        style:width="{resaltado.ancho}px"
        style:height="{resaltado.alto}px"
      ></div>
    {/if}

    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="tutorial-titulo"
      aria-describedby="tutorial-texto"
      bind:clientWidth={anchoBurbuja}
      bind:clientHeight={altoBurbuja}
      class="burbuja"
      style:left="{burbuja.x}px"
      style:top="{burbuja.y}px"
    >
      <div class="flex items-center gap-2 text-[11px] font-semibold tracking-wide text-acento uppercase">
        <Icono nombre="ayuda" tamano={14} />
        {definicion.titulo}
        <span class="ml-auto font-medium text-texto-2 normal-case tabular-nums">{indice + 1} de {pasos.length}</span>
      </div>
      <div class="progreso" aria-hidden="true"><div style:width="{((indice + 1) / pasos.length) * 100}%"></div></div>
      {#key indice}
        <div in:fade={{ duration: duracion(180) }}>
          <h2 id="tutorial-titulo" class="mt-3 text-[15px] font-semibold">{paso.titulo}</h2>
          <p id="tutorial-texto" class="mt-1.5 text-[13px] leading-5 whitespace-pre-line text-texto-2" aria-live="polite">{paso.texto}</p>
        </div>
      {/key}
      <div class="mt-4 flex items-center gap-2">
        <button type="button" class="text-[12px] text-texto-2 hover:text-texto" onclick={() => tutorial.cerrar()}>
          Salir <kbd>Esc</kbd>
        </button>
        <button type="button" class="boton boton-secundario ml-auto" disabled={indice === 0 || ocupado} onclick={anterior}>
          <kbd>←</kbd>
        </button>
        <button type="button" class="boton boton-primario" disabled={ocupado} onclick={siguiente}>
          {ultimo ? "Terminar" : paso.clic ? "Hazlo por mí" : "Siguiente"} <kbd>→</kbd>
        </button>
      </div>
    </div>

    {#if cursorVisible}
      <div class="cursor" aria-hidden="true" style:left="{cursor.current.x}px" style:top="{cursor.current.y}px" transition:fade={{ duration: 120 }}>
        {#if pulsando}<span class="onda"></span>{/if}
        <svg width="22" height="26" viewBox="0 0 22 26">
          <path d="M2 2 L2 21 L7 16.5 L10.5 24 L14 22.5 L10.5 15 L17.5 15 Z" />
        </svg>
      </div>
    {/if}
  </div>
{/if}

<style>
  .velo {
    position: absolute;
    background: rgb(10 14 13 / 0.58);
  }
  .anillo {
    position: absolute;
    border-radius: 6px;
    pointer-events: none;
    box-shadow:
      0 0 0 2px var(--acento),
      0 0 0 6px color-mix(in srgb, var(--acento) 30%, transparent);
    animation: latido 1.6s ease-in-out infinite;
  }
  .burbuja {
    position: absolute;
    width: min(360px, calc(100vw - 24px));
    padding: 14px 16px;
    border: 1px solid var(--borde);
    border-radius: 12px;
    background: var(--superficie);
    color: var(--texto);
    box-shadow: 0 18px 50px -12px rgb(0 0 0 / 0.45);
    transition:
      left 0.35s cubic-bezier(0.65, 0, 0.35, 1),
      top 0.35s cubic-bezier(0.65, 0, 0.35, 1);
  }
  .progreso {
    height: 3px;
    margin-top: 8px;
    border-radius: 2px;
    background: var(--borde);
    overflow: hidden;
  }
  .progreso div {
    height: 100%;
    background: var(--acento);
    transition: width 0.3s ease;
  }
  .cursor {
    position: absolute;
    pointer-events: none;
    filter: drop-shadow(0 2px 3px rgb(0 0 0 / 0.4));
  }
  .cursor path {
    fill: white;
    stroke: #111;
    stroke-width: 1.5;
    stroke-linejoin: round;
  }
  .onda {
    position: absolute;
    left: -14px;
    top: -14px;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: color-mix(in srgb, var(--acento) 45%, transparent);
    animation: onda 0.26s ease-out forwards;
  }
  @keyframes latido {
    50% {
      box-shadow:
        0 0 0 2px var(--acento),
        0 0 0 10px color-mix(in srgb, var(--acento) 12%, transparent);
    }
  }
  @keyframes onda {
    from {
      transform: scale(0.3);
      opacity: 1;
    }
    to {
      transform: scale(1.4);
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .anillo {
      animation: none;
    }
    .burbuja {
      transition: none;
    }
  }
</style>
