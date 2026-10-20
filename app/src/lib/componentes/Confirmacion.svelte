<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { atraparFoco } from "../acciones";
  import Icono from "./Icono.svelte";

  let {
    titulo,
    mensaje,
    textoConfirmar,
    ocupado = false,
    error = null,
    onconfirmar,
    oncancelar,
  }: {
    titulo: string;
    mensaje: string;
    textoConfirmar: string;
    ocupado?: boolean;
    error?: string | null;
    onconfirmar: () => void;
    oncancelar: () => void;
  } = $props();

  let cancelar: HTMLButtonElement;

  // Por seguridad el foco empieza en «Cancelar».
  onMount(() => cancelar.focus());

  function teclado(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      oncancelar();
    }
  }
</script>

<div class="fixed inset-0 z-40 grid place-items-center bg-velo p-4" transition:fade={{ duration: 120 }}>
  <div
    role="alertdialog"
    aria-modal="true"
    aria-labelledby="confirmacion-titulo"
    aria-describedby="confirmacion-mensaje"
    tabindex="-1"
    onkeydown={teclado}
    use:atraparFoco
    transition:scale={{ duration: 120, start: 0.96 }}
    class="w-full max-w-sm rounded-lg border border-borde bg-superficie p-5 shadow-panel"
  >
    <div class="flex gap-3">
      <div class="grid size-9 shrink-0 place-items-center rounded-full bg-peligro-suave text-peligro">
        <Icono nombre="borrar" tamano={18} />
      </div>
      <div class="min-w-0">
        <h2 id="confirmacion-titulo" class="text-[15px] font-semibold">{titulo}</h2>
        <p id="confirmacion-mensaje" class="mt-1 text-[13px] text-texto-2">{mensaje}</p>
        {#if error}
          <p role="alert" class="mt-2 text-[13px] text-peligro">{error}</p>
        {/if}
      </div>
    </div>
    <div class="mt-5 flex justify-end gap-2">
      <button type="button" class="boton boton-secundario" bind:this={cancelar} onclick={oncancelar}>
        Cancelar <kbd>Esc</kbd>
      </button>
      <button type="button" class="boton boton-peligro" disabled={ocupado} onclick={onconfirmar}>
        {textoConfirmar}
      </button>
    </div>
  </div>
</div>

<style>
  /* El diálogo se maneja con teclado: el botón enfocado siempre se marca. */
  button:focus {
    outline: 2px solid var(--acento);
    outline-offset: 2px;
  }
</style>
