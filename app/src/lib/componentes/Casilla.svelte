<script lang="ts">
  import Icono from "./Icono.svelte";

  let {
    id,
    etiqueta,
    descripcion,
    error,
    checked = $bindable(),
    oncambio,
  }: {
    id: string;
    etiqueta: string;
    descripcion?: string;
    error?: string;
    checked: boolean;
    oncambio?: () => void;
  } = $props();
</script>

<div class="flex items-start gap-2.5">
  <input
    {id}
    type="checkbox"
    bind:checked
    onchange={oncambio}
    aria-invalid={error ? "true" : undefined}
    aria-describedby={error || descripcion ? `${id}-mensaje` : undefined}
    class="mt-0.5 size-4 shrink-0 accent-acento"
  />
  <div class="min-w-0">
    <label for={id} class="text-[13px] font-medium">{etiqueta}</label>
    {#if error}
      <p id="{id}-mensaje" class="flex items-start gap-1 text-[12px] leading-4 text-peligro">
        <Icono nombre="alerta" tamano={13} clase="mt-px" />
        {error}
      </p>
    {:else if descripcion}
      <p id="{id}-mensaje" class="text-[12px] leading-4 text-texto-2">{descripcion}</p>
    {/if}
  </div>
</div>
