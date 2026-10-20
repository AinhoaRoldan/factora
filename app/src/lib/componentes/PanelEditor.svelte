<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { atraparFoco, enfocables } from "../acciones";
  import Icono from "./Icono.svelte";

  // Panel lateral de edición de una ficha (cliente, artículo…): cabecera, formulario desplazable y
  // pie con Cancelar/Guardar. Teclado como en FactuCont: Intro pasa al campo siguiente,
  // Ctrl+Intro guarda y Esc cancela.

  let {
    titulo,
    subtitulo,
    errorGeneral = null,
    cargando = false,
    guardando = false,
    ancho = 600,
    formulario = $bindable(),
    onguardar,
    oncerrar,
    children,
  }: {
    titulo: string;
    subtitulo?: string;
    errorGeneral?: string | null;
    cargando?: boolean;
    guardando?: boolean;
    ancho?: number;
    formulario?: HTMLFormElement;
    onguardar: () => void;
    oncerrar: () => void;
    children: Snippet;
  } = $props();

  function esCampoDeDatos(elemento: Element) {
    return ["INPUT", "TEXTAREA"].includes(elemento.tagName) || elemento.getAttribute("role") === "combobox";
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if (e.key === "Escape") {
      e.preventDefault();
      oncerrar();
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      // El campo con el foco confirma su valor antes de guardar.
      (document.activeElement as HTMLElement | null)?.blur();
      onguardar();
    } else if (e.key === "Enter" && !e.shiftKey && !e.altKey && e.target instanceof HTMLElement && formulario) {
      if (!esCampoDeDatos(e.target) || e.target.tagName === "TEXTAREA") return;
      e.preventDefault();
      const campos = enfocables(formulario).filter((c) => esCampoDeDatos(c) && !c.hasAttribute("readonly"));
      campos[campos.indexOf(e.target) + 1]?.focus();
    }
  }
</script>

<div class="fixed inset-0 z-30 bg-velo" transition:fade={{ duration: 150 }} aria-hidden="true" onclick={oncerrar}></div>

<div
  role="dialog"
  aria-modal="true"
  aria-labelledby="editor-titulo"
  tabindex="-1"
  onkeydown={teclado}
  use:atraparFoco
  transition:fly={{ x: 48, duration: 180 }}
  style="width: min({ancho}px, 100%)"
  class="fixed inset-y-0 right-0 z-30 flex flex-col border-l border-borde bg-superficie shadow-panel"
>
  <header class="flex h-14 shrink-0 items-center gap-3 border-b border-borde px-5">
    <h2 id="editor-titulo" class="text-[15px] font-semibold">{titulo}</h2>
    {#if subtitulo}
      <span class="tabular-nums text-[13px] text-texto-2">{subtitulo}</span>
    {/if}
    <button
      type="button"
      class="ml-auto grid size-8 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-texto"
      title="Cerrar (Esc)"
      aria-label="Cerrar"
      onclick={oncerrar}
    >
      <Icono nombre="cerrar" />
    </button>
  </header>

  <form
    bind:this={formulario}
    class="flex min-h-0 flex-1 flex-col"
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      onguardar();
    }}
  >
    <div class="flex-1 overflow-y-auto px-5 py-4" aria-busy={cargando}>
      {#if errorGeneral}
        <div
          role="alert"
          class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro"
        >
          <Icono nombre="alerta" clase="mt-px" />
          <span>{errorGeneral}</span>
        </div>
      {/if}
      {@render children()}
    </div>

    <footer class="flex h-14 shrink-0 items-center justify-end gap-2 border-t border-borde px-5">
      <button type="button" class="boton boton-secundario" onclick={oncerrar}>
        Cancelar <kbd>Esc</kbd>
      </button>
      <button type="submit" class="boton boton-primario" disabled={guardando || cargando}>
        {guardando ? "Guardando…" : "Guardar"}
        <kbd>Ctrl+Intro</kbd>
      </button>
    </footer>
  </form>
</div>

<style>
  form :global(.seccion + .seccion) {
    margin-top: 1.25rem;
    padding-top: 1rem;
    border-top: 1px solid var(--borde);
  }
  form :global(legend) {
    float: left;
    width: 100%;
    margin-bottom: 0.75rem;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--texto-secundario);
  }
  form :global(legend + *) {
    clear: both;
  }
  .boton-primario kbd {
    background: transparent;
    border-color: color-mix(in srgb, var(--sobre-acento) 45%, transparent);
    color: inherit;
  }
</style>
