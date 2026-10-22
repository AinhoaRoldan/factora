<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { elegirDestinoDeclaracion } from "../dialogos";
  import { mensajeError } from "../errores";
  import type { DeclaracionResponsable } from "../tipos";
  import Icono from "../componentes/Icono.svelte";

  // Declaración responsable del sistema informático de facturación de esta versión de Factora.
  // La norma exige que conste de modo visible en el propio programa (art. 13 del Reglamento y
  // art. 15 de la Orden HAC/1177/2024). Mientras falten datos o requisitos es un borrador.

  let declaracion = $state<DeclaracionResponsable | null>(null);
  let error = $state<string | null>(null);
  let resultado = $state<string | null>(null);

  const borrador = $derived(declaracion !== null && (declaracion.datos_pendientes.length > 0 || declaracion.requisitos_pendientes.length > 0));

  onMount(async () => {
    try {
      declaracion = await api.verifactu.declaracion();
    } catch (e) {
      error = mensajeError(e);
    }
  });

  async function guardar(formato: "pdf" | "txt") {
    const ruta = await elegirDestinoDeclaracion(formato);
    if (!ruta) return;
    try {
      await api.verifactu.exportarDeclaracion(ruta, formato);
      resultado = `Guardada en ${ruta}`;
      error = null;
    } catch (e) {
      error = mensajeError(e);
    }
  }
</script>

<div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pb-1">
  {#if error}
    <div role="alert" class="flex items-center gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />{error}
    </div>
  {/if}
  {#if resultado}
    <p role="status" class="flex items-center gap-2 rounded-md bg-estado-cobrada/10 px-4 py-2 text-[13px]"><Icono nombre="hecho" clase="text-estado-cobrada" /><span class="seleccionable">{resultado}</span></p>
  {/if}

  {#if borrador && declaracion}
    <section class="rounded-md border border-peligro/40 bg-peligro-suave px-4 py-3 text-[13px]" role="alert" data-tutorial="declaracion-borrador">
      <p class="flex items-center gap-2 font-semibold text-peligro"><Icono nombre="alerta" />Borrador: no se debe firmar ni publicar todavía</p>
      {#if declaracion.datos_pendientes.length > 0}
        <p class="mt-2 font-medium">Datos que debe completar el productor</p>
        <ul class="ml-5 list-disc">{#each declaracion.datos_pendientes as d (d)}<li>{d}</li>{/each}</ul>
      {/if}
      {#if declaracion.requisitos_pendientes.length > 0}
        <p class="mt-2 font-medium">Requisitos que Factora aún no cumple</p>
        <ul class="ml-5 list-disc">{#each declaracion.requisitos_pendientes as r (r)}<li>{r}</li>{/each}</ul>
      {/if}
    </section>
  {/if}

  <div class="flex items-center gap-2" data-tutorial="declaracion-acciones">
    <button type="button" class="boton boton-primario" disabled={!declaracion} onclick={() => guardar("pdf")}><Icono nombre="imprimir" /> Guardar como PDF…</button>
    <button type="button" class="boton boton-secundario" disabled={!declaracion} onclick={() => guardar("txt")}><Icono nombre="guardar" /> Guardar como texto…</button>
  </div>

  {#if declaracion}
    <article class="seleccionable max-w-4xl rounded-lg border border-borde bg-superficie px-8 py-6 text-[13px] leading-relaxed" data-tutorial="declaracion-texto">
      <h2 class="mb-4 text-center text-[15px] font-bold text-acento">{declaracion.titulo}</h2>
      {#each declaracion.apartados as a (a.clave)}
        <section class="mb-3">
          <p class="font-semibold">{a.clave}) {a.rotulo}</p>
          <p class="mt-0.5 ml-3 whitespace-pre-line">{a.valor}</p>
        </section>
      {/each}
      <h3 class="mt-6 mb-3 text-center text-[14px] font-bold text-acento">ANEXO</h3>
      {#each declaracion.anexo as a (a.clave)}
        <section class="mb-3">
          <p class="font-semibold">{a.clave}) {a.rotulo}</p>
          <p class="mt-0.5 ml-3 whitespace-pre-line">{a.valor}</p>
        </section>
      {/each}
    </article>
  {/if}
</div>
