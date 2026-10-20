<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { atraparFoco, enfocables } from "../acciones";
  import Icono from "./Icono.svelte";

  // Diálogo modal centrado (operaciones del menú Editar, formas de pago…). Esc cierra; el foco
  // empieza en el primer control y no sale del diálogo.

  let {
    titulo,
    descripcion,
    ancho = 520,
    error = null,
    oncerrar,
    children,
    pie,
  }: {
    titulo: string;
    descripcion?: string;
    ancho?: number;
    error?: string | null;
    oncerrar: () => void;
    children: Snippet;
    /** Botones del pie. */
    pie: Snippet;
  } = $props();

  let caja: HTMLDivElement;

  onMount(() => {
    const primero = enfocables(caja).find((e) => !e.closest("header"));
    primero?.focus();
  });

  function teclado(e: KeyboardEvent) {
    if (e.key === "Escape" && !e.defaultPrevented) {
      e.preventDefault();
      oncerrar();
    }
  }
</script>

<div class="fixed inset-0 z-40 grid place-items-center bg-velo p-4" transition:fade={{ duration: 120 }}>
  <div
    bind:this={caja}
    role="dialog"
    aria-modal="true"
    aria-labelledby="dialogo-titulo"
    aria-describedby={descripcion ? "dialogo-descripcion" : undefined}
    tabindex="-1"
    onkeydown={teclado}
    use:atraparFoco
    transition:scale={{ duration: 120, start: 0.97 }}
    style="width: min({ancho}px, 100%)"
    class="flex max-h-[90vh] flex-col rounded-lg border border-borde bg-superficie shadow-panel"
  >
    <header class="flex shrink-0 items-start gap-3 border-b border-borde px-5 py-3.5">
      <div class="min-w-0">
        <h2 id="dialogo-titulo" class="text-[15px] font-semibold">{titulo}</h2>
        {#if descripcion}
          <p id="dialogo-descripcion" class="mt-0.5 text-[12px] text-texto-2">{descripcion}</p>
        {/if}
      </div>
      <button
        type="button"
        class="ml-auto grid size-7 shrink-0 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-texto"
        title="Cerrar (Esc)"
        aria-label="Cerrar"
        onclick={oncerrar}
      >
        <Icono nombre="cerrar" />
      </button>
    </header>
    <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
      {#if error}
        <div role="alert" class="mb-3 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
          <Icono nombre="alerta" clase="mt-px" />
          <span>{error}</span>
        </div>
      {/if}
      {@render children()}
    </div>
    <footer class="flex shrink-0 items-center justify-end gap-2 border-t border-borde px-5 py-3">
      {@render pie()}
    </footer>
  </div>
</div>
