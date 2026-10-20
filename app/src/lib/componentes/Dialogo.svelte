<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { atraparFoco, enfocables } from "../acciones";
  import Icono from "./Icono.svelte";

  // Ventana de diálogo modal genérica: título, contenido y pie con los botones.
  // Esc cancela, Ctrl+Intro acepta (si hay `onaceptar`), el foco no sale del diálogo y empieza
  // en el primer campo (o en `enfocar`, un selector CSS).

  let {
    titulo,
    descripcion,
    ancho = "max-w-lg",
    enfocar,
    oncerrar,
    onaceptar,
    children,
    pie,
  }: {
    titulo: string;
    descripcion?: string;
    ancho?: string;
    enfocar?: string;
    oncerrar: () => void;
    onaceptar?: () => void;
    children: Snippet;
    pie?: Snippet;
  } = $props();

  let caja: HTMLDivElement;
  const idTitulo = `dialogo-${Math.random().toString(36).slice(2, 8)}`;

  onMount(async () => {
    await tick();
    const destino = enfocar ? caja.querySelector<HTMLElement>(enfocar) : null;
    (destino ?? enfocables(caja).find((e) => e.closest("[data-contenido]")) ?? caja).focus();
  });

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      oncerrar();
    } else if (e.key === "Enter" && e.ctrlKey && onaceptar) {
      e.preventDefault();
      e.stopPropagation();
      onaceptar();
    }
  }
</script>

<div class="fixed inset-0 z-40 grid place-items-center bg-velo p-4" transition:fade={{ duration: 120 }}>
  <div
    bind:this={caja}
    role="dialog"
    aria-modal="true"
    aria-labelledby={idTitulo}
    tabindex="-1"
    onkeydown={teclado}
    use:atraparFoco
    transition:scale={{ duration: 120, start: 0.97 }}
    class={["flex max-h-[calc(100vh-2rem)] w-full flex-col rounded-lg border border-borde bg-superficie shadow-panel outline-none", ancho]}
  >
    <header class="flex shrink-0 items-start gap-3 border-b border-borde px-5 py-3.5">
      <div class="min-w-0">
        <h2 id={idTitulo} class="text-[15px] font-semibold">{titulo}</h2>
        {#if descripcion}<p class="mt-0.5 text-[13px] text-texto-2">{descripcion}</p>{/if}
      </div>
      <button
        type="button"
        class="ml-auto grid size-8 shrink-0 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-texto"
        title="Cerrar (Esc)"
        aria-label="Cerrar"
        onclick={oncerrar}
      >
        <Icono nombre="cerrar" />
      </button>
    </header>
    <div data-contenido class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
      {@render children()}
    </div>
    {#if pie}
      <footer class="flex shrink-0 items-center justify-end gap-2 border-t border-borde px-5 py-3">
        {@render pie()}
      </footer>
    {/if}
  </div>
</div>
