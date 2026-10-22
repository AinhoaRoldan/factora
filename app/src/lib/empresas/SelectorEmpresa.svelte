<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { ResumenEmpresa } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import { formatearFecha } from "../numeros";
  import { empresasRecientes, filtrarEmpresas, guardarOrden, leerOrden, leerRecientes, ordenarEmpresas, ORDENES_EMPRESAS, type OrdenEmpresas } from "./busqueda";

  // Elegir una empresa entre muchas (una gestoría puede llevar cientos): se escribe para filtrar por
  // nombre, código o NIF, ↑ y ↓ mueven la selección, Intro abre y Esc borra lo escrito. Sin texto y
  // con más de unas pocas empresas, las últimas usadas salen arriba.

  let {
    empresas,
    actual = null,
    ocupado = false,
    altura = "max-h-80",
    elegida = $bindable(null),
    onabrir,
  }: {
    empresas: ResumenEmpresa[];
    /** Código de la empresa abierta, si la hay (se marca y no se ofrece como reciente). */
    actual?: string | null;
    ocupado?: boolean;
    /** Clase de altura máxima de la lista. */
    altura?: string;
    /** Código de la empresa marcada (para un botón «Abrir» fuera del selector). */
    elegida?: string | null;
    onabrir: (codigo: string) => void;
  } = $props();

  const UMBRAL_RECIENTES = 8;

  let texto = $state("");
  let activa = $state(0);
  let entrada = $state<HTMLInputElement>();
  let lista = $state<HTMLUListElement>();
  let orden = $state<OrdenEmpresas>(leerOrden());
  const recientes = leerRecientes();

  const ordenadas = $derived(ordenarEmpresas(empresas, orden));
  const filtradas = $derived(filtrarEmpresas(ordenadas, texto));
  /** Con texto, solo las que coinciden; sin texto y con muchas empresas, las recientes arriba. */
  const mostradas = $derived.by(() => {
    if (texto.trim() !== "" || empresas.length < UMBRAL_RECIENTES) return filtradas;
    const arriba = empresasRecientes(empresas, recientes).filter((e) => e.codigo !== actual);
    const codigos = new Set(arriba.map((e) => e.codigo));
    return [...arriba, ...ordenadas.filter((e) => !codigos.has(e.codigo))];
  });
  const hayRecientes = $derived(texto.trim() === "" && empresas.length >= UMBRAL_RECIENTES && recientes.some((c) => empresas.some((e) => e.codigo === c && e.codigo !== actual)));
  const numeroRecientes = $derived(hayRecientes ? empresasRecientes(empresas, recientes).filter((e) => e.codigo !== actual).length : 0);

  onMount(() => entrada?.focus());

  $effect(() => {
    elegida = mostradas[activa]?.codigo ?? null;
  });

  // Si lo escrito deja menos filas, la selección no se sale de la lista.
  $effect(() => {
    if (activa > mostradas.length - 1) activa = Math.max(0, mostradas.length - 1);
  });

  async function mover(nuevo: number) {
    activa = Math.max(0, Math.min(mostradas.length - 1, nuevo));
    await tick();
    lista?.querySelector<HTMLElement>(`#empresa-${mostradas[activa]?.codigo}`)?.scrollIntoView({ block: "nearest" });
  }

  function abrir(i = activa) {
    const e = mostradas[i];
    if (e && !ocupado) onabrir(e.codigo);
  }

  function teclado(e: KeyboardEvent) {
    switch (e.key) {
      case "ArrowDown":
        mover(activa + 1);
        break;
      case "ArrowUp":
        mover(activa - 1);
        break;
      case "PageDown":
        mover(activa + 8);
        break;
      case "PageUp":
        mover(activa - 8);
        break;
      case "Enter":
        abrir();
        break;
      case "Escape":
        if (texto === "") return;
        texto = "";
        activa = 0;
        break;
      default:
        return;
    }
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class="flex min-h-0 flex-col gap-2" data-tutorial="selector-empresa">
  <div class="relative" data-tutorial="selector-empresa-buscar">
    <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-texto-2" />
    <input
      bind:this={entrada}
      bind:value={texto}
      oninput={() => (activa = 0)}
      onkeydown={teclado}
      type="text"
      role="combobox"
      aria-expanded="true"
      aria-controls="lista-empresas"
      aria-activedescendant={mostradas[activa] ? `empresa-${mostradas[activa].codigo}` : undefined}
      aria-label="Buscar empresa por nombre, código o NIF"
      placeholder="Buscar por nombre, código o NIF…"
      autocomplete="off"
      spellcheck="false"
      class="entrada pl-9"
    />
  </div>
  <p class="flex items-center justify-between px-0.5 text-[12px] text-texto-2" aria-live="polite">
    <span>
      {#if texto.trim() === ""}{empresas.length} {empresas.length === 1 ? "empresa" : "empresas"}{:else}{filtradas.length} de {empresas.length}{/if}
    </span>
    <span><kbd>↑</kbd> <kbd>↓</kbd> moverse · <kbd>Intro</kbd> abrir</span>
  </p>
  {#if empresas.length > 1}
    <div class="flex items-center gap-2 px-0.5 text-[12px] text-texto-2" data-tutorial="selector-empresa-orden">
      <span>Ordenar por</span>
      <Segmentado etiqueta="Ordenar las empresas" opciones={ORDENES_EMPRESAS} bind:valor={orden} oncambio={(o) => { guardarOrden(o); activa = 0; entrada?.focus(); }} />
    </div>
  {/if}
  <ul
    bind:this={lista}
    id="lista-empresas"
    role="listbox"
    aria-label="Empresas"
    class={["overflow-y-auto rounded-lg border border-borde", altura]}
    data-tutorial="selector-empresa-lista"
  >
    {#each mostradas as empresa, i (empresa.codigo)}
      {#if hayRecientes && i === 0}
        <li role="presentation" class="sticky top-0 z-10 bg-fondo px-4 py-1 text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Últimas abiertas</li>
      {:else if hayRecientes && i === numeroRecientes}
        <li role="presentation" class="sticky top-0 z-10 bg-fondo px-4 py-1 text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Todas</li>
      {/if}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li
        id="empresa-{empresa.codigo}"
        role="option"
        aria-selected={i === activa}
        class={["flex cursor-default items-center gap-4 border-b border-borde/60 px-4 py-2.5 last:border-0", i === activa ? "bg-acento-suave" : "hover:bg-fondo"]}
        onclick={() => {
          activa = i;
          entrada?.focus();
        }}
        ondblclick={() => abrir(i)}
      >
        <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-fondo text-texto-2"><Icono nombre="empresa" /></span>
        <span class="min-w-0 flex-1">
          <span class="block truncate font-medium">{empresa.nombre}</span>
          <span class="text-[12px] text-texto-2 tabular-nums">{empresa.codigo} · {empresa.nif}{empresa.ejercicio ? ` · Ejercicio ${empresa.ejercicio}` : ""}</span>
        </span>
        {#if empresa.modificada}<span class="shrink-0 text-[11px] text-texto-2 tabular-nums" title="Última vez que se escribió en esta empresa">Modificada {formatearFecha(empresa.modificada.slice(0, 10))}</span>{/if}
        {#if empresa.codigo === actual}<span class="text-[12px] text-acento">Abierta</span>{:else if i === activa}<kbd>Intro</kbd>{/if}
      </li>
    {/each}
  </ul>
  {#if mostradas.length === 0}
    <p class="px-1 py-4 text-center text-[13px] text-texto-2">Ninguna empresa coincide con «{texto.trim()}».</p>
  {/if}
</div>
