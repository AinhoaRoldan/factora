<script lang="ts">
  import type { Snippet } from "svelte";
  import Icono from "./Icono.svelte";

  // Etiqueta y mensaje de un campo. El control (con id `id`) va como hijo y debe usar
  // `aria-describedby` = `${id}-mensaje` cuando haya error o ayuda.
  let {
    id,
    etiqueta,
    error,
    ayuda,
    clase = "",
    children,
  }: { id: string; etiqueta: string; error?: string; ayuda?: string; clase?: string; children: Snippet } = $props();
</script>

<div class={["flex min-w-0 flex-col gap-1", clase]} data-campo={id}>
  <label for={id} class="text-[12px] font-medium text-texto-2">{etiqueta}</label>
  {@render children()}
  {#if error}
    <p id="{id}-mensaje" class="flex items-start gap-1 text-[12px] leading-4 text-peligro">
      <Icono nombre="alerta" tamano={13} clase="mt-px" />
      {error}
    </p>
  {:else if ayuda}
    <p id="{id}-mensaje" class="text-[12px] leading-4 text-texto-2">{ayuda}</p>
  {/if}
</div>
