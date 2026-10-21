<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import * as api from "../api";
  import { atraparFoco } from "../acciones";
  import type { Exportacion, PeriodoFiscal } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { textoError } from "./formato";

  // Exporta un libro a CSV en la ruta que elija el usuario (se propone la carpeta de documentos).
  let {
    exportacion,
    periodo,
    titulo,
    onexportado,
    oncerrar,
  }: {
    exportacion: Exportacion;
    periodo: PeriodoFiscal;
    titulo: string;
    onexportado: (texto: string) => void;
    oncerrar: () => void;
  } = $props();

  let ruta = $state("");
  let error = $state<string | null>(null);
  let ocupado = $state(false);
  let campo: HTMLInputElement;

  onMount(async () => {
    try {
      ruta = await api.fiscal.rutaExportacion(exportacion, periodo);
    } catch (e) {
      error = textoError(e);
    }
    campo.focus();
    campo.select();
  });

  async function exportar() {
    if (!ruta.trim() || ocupado) return;
    ocupado = true;
    error = null;
    try {
      const filas = await api.fiscal.exportar(exportacion, periodo, ruta.trim());
      onexportado(`Exportado ${titulo.toLowerCase()} (${filas} fila${filas === 1 ? "" : "s"}) en ${ruta.trim()}`);
    } catch (e) {
      error = textoError(e);
    } finally {
      ocupado = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      oncerrar();
    } else if (e.key === "Enter") {
      e.preventDefault();
      exportar();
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
    <h2 id="exportar-titulo" class="text-[15px] font-semibold">Exportar {titulo.toLowerCase()}</h2>
    <p class="mt-1 text-[13px] text-texto-2">
      Fichero CSV para hoja de cálculo: separador «;», coma decimal y codificación UTF-8.
    </p>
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
        <Icono nombre="hecho" />{ocupado ? "Exportando…" : "Exportar"}
      </button>
    </div>
  </div>
</div>
