<script lang="ts">
  import { tick } from "svelte";
  import type { ExistenciaLote } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import { filtrarLotes, opcionLote } from "./lotes";

  // Celda «Lote» de las ventas (combobox con lista): ofrece los lotes con existencias del artículo
  // de la línea, primero los que caducan antes (FEFO), con su caducidad y existencias; se puede
  // elegir uno o escribir el lote. Dentro de la rejilla ↑↓ e Intro siguen moviendo entre celdas
  // mientras la lista está cerrada: la abren Alt+↓, F4, escribir o el botón de la celda. Con la
  // lista abierta, ↑↓ se mueven por ella, Intro o Tab eligen y Esc la cierra.

  let {
    id,
    etiqueta,
    valor = $bindable(),
    cargar,
    oncambio,
  }: {
    id: string;
    etiqueta: string;
    valor: string;
    /** Lotes con existencias del artículo de la línea; sin artículo, no hay lista. */
    cargar?: () => Promise<ExistenciaLote[]>;
    oncambio?: () => void;
  } = $props();

  let entrada: HTMLInputElement;
  let lista = $state<HTMLUListElement>();
  let abierto = $state(false);
  let filtrar = $state(false);
  let activo = $state(-1);
  let lotes = $state<ExistenciaLote[] | null>(null);
  let peticion = 0;
  /** La lista va en posición fija para que no la recorte la rejilla. */
  let posicion = $state({ x: 0, y: 0, arriba: false });

  const visibles = $derived(lotes ? filtrarLotes(lotes, filtrar ? valor : "") : []);
  const idLista = $derived(`${id}-lotes`);

  function situar() {
    const r = entrada.getBoundingClientRect();
    const arriba = window.innerHeight - r.bottom < 260 && r.top > window.innerHeight - r.bottom;
    posicion = { x: r.left, y: arriba ? r.top - 4 : r.bottom + 4, arriba };
  }

  async function abrir(conFiltro: boolean) {
    if (!cargar) return;
    filtrar = conFiltro;
    situar();
    abierto = true;
    const numero = ++peticion;
    try {
      const recibidos = await cargar();
      if (numero !== peticion) return;
      lotes = recibidos;
    } catch {
      lotes = [];
    }
    activo = visibles.findIndex((l) => l.lote.toLocaleUpperCase() === valor.trim().toLocaleUpperCase());
    if (activo < 0 && conFiltro && visibles.length) activo = 0;
    await tick();
    if (activo >= 0) lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function cerrar() {
    abierto = false;
    peticion++;
  }

  function elegir(i: number) {
    const l = visibles[i];
    cerrar();
    if (l && l.lote !== valor) {
      valor = l.lote;
      oncambio?.();
    }
  }

  async function mover(i: number) {
    if (!visibles.length) return;
    activo = (i + visibles.length) % visibles.length;
    await tick();
    lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function teclado(e: KeyboardEvent) {
    if (!abierto) {
      if ((e.key === "ArrowDown" && e.altKey) || e.key === "F4") {
        e.preventDefault();
        e.stopPropagation();
        abrir(false);
      }
      return;
    }
    switch (e.key) {
      case "ArrowDown":
        e.preventDefault();
        e.stopPropagation();
        mover(activo + 1);
        break;
      case "ArrowUp":
        e.preventDefault();
        e.stopPropagation();
        mover(activo - 1);
        break;
      case "Enter":
        if (activo >= 0) {
          e.preventDefault();
          e.stopPropagation();
          elegir(activo);
        } else cerrar();
        break;
      case "Tab":
        if (activo >= 0) elegir(activo);
        else cerrar();
        break;
      case "Escape":
      case "F4":
        // No debe cerrar también el editor del documento.
        e.preventDefault();
        e.stopPropagation();
        cerrar();
        break;
    }
  }
</script>

<svelte:window onresize={cerrar} onscrollcapture={(e) => abierto && !lista?.contains(e.target as Node) && cerrar()} />

<div class="relative flex items-center">
  <input
    bind:this={entrada}
    {id}
    class="celda pr-6 uppercase"
    role="combobox"
    autocomplete="off"
    spellcheck="false"
    aria-label={etiqueta}
    aria-autocomplete="list"
    aria-expanded={abierto}
    aria-controls={idLista}
    aria-activedescendant={abierto && activo >= 0 ? `${id}-lote-${activo}` : undefined}
    maxlength="10"
    bind:value={valor}
    oninput={() => {
      oncambio?.();
      abrir(true);
    }}
    onkeydown={teclado}
    onblur={cerrar}
  />
  {#if cargar}
    <button
      type="button"
      tabindex="-1"
      class="absolute right-0.5 grid size-6 place-items-center rounded text-texto-2 hover:bg-acento-suave hover:text-acento"
      title="Lotes con existencias (Alt+↓)"
      aria-label="Lotes con existencias de la línea"
      data-tutorial="documento-lotes"
      onpointerdown={(e) => e.preventDefault()}
      onclick={() => {
        entrada.focus();
        if (abierto) cerrar();
        else abrir(false);
      }}
    >
      <Icono nombre="desplegar" tamano={13} />
    </button>
  {/if}
  {#if abierto}
    <ul
      bind:this={lista}
      id={idLista}
      role="listbox"
      tabindex="-1"
      aria-label="Lotes con existencias"
      class="fixed z-50 max-h-60 w-[22rem] overflow-y-auto rounded-md border border-borde bg-superficie p-1 shadow-panel"
      style:left="{posicion.x}px"
      style:top={posicion.arriba ? undefined : `${posicion.y}px`}
      style:bottom={posicion.arriba ? `${window.innerHeight - posicion.y}px` : undefined}
    >
      {#if lotes === null}
        <li class="px-2 py-1.5 text-[12px] text-texto-2" role="presentation">Buscando lotes…</li>
      {:else if visibles.length === 0}
        <li class="px-2 py-1.5 text-[12px] text-texto-2" role="presentation">
          {lotes.length ? "Ningún lote coincide con lo escrito." : "El artículo no tiene lotes con existencias."}
        </li>
      {/if}
      {#each visibles as l, i (l.lote)}
        {@const o = opcionLote(l)}
        <!-- El teclado lo gestiona el combobox mediante aria-activedescendant. -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id="{id}-lote-{i}"
          role="option"
          aria-selected={i === activo}
          class={["flex h-8 items-center gap-2 rounded px-2 text-[13px]", i === activo && "bg-acento-suave"]}
          onpointermove={() => (activo = i)}
          onpointerdown={(e) => e.preventDefault()}
          onclick={() => elegir(i)}
        >
          <span class="w-20 shrink-0 truncate font-medium">{o.lote}</span>
          <span class={["min-w-0 flex-1 truncate text-[12px]", o.caducado ? "text-peligro" : "text-texto-2"]}>
            {o.caducado ? `Caducado · ${o.caducidad}` : o.caducidad}
          </span>
          <span class="shrink-0 text-right text-[12px] tabular-nums text-texto-2">{o.existencias}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>
