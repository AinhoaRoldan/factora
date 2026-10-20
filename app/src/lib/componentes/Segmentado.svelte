<script lang="ts" generics="T extends string | number">
  // Grupo de opciones excluyentes con aspecto de botones unidos (sustituye a los radio nativos).
  // ←→ cambian la opción como en un grupo de radio.

  let {
    etiqueta,
    opciones,
    valor = $bindable(),
    oncambio,
  }: {
    etiqueta: string;
    opciones: { valor: T; etiqueta: string }[];
    valor: T;
    oncambio?: (valor: T) => void;
  } = $props();

  let grupo: HTMLDivElement;

  function elegir(nuevo: T) {
    if (nuevo === valor) return;
    valor = nuevo;
    oncambio?.(nuevo);
  }

  function teclado(e: KeyboardEvent) {
    if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
    e.preventDefault();
    const i = opciones.findIndex((o) => o.valor === valor);
    const j = (i + (e.key === "ArrowRight" ? 1 : -1) + opciones.length) % opciones.length;
    elegir(opciones[j].valor);
    grupo.querySelectorAll<HTMLButtonElement>("button")[j]?.focus();
  }
</script>

<div
  bind:this={grupo}
  role="radiogroup"
  aria-label={etiqueta}
  tabindex="-1"
  class="inline-flex rounded-md border border-borde bg-fondo p-0.5"
  onkeydown={teclado}
>
  {#each opciones as opcion (opcion.valor)}
    <button
      type="button"
      role="radio"
      aria-checked={opcion.valor === valor}
      tabindex={opcion.valor === valor ? 0 : -1}
      class={[
        "h-7 rounded px-3 text-[13px] font-medium",
        opcion.valor === valor ? "bg-superficie text-texto shadow-sm ring-1 ring-borde" : "text-texto-2 hover:text-texto",
      ]}
      onclick={() => elegir(opcion.valor)}
    >
      {opcion.etiqueta}
    </button>
  {/each}
</div>
