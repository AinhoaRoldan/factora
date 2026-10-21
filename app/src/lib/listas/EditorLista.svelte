<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import type { Lista } from "../tipos";
  import Icono from "../componentes/Icono.svelte";

  // Lista de sugerencias de la empresa (familias o rutas): un elemento por fila; Intro añade otra
  // fila debajo, como en FactuCont. Al guardar se quitan vacíos y repetidos.

  let { lista, titulo, ayuda, onaviso }: { lista: Lista; titulo: string; ayuda: string; onaviso: (texto: string) => void } = $props();

  let valores = $state<string[]>([]);
  let guardados = $state<string[]>([]);
  let cargando = $state(true);
  let guardando = $state(false);
  let error = $state<string | null>(null);

  const cambiado = $derived(JSON.stringify(valores) !== JSON.stringify(guardados));

  onMount(async () => {
    try {
      guardados = await api.listas.obtener(lista);
      valores = [...guardados];
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cargando = false;
    }
  });

  async function enfocar(i: number) {
    await tick();
    document.getElementById(`lista-${lista}-${i}`)?.focus();
  }

  function anadir(despues = valores.length - 1) {
    valores.splice(despues + 1, 0, "");
    enfocar(despues + 1);
  }

  function quitar(i: number) {
    valores.splice(i, 1);
    if (valores.length > 0) enfocar(Math.min(i, valores.length - 1));
  }

  async function guardar() {
    if (guardando) return;
    guardando = true;
    error = null;
    try {
      guardados = await api.listas.guardar(lista, $state.snapshot(valores));
      valores = [...guardados];
      onaviso(`Guardada la lista de ${titulo.toLowerCase()}`);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      guardando = false;
    }
  }

  function teclado(e: KeyboardEvent, i: number) {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      guardar();
    } else if (e.key === "Enter") {
      e.preventDefault();
      anadir(i);
    } else if (e.key === "ArrowDown" && i < valores.length - 1) {
      e.preventDefault();
      enfocar(i + 1);
    } else if (e.key === "ArrowUp" && i > 0) {
      e.preventDefault();
      enfocar(i - 1);
    } else if (e.key === "Backspace" && valores[i] === "" && valores.length > 1) {
      e.preventDefault();
      quitar(i);
      enfocar(Math.max(0, i - 1));
    }
  }
</script>

<section class="flex min-h-0 flex-1 flex-col gap-3" aria-busy={cargando}>
  <p class="text-[13px] text-texto-2">{ayuda}</p>
  {#if error}
    <p role="alert" class="flex items-center gap-2 text-[13px] text-peligro"><Icono nombre="alerta" /> {error}</p>
  {/if}
  <div class="min-h-0 max-w-lg flex-1 overflow-y-auto rounded-lg border border-borde bg-superficie p-2" data-tutorial="lista-elementos">
    {#if !cargando && valores.length === 0}
      <p class="px-2 py-6 text-center text-[13px] text-texto-2">La lista está vacía.</p>
    {/if}
    <ol class="flex flex-col gap-1">
      {#each valores, i (i)}
        <li class="flex items-center gap-2">
          <span class="w-6 text-right text-[12px] tabular-nums text-texto-2">{i + 1}</span>
          <label for="lista-{lista}-{i}" class="sr-only">{titulo}, elemento {i + 1}</label>
          <input
            id="lista-{lista}-{i}"
            class="entrada"
            maxlength="40"
            autocomplete="off"
            bind:value={valores[i]}
            onkeydown={(e) => teclado(e, i)}
          />
          <button
            type="button"
            class="grid size-8 shrink-0 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-peligro"
            title="Quitar"
            aria-label="Quitar {valores[i] || 'elemento vacío'}"
            onclick={() => quitar(i)}
          >
            <Icono nombre="borrar" tamano={15} />
          </button>
        </li>
      {/each}
    </ol>
  </div>
  <div class="flex items-center gap-2">
    <button type="button" class="boton boton-secundario" onclick={() => anadir()} data-tutorial="lista-anadir"><Icono nombre="mas" /> Añadir</button>
    <button type="button" class="boton boton-primario" disabled={!cambiado || guardando} onclick={guardar} data-tutorial="lista-guardar">
      {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
    </button>
    {#if cambiado}<span class="text-[12px] text-texto-2" data-tutorial="lista-sin-guardar">Hay cambios sin guardar.</span>{/if}
  </div>
</section>

<style>
  .boton-primario kbd {
    background: transparent;
    border-color: color-mix(in srgb, var(--sobre-acento) 45%, transparent);
    color: inherit;
  }
</style>
