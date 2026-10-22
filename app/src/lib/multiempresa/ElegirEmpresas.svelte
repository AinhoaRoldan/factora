
<script lang="ts">
  import { tick } from "svelte";
  import type { ResumenEmpresa } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import { filtrarEmpresas } from "../empresas/busqueda";

  // Elegir varias empresas entre muchas (una gestoría puede llevar cientos): se escribe para
  // filtrar por nombre, código o NIF, ↑ y ↓ mueven el cursor, Espacio marca o desmarca, y los
  // botones marcan o desmarcan todas las que se ven. Lo marcado se conserva al cambiar el filtro.

  let {
    id = "elegir-empresas",
    etiqueta = "Empresas",
    empresas,
    elegidas = $bindable([]),
    altura = "max-h-64",
  }: {
    id?: string;
    etiqueta?: string;
    empresas: ResumenEmpresa[];
    /** Códigos de las empresas marcadas. */
    elegidas?: string[];
    /** Clase de altura máxima de la lista. */
    altura?: string;
  } = $props();

  let texto = $state("");
  let cursor = $state(0);
  let lista = $state<HTMLUListElement>();

  const marcadas = $derived(new Set(elegidas));
  const vistas = $derived(filtrarEmpresas(empresas, texto));
  const marcadasVistas = $derived(vistas.filter((e) => marcadas.has(e.codigo)).length);

  $effect(() => {
    if (cursor > vistas.length - 1) cursor = Math.max(0, vistas.length - 1);
  });

  function alternar(codigo: string) {
    elegidas = marcadas.has(codigo) ? elegidas.filter((c) => c !== codigo) : [...elegidas, codigo];
  }

  function marcarVistas() {
    elegidas = [...new Set([...elegidas, ...vistas.map((e) => e.codigo)])];
  }

  function desmarcarVistas() {
    const quitar = new Set(vistas.map((e) => e.codigo));
    elegidas = elegidas.filter((c) => !quitar.has(c));
  }

  async function mover(nuevo: number) {
    cursor = Math.max(0, Math.min(vistas.length - 1, nuevo));
    await tick();
    lista?.querySelector<HTMLElement>(`#${id}-${vistas[cursor]?.codigo}`)?.scrollIntoView({ block: "nearest" });
  }

  function teclado(e: KeyboardEvent) {
    switch (e.key) {
      case "ArrowDown":
        mover(cursor + 1);
        break;
      case "ArrowUp":
        mover(cursor - 1);
        break;
      case "PageDown":
        mover(cursor + 8);
        break;
      case "PageUp":
        mover(cursor - 8);
        break;
      case " ":
        // En el buscador el espacio separa palabras: solo marca si el foco está en la lista.
        if (e.target !== lista) return;
        if (vistas[cursor]) alternar(vistas[cursor].codigo);
        break;
      case "Enter":
        if (e.target === lista && vistas[cursor]) alternar(vistas[cursor].codigo);
        else return;
        break;
      case "Escape":
        if (texto === "") return;
        texto = "";
        break;
      default:
        return;
    }
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<div class="flex min-h-0 flex-col gap-2" data-tutorial="elegir-empresas">
  <div class="relative" data-tutorial="elegir-empresas-buscar">
    <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-texto-2" />
    <input
      id="{id}-buscar"
      bind:value={texto}
      oninput={() => (cursor = 0)}
      onkeydown={teclado}
      type="text"
      aria-label="Buscar entre las empresas por nombre, código o NIF"
      placeholder="Buscar por nombre, código o NIF…"
      autocomplete="off"
      spellcheck="false"
      class="entrada pl-9"
    />
  </div>
  <div class="flex flex-wrap items-center gap-2 text-[12px] text-texto-2" data-tutorial="elegir-empresas-acciones">
    <span aria-live="polite" class="tabular-nums">
      <strong class="text-texto">{elegidas.length}</strong> elegidas de {empresas.length}
      {#if texto.trim() !== ""}· {vistas.length} a la vista{/if}
    </span>
    <button type="button" class="boton boton-secundario ml-auto h-7 px-2 text-[12px]" disabled={vistas.length === 0 || marcadasVistas === vistas.length} onclick={marcarVistas}>
      Elegir las que se ven
    </button>
    <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" disabled={marcadasVistas === 0} onclick={desmarcarVistas}>
      Quitar las que se ven
    </button>
  </div>
  <ul
    bind:this={lista}
    id={id}
    role="listbox"
    tabindex="0"
    aria-multiselectable="true"
    aria-label={etiqueta}
    aria-activedescendant={vistas[cursor] ? `${id}-${vistas[cursor].codigo}` : undefined}
    onkeydown={teclado}
    class={["overflow-y-auto rounded-lg border border-borde focus:border-acento focus:outline-none", altura]}
    data-tutorial="elegir-empresas-lista"
  >
    {#each vistas as e, i (e.codigo)}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li
        id="{id}-{e.codigo}"
        role="option"
        aria-selected={marcadas.has(e.codigo)}
        class={["flex cursor-default items-center gap-3 border-b border-borde/60 px-3 py-1.5 last:border-0", i === cursor ? "bg-acento-suave" : "hover:bg-fondo"]}
        onclick={() => {
          cursor = i;
          alternar(e.codigo);
        }}
      >
        <span class={["grid size-4 shrink-0 place-items-center rounded border", marcadas.has(e.codigo) ? "border-acento bg-acento text-sobre-acento" : "border-texto-2/50 bg-superficie"]}>
          {#if marcadas.has(e.codigo)}<Icono nombre="hecho" tamano={12} />{/if}
        </span>
        <span class="min-w-0 flex-1 truncate">{e.nombre}</span>
        <span class="shrink-0 text-[12px] text-texto-2 tabular-nums">{e.codigo} · {e.nif}</span>
      </li>
    {/each}
  </ul>
  {#if vistas.length === 0}
    <p class="px-1 py-2 text-center text-[13px] text-texto-2">Ninguna empresa coincide con «{texto.trim()}».</p>
  {/if}
</div>
