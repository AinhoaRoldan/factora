<script lang="ts" generics="T extends Cliente | Proveedor = Cliente">
  import { tick } from "svelte";
  import * as api from "../api";
  import type { Cliente, Proveedor } from "../tipos";

  // Campo de texto con búsqueda de clientes, o de proveedores con `proveedores` (combobox con
  // lista). Escribir filtra por código, nombre o NIF; ↑↓ recorren la lista, Intro o clic eligen,
  // Esc la cierra. El texto se puede dejar libre: los documentos admiten terceros que no están en
  // el fichero.

  let {
    id,
    texto = $bindable(),
    invalido = false,
    describedby,
    deshabilitado = false,
    proveedores = false,
    placeholder = `Escribe para buscar en el fichero de ${proveedores ? "proveedores" : "clientes"}`,
    onelegir,
    onescribir,
  }: {
    id: string;
    texto: string;
    invalido?: boolean;
    describedby?: string;
    deshabilitado?: boolean;
    /** Busca en el fichero de proveedores en vez de en el de clientes. */
    proveedores?: boolean;
    placeholder?: string;
    onelegir: (tercero: T) => void;
    /** El usuario ha cambiado el texto (deja de ser el cliente elegido). */
    onescribir?: () => void;
  } = $props();

  let resultados = $state<T[]>([]);
  let abierto = $state(false);
  let activo = $state(0);
  let peticion = 0;
  let temporizador: ReturnType<typeof setTimeout> | undefined;
  let lista = $state<HTMLUListElement>();
  let entrada: HTMLInputElement;
  /** La lista va en posición fija para que no la recorte un diálogo con desplazamiento. */
  let posicion = $state({ x: 0, y: 0, ancho: 0, arriba: false });

  function situar() {
    const r = entrada.getBoundingClientRect();
    const arriba = window.innerHeight - r.bottom < 300 && r.top > window.innerHeight - r.bottom;
    posicion = { x: r.left, y: arriba ? r.top - 4 : r.bottom + 4, ancho: Math.max(r.width, 420), arriba };
  }

  const idLista = $derived(`${id}-resultados`);

  function buscar() {
    clearTimeout(temporizador);
    temporizador = setTimeout(async () => {
      const numero = ++peticion;
      try {
        const encontrados = (await (proveedores ? api.proveedores : api.clientes).listar(texto.trim())) as T[];
        if (numero !== peticion) return;
        resultados = encontrados.slice(0, 8);
        activo = 0;
        situar();
        abierto = resultados.length > 0;
      } catch {
        abierto = false;
      }
    }, 150);
  }

  function elegir(i: number) {
    const tercero = resultados[i];
    if (!tercero) return;
    abierto = false;
    onelegir(tercero);
  }

  async function mover(i: number) {
    activo = Math.max(0, Math.min(resultados.length - 1, i));
    await tick();
    lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function teclado(e: KeyboardEvent) {
    if (!abierto) {
      if (e.key === "ArrowDown" && (e.altKey || texto.trim() === "")) {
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
    {placeholder}
    bind:value={texto}
    disabled={deshabilitado}
    aria-autocomplete="list"
    aria-expanded={abierto}
    aria-controls={idLista}
    aria-activedescendant={abierto ? `${id}-resultado-${activo}` : undefined}
    aria-invalid={invalido ? "true" : undefined}
    aria-describedby={describedby}
    oninput={() => {
      onescribir?.();
      buscar();
    }}
    onkeydown={teclado}
    onblur={() => setTimeout(() => (abierto = false), 120)}
  />
  {#if abierto}
    <ul
      bind:this={lista}
      id={idLista}
      role="listbox"
      data-tutorial="buscador-cliente-resultados"
      class="fixed z-50 max-h-72 overflow-y-auto rounded-md border border-borde bg-superficie p-1 shadow-panel"
      style:left="{posicion.x}px"
      style:width="{posicion.ancho}px"
      style:top={posicion.arriba ? undefined : `${posicion.y}px`}
      style:bottom={posicion.arriba ? `${window.innerHeight - posicion.y}px` : undefined}
    >
      {#each resultados as tercero, i (tercero.id)}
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
          <span class="w-14 shrink-0 tabular-nums text-texto-2">{tercero.codigo}</span>
          <span class="min-w-0 flex-1 truncate font-medium">{tercero.nombre}</span>
          <span class="shrink-0 tabular-nums text-texto-2">{tercero.nif}</span>
          <span class="w-28 shrink-0 truncate text-right text-texto-2">{tercero.poblacion}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>
