<script lang="ts">
  import { formatearTamano } from "../numeros";
  import * as api from "../api";
  import { mensajeError } from "../errores";
    import type { InformeOptimizacion } from "../tipos";
  import Icono from "../componentes/Icono.svelte";

  let informe = $state<InformeOptimizacion | null>(null);
  let error = $state<string | null>(null);
  let ocupado = $state(false);

  async function optimizar() {
    if (ocupado) return;
    ocupado = true;
    error = null;
    try {
      informe = await api.utilidades.optimizar();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="flex max-w-3xl flex-col gap-4">
  <section class="u-tarjeta flex items-center gap-4" data-tutorial="utilidades-optimizar">
    <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="optimizar" tamano={20} /></div>
    <div class="min-w-0">
      <h2 class="u-titulo">Optimizar la base de datos</h2>
      <p class="u-texto">
        Comprueba la integridad de los datos, recupera el espacio de lo borrado y actualiza los índices.
        Es el primer remedio ante cualquier anomalía; si la comprobación encuentra daños, no se toca nada:
        restaura una copia.
      </p>
    </div>
    <button type="button" class="boton boton-primario ml-auto shrink-0" disabled={ocupado} onclick={optimizar} data-tutorial="utilidades-optimizar-ahora">
      <Icono nombre="optimizar" /> {ocupado ? "Optimizando…" : "Optimizar ahora"}
    </button>
  </section>

  {#if error}
    <p role="alert" class="u-resultado u-error"><Icono nombre="alerta" clase="mt-px" />{error}</p>
  {/if}

  {#if informe}
    <section class="u-tarjeta" aria-live="polite">
      <div class="flex items-center gap-2">
        <Icono nombre={informe.integra ? "hecho" : "alerta"} clase={informe.integra ? "text-estado-cobrada" : "text-peligro"} />
        <h2 class="u-titulo">{informe.integra ? "Base de datos correcta y optimizada" : "Se han encontrado daños"}</h2>
      </div>
      <dl class="mt-3 grid grid-cols-3 gap-3">
        <div class="rounded-md bg-fondo px-3 py-2">
          <dt class="text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Tamaño antes</dt>
          <dd class="text-lg font-semibold tabular-nums">{formatearTamano(informe.tamano_antes)}</dd>
        </div>
        <div class="rounded-md bg-fondo px-3 py-2">
          <dt class="text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Tamaño después</dt>
          <dd class="text-lg font-semibold tabular-nums">{formatearTamano(informe.tamano_despues)}</dd>
        </div>
        <div class="rounded-md bg-fondo px-3 py-2">
          <dt class="text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Páginas recuperadas</dt>
          <dd class="text-lg font-semibold tabular-nums">{informe.paginas_libres}</dd>
        </div>
      </dl>
      {#if !informe.integra}
        <ul class="seleccionable mt-3 list-disc pl-5 text-[13px] text-peligro">
          {#each informe.mensajes as m, i (i)}<li>{m}</li>{/each}
        </ul>
      {/if}
    </section>
  {/if}
</div>
