<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { atraparFoco } from "../acciones";
  import Campo from "../componentes/Campo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import type { Guardado } from "./exportaciones";
  import { textoError } from "./formato";

  // Guarda un fichero (CSV, PDF o fichero de la AEAT) en la ruta que elija el usuario; se propone
  // la carpeta de documentos. Si al guardar hay avisos, se muestran antes de cerrar.
  let {
    titulo,
    descripcion,
    proponer,
    guardar,
    onexportado,
    oncerrar,
  }: {
    titulo: string;
    descripcion: string;
    proponer: () => Promise<string>;
    guardar: (ruta: string) => Promise<Guardado>;
    onexportado: (texto: string) => void;
    oncerrar: () => void;
  } = $props();

  let ruta = $state("");
  let error = $state<string | null>(null);
  let ocupado = $state(false);
  let resultado = $state<Guardado | null>(null);
  let campo = $state<HTMLInputElement>();
  let botonCerrar = $state<HTMLButtonElement>();

  onMount(async () => {
    try {
      ruta = await proponer();
    } catch (e) {
      error = textoError(e);
    }
    campo?.focus();
    campo?.select();
  });

  async function exportar() {
    if (!ruta.trim() || ocupado || resultado) return;
    ocupado = true;
    error = null;
    try {
      const r = await guardar(ruta.trim());
      if (r.avisos?.length) {
        resultado = r;
        queueMicrotask(() => botonCerrar?.focus());
      } else {
        onexportado(r.mensaje);
      }
    } catch (e) {
      error = textoError(e);
    } finally {
      ocupado = false;
    }
  }

  function cerrar() {
    if (resultado) onexportado(resultado.mensaje);
    else oncerrar();
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      cerrar();
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (resultado) cerrar();
      else exportar();
    }
  }
</script>

<div class="fixed inset-0 z-40 grid place-items-center bg-velo p-4" transition:fade={{ duration: 120 }}>
  <div
    role="dialog"
    aria-modal="true"
    aria-labelledby="exportar-titulo"
    tabindex="-1"
    onkeydown={teclado}
    use:atraparFoco
    transition:scale={{ duration: 120, start: 0.96 }}
    class="w-full max-w-lg rounded-lg border border-borde bg-superficie p-5 shadow-panel"
  >
    <h2 id="exportar-titulo" class="text-[15px] font-semibold">{titulo}</h2>
    {#if resultado}
      <p class="mt-1 text-[13px] text-texto-2">{resultado.mensaje}</p>
      <div class="mt-3 rounded-md border border-borde bg-fondo px-3 py-2 text-[13px]" data-tutorial="contabilidad-exportar-avisos">
        <p class="flex items-center gap-2 font-medium"><Icono nombre="alerta" />Revisa antes de presentar</p>
        <ul class="mt-1 list-disc pl-5 text-texto-2">
          {#each resultado.avisos ?? [] as a, i (i)}
            <li>{a}</li>
          {/each}
        </ul>
      </div>
      <div class="mt-5 flex justify-end">
        <button type="button" class="boton boton-primario" bind:this={botonCerrar} onclick={cerrar}>
          <Icono nombre="hecho" />Entendido
        </button>
      </div>
    {:else}
      <p class="mt-1 text-[13px] text-texto-2">{descripcion}</p>
      <div class="mt-4">
        <Campo id="exportar-ruta" etiqueta="Guardar en" error={error ?? undefined}>
          <input
            id="exportar-ruta"
            bind:this={campo}
            bind:value={ruta}
            class="entrada"
            spellcheck="false"
            autocomplete="off"
            aria-invalid={error ? "true" : undefined}
            aria-describedby={error ? "exportar-ruta-mensaje" : undefined}
          />
        </Campo>
      </div>
      <div class="mt-5 flex justify-end gap-2">
        <button type="button" class="boton boton-secundario" onclick={oncerrar} data-tutorial="contabilidad-exportar-cancelar">Cancelar <kbd>Esc</kbd></button>
        <button type="button" class="boton boton-primario" disabled={ocupado || !ruta.trim()} onclick={exportar}>
          <Icono nombre="hecho" />{ocupado ? "Guardando…" : "Guardar"}
        </button>
      </div>
    {/if}
  </div>
</div>
