<script lang="ts">
  import { tick } from "svelte";

  // Texto libre con una lista de sugerencias (patrón ARIA «combobox con lista»), como las listas
  // de Opciones → Listas de FactuCont: se puede elegir una o escribir otra cosa.
  // Teclado: ↓/Alt+↓ abre, ↑↓ se mueven, Intro o Tab eligen, Esc cierra.
  let {
    id,
    valor = $bindable(),
    sugerencias,
    maxlength,
    invalido = false,
    describedby,
    oncambio,
  }: {
    id: string;
    valor: string;
    sugerencias: string[];
    maxlength?: number;
    invalido?: boolean;
    describedby?: string;
    oncambio?: () => void;
  } = $props();

  let abierto = $state(false);
  let activo = $state(-1);
  let lista = $state<HTMLUListElement>();
  let filtrar = $state(false);

  const visibles = $derived.by(() => {
    const texto = valor.trim().toLocaleLowerCase();
    if (!filtrar || !texto) return sugerencias;
    return sugerencias.filter((s) => s.toLocaleLowerCase().includes(texto));
  });

  async function abrir(conFiltro: boolean) {
    filtrar = conFiltro;
    abierto = true;
    activo = visibles.findIndex((s) => s === valor);
    await tick();
    if (activo >= 0) lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function elegir(indice: number) {
    const s = visibles[indice];
    abierto = false;
    if (s !== undefined && s !== valor) {
      valor = s;
      oncambio?.();
    }
  }

  async function mover(indice: number) {
    if (!visibles.length) return;
    activo = (indice + visibles.length) % visibles.length;
    await tick();
    lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function teclado(e: KeyboardEvent) {
    if (!abierto) {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        abrir(false);
      }
      return;
    }
    switch (e.key) {
      case "ArrowDown":
        e.preventDefault();
        mover(activo + 1);
        break;
      case "ArrowUp":
        e.preventDefault();
        mover(activo - 1);
        break;
      case "Enter":
        if (activo >= 0) {
          e.preventDefault();
          e.stopPropagation();
          elegir(activo);
        } else abierto = false;
        break;
      case "Tab":
        if (activo >= 0) elegir(activo);
        else abierto = false;
        break;
      case "Escape":
        e.preventDefault();
        e.stopPropagation();
        abierto = false;
        break;
    }
  }
</script>

<div class="relative">
  <input
    {id}
    class="entrada"
    autocomplete="off"
    role="combobox"
    aria-autocomplete="list"
    aria-expanded={abierto}
    aria-controls="{id}-sugerencias"
    aria-activedescendant={abierto && activo >= 0 ? `${id}-sugerencia-${activo}` : undefined}
    aria-invalid={invalido ? "true" : undefined}
    aria-describedby={describedby}
    {maxlength}
    bind:value={valor}
    oninput={() => {
      oncambio?.();
      abrir(true);
    }}
    onkeydown={teclado}
    onblur={() => (abierto = false)}
  />
  {#if abierto && visibles.length}
    <ul
      bind:this={lista}
      id="{id}-sugerencias"
      role="listbox"
      tabindex="-1"
      class="absolute inset-x-0 top-full z-30 mt-1 max-h-56 overflow-y-auto rounded-md border border-borde bg-superficie p-1 shadow-panel"
    >
      {#each visibles as s, i (s)}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id="{id}-sugerencia-{i}"
          role="option"
          aria-selected={i === activo}
          class={["flex h-7 items-center rounded px-2 text-[13px]", i === activo && "bg-acento-suave"]}
          onpointermove={() => (activo = i)}
          onpointerdown={(e) => e.preventDefault()}
          onclick={() => elegir(i)}
        >
          {s}
        </li>
      {/each}
    </ul>
  {/if}
</div>
