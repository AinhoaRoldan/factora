<script lang="ts">
  import type { Snippet } from "svelte";

  // Bloque de un modelo con su título y, opcionalmente, cabeceras de columnas de importes.
  let {
    titulo,
    columnas,
    clase = "",
    children,
  }: { titulo: string; columnas?: [string, string]; clase?: string; children: Snippet } = $props();
</script>

<section class={["overflow-hidden rounded-lg border border-borde bg-superficie", clase]} aria-label={titulo}>
  <header class="cabecera grid items-center gap-3 border-b border-borde px-4 py-2">
    <h3 class="col-span-2 text-[11px] font-semibold tracking-wide text-texto-2 uppercase">{titulo}</h3>
    {#if columnas}
      <span class="text-right text-[11px] text-texto-2">{columnas[0]}</span>
      <span class="text-right text-[11px] text-texto-2">{columnas[1]}</span>
    {/if}
  </header>
  <div class="py-1">
    {@render children()}
  </div>
</section>

<style>
  .cabecera {
    grid-template-columns: 2.75rem minmax(0, 1fr) 7.5rem 7.5rem;
  }
</style>
