<script lang="ts">
  import { tick } from "svelte";
  import * as api from "../api";
  import type { Articulo } from "../tipos";

  // Campo con búsqueda de artículos (combobox): escribir filtra por código o descripción; ↑↓
  // recorren la lista, Intro o clic eligen, Esc la cierra. El valor es el código del artículo.

  let {
    id,
    codigo = $bindable(),
    invalido = false,
    describedby,
  }: {
    id: string;
    codigo: string;
    invalido?: boolean;
    describedby?: string;
  } = $props();

  let resultados = $state<Articulo[]>([]);
  let abierto = $state(false);
  let activo = $state(0);
  let descripcion = $state("");
  let peticion = 0;
  let temporizador: ReturnType<typeof setTimeout> | undefined;
  let lista = $state<HTMLUListElement>();
  let entrada: HTMLInputElement;
  let posicion = $state({ x: 0, y: 0, ancho: 0 });

  const idLista = $derived(`${id}-resultados`);

  function buscar() {
    clearTimeout(temporizador);
    temporizador = setTimeout(async () => {
      const numero = ++peticion;
      try {
        const encontrados = await api.articulos.listar({ texto: codigo.trim(), familia: null, proveedor_id: null, bajo_minimos: false });
        if (numero !== peticion) return;
        resultados = encontrados.slice(0, 8);
        activo = 0;
        const r = entrada.getBoundingClientRect();
        posicion = { x: r.left, y: r.bottom + 4, ancho: Math.max(r.width, 380) };
        abierto = resultados.length > 0;
      } catch {
        abierto = false;
      }
    }, 150);
  }

  function elegir(i: number) {
    const articulo = resultados[i];
    if (!articulo) return;
    abierto = false;
    codigo = articulo.codigo;
    descripcion = articulo.descripcion;
  }

  async function mover(i: number) {
    activo = Math.max(0, Math.min(resultados.length - 1, i));
    await tick();
    lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function teclado(e: KeyboardEvent) {
    if (!abierto) {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        buscar();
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
        e.preventDefault();
        e.stopPropagation();
        elegir(activo);
        break;
      case "Escape":
        e.preventDefault();
        e.stopPropagation();
        abierto = false;
        break;
      case "Tab":
        abierto = false;
        break;
    }
  }
</script>

<div class="relative">
  <input
    bind:this={entrada}
    {id}
    type="text"
    role="combobox"
    autocomplete="off"
    spellcheck="false"
    class="entrada"
    placeholder="Código o descripción del artículo"
    bind:value={codigo}
    aria-autocomplete="list"
    aria-expanded={abierto}
    aria-controls={idLista}
    aria-activedescendant={abierto ? `${id}-resultado-${activo}` : undefined}
    aria-invalid={invalido ? "true" : undefined}
    aria-describedby={describedby}
    oninput={() => {
      descripcion = "";
      buscar();
    }}
    onkeydown={teclado}
    onblur={() => setTimeout(() => (abierto = false), 120)}
  />
  {#if descripcion}
    <span class="pointer-events-none absolute top-1/2 right-2.5 max-w-[55%] -translate-y-1/2 truncate text-[12px] text-texto-2">{descripcion}</span>
  {/if}
  {#if abierto}
    <ul
      bind:this={lista}
      id={idLista}
      role="listbox"
      class="fixed z-50 max-h-72 overflow-y-auto rounded-md border border-borde bg-superficie p-1 shadow-panel"
      style:left="{posicion.x}px"
      style:width="{posicion.ancho}px"
      style:top="{posicion.y}px"
    >
      {#each resultados as articulo, i (articulo.id)}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id="{id}-resultado-{i}"
          role="option"
          aria-selected={i === activo}
          class={["flex items-center gap-3 rounded px-2 py-1.5 text-[13px]", i === activo && "bg-acento-suave"]}
          onpointermove={() => (activo = i)}
          onpointerdown={(e) => e.preventDefault()}
          onclick={() => elegir(i)}
        >
          <span class="w-20 shrink-0 truncate tabular-nums text-texto-2">{articulo.codigo}</span>
          <span class="min-w-0 flex-1 truncate font-medium">{articulo.descripcion}</span>
          <span class="shrink-0 truncate text-texto-2">{articulo.familia}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>
