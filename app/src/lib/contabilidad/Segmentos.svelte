<script lang="ts" generics="T extends string">
  // Grupo de botones excluyentes (control segmentado), con ← → para cambiar.
  type Opcion = { valor: T; etiqueta: string; titulo?: string };

  let {
    id,
    etiqueta,
    opciones,
    valor = $bindable(),
  }: { id: string; etiqueta: string; opciones: Opcion[]; valor: T } = $props();

  let grupo: HTMLDivElement;

  function teclado(e: KeyboardEvent) {
    const actual = opciones.findIndex((o) => o.valor === valor);
    const paso = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!paso) return;
    e.preventDefault();
    const siguiente = opciones[(actual + paso + opciones.length) % opciones.length];
    valor = siguiente.valor;
    (grupo.querySelector(`[data-valor="${siguiente.valor}"]`) as HTMLElement | null)?.focus();
  }
</script>

<div
  bind:this={grupo}
  {id}
  role="radiogroup"
  aria-label={etiqueta}
  tabindex="-1"
  class="flex rounded-md border border-borde bg-fondo p-0.5"
  onkeydown={teclado}
>
  {#each opciones as opcion (opcion.valor)}
    <button
      type="button"
      role="radio"
      aria-checked={opcion.valor === valor}
      tabindex={opcion.valor === valor ? 0 : -1}
      data-valor={opcion.valor}
      title={opcion.titulo}
      onclick={() => (valor = opcion.valor)}
      class={[
        "h-7 rounded px-3 text-[13px] font-medium whitespace-nowrap",
        opcion.valor === valor ? "bg-superficie text-texto shadow-sm ring-1 ring-borde" : "text-texto-2 hover:text-texto",
      ]}
    >
      {opcion.etiqueta}
    </button>
  {/each}
</div>
