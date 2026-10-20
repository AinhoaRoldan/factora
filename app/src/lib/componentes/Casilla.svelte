<script lang="ts">
  import Icono from "./Icono.svelte";

  let {
    id,
    etiqueta,
    descripcion,
    error,
    checked = $bindable(),
    deshabilitado = false,
    oncambio,
  }: {
    id: string;
    etiqueta: string;
    descripcion?: string;
    error?: string;
    checked: boolean;
    deshabilitado?: boolean;
    oncambio?: () => void;
  } = $props();
</script>

<div class={["flex items-start gap-2.5", deshabilitado && "opacity-70"]} data-campo={id}>
  <input
    {id}
    type="checkbox"
    bind:checked
    disabled={deshabilitado}
    onchange={oncambio}
    aria-invalid={error ? "true" : undefined}
    aria-describedby={error || descripcion ? `${id}-mensaje` : undefined}
    class="casilla mt-0.5 shrink-0"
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
