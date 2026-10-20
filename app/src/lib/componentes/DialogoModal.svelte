<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { atraparFoco, enfocables } from "../acciones";
  import Icono from "./Icono.svelte";

  // Ventana de diálogo modal centrada. `Esc` cierra salvo que un control interior ya haya
  // usado la tecla (listas desplegables, calendario…). El foco empieza en el primer campo.
  let {
    id,
    titulo,
    subtitulo,
    ancho = "max-w-md",
    oncerrar,
    onteclado,
    children,
    pie,
  }: {
    id: string;
    titulo: string;
    subtitulo?: string;
    ancho?: string;
    oncerrar: () => void;
    onteclado?: (e: KeyboardEvent) => void;
    children: Snippet;
    pie?: Snippet;
  } = $props();

  let panel: HTMLDivElement;

  onMount(() => {
    const campos = enfocables(panel).filter((e) => !e.closest("header"));
    (campos.find((e) => e.matches("input, textarea, [role=combobox]")) ?? campos[0])?.focus();
  });

  function teclado(e: KeyboardEvent) {
    onteclado?.(e);
    if (e.defaultPrevented) return;
    if (e.key === "Escape") {
      e.preventDefault();
      oncerrar();
    }
  }
</script>

<div class="fixed inset-0 z-40 grid place-items-center bg-velo p-4" transition:fade={{ duration: 120 }}>
  <div
    bind:this={panel}
    role="dialog"
    aria-modal="true"
    aria-labelledby="{id}-titulo"
    tabindex="-1"
    onkeydown={teclado}
    use:atraparFoco
    transition:scale={{ duration: 120, start: 0.97 }}
    class={["flex max-h-[90vh] w-full flex-col rounded-lg border border-borde bg-superficie shadow-panel", ancho]}
  >
    <header class="flex h-12 shrink-0 items-center gap-3 border-b border-borde px-5">
      <h2 id="{id}-titulo" class="text-[15px] font-semibold">{titulo}</h2>
      {#if subtitulo}<span class="truncate text-[13px] text-texto-2">{subtitulo}</span>{/if}
      <button
        type="button"
        class="ml-auto grid size-7 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-texto"
        title="Cerrar (Esc)"
        aria-label="Cerrar"
        tabindex="-1"
        onclick={oncerrar}
      >
        <Icono nombre="cerrar" />
      </button>
    </header>
    <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
      {@render children()}
    </div>
    {#if pie}
      <footer class="flex h-14 shrink-0 items-center justify-end gap-2 border-t border-borde px-5">
        {@render pie()}
      </footer>
    {/if}
  </div>
</div>
