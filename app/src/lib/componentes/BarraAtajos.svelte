<script lang="ts">
  export interface Atajo {
    teclas: string[];
    accion: string;
  }

  import { tutorial } from "../tutorial/tutorial.svelte";

  let { atajos }: { atajos: Atajo[] } = $props();
</script>

<footer
  aria-label="Atajos de teclado"
  data-tutorial="atajos"
  class="flex h-8 shrink-0 items-center gap-4 overflow-hidden border-t border-borde bg-superficie px-4 text-[12px] text-texto-2"
>
  {#each atajos as atajo (atajo.accion)}
    <span class="flex items-center gap-1 whitespace-nowrap">
      {#each atajo.teclas as tecla, i (tecla)}
        {#if i > 0}<span aria-hidden="true">/</span>{/if}
        <kbd>{tecla}</kbd>
      {/each}
      <span class="ml-0.5">{atajo.accion}</span>
    </span>
  {/each}
  {#if tutorial.disponible}
    <button type="button" class="ml-auto flex items-center gap-1 whitespace-nowrap hover:text-acento" onclick={() => tutorial.abrir()} data-tutorial="ayuda-f1">
      <kbd>F1</kbd>
      <span class="ml-0.5">Tutorial</span>
    </button>
  {/if}
</footer>
