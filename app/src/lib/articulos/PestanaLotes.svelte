<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { formatear } from "../decimal";
  import { mensajeError } from "../errores";
  import { formatearFecha } from "../numeros";
  import type { ExistenciaLote } from "../tipos";
  import CampoDecimal from "../componentes/CampoDecimal.svelte";
  import CampoFechaCalendario from "../componentes/CampoFechaCalendario.svelte";
  import Campo from "../componentes/Campo.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";

  // Pestaña «Lotes» del editor de artículos (trazabilidad). Los cambios se guardan al momento:
  // los lotes normalmente entran con las compras; aquí se dan de alta a mano (fabricantes).
  let { articuloId, onexistencias }: { articuloId: number; onexistencias?: () => void } = $props();

  let trazabilidad = $state(false);
  let lotes = $state<ExistenciaLote[]>([]);
  let nuevo = $state({ lote: "", caducidad: null as string | null, existencias_iniciales: "0" });
  let error = $state<string | null>(null);
  let ocupado = $state(false);

  onMount(() => intentar(cargar));

  async function cargar() {
    [trazabilidad, lotes] = await Promise.all([api.lotes.trazabilidad(articuloId), api.lotes.listar(articuloId)]);
    nuevo = { lote: trazabilidad ? await api.lotes.siguiente(articuloId) : "", caducidad: null, existencias_iniciales: "0" };
  }

  async function intentar(accion: () => Promise<void>) {
    if (ocupado) return;
    ocupado = true;
    error = null;
    try {
      await accion();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }

  function cambiarTrazabilidad() {
    const activa = trazabilidad;
    intentar(async () => {
      try {
        await api.lotes.trazabilidad(articuloId, activa);
      } finally {
        await cargar();
      }
    });
  }

  function alta() {
    intentar(async () => {
      await api.lotes.guardar({ articulo_id: articuloId, ...$state.snapshot(nuevo) });
      await cargar();
      onexistencias?.();
    });
  }

  function borrar(lote: string) {
    intentar(async () => {
      await api.lotes.borrar(articuloId, lote);
      await cargar();
      onexistencias?.();
    });
  }

  const SITUACION = { vigente: "", caducado: "Caducado con existencias", obsoleto: "Obsoleto" };
</script>

{#if error}
  <div role="alert" class="mb-3 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
    <Icono nombre="alerta" clase="mt-px" /><span>{error}</span>
  </div>
{/if}

<fieldset class="seccion">
  <legend>Trazabilidad</legend>
  <Casilla id="articulo-trazabilidad" etiqueta="Lleva trazabilidad (lotes y caducidad)" bind:checked={trazabilidad} oncambio={cambiarTrazabilidad}
    descripcion="Las compras dan entrada a un lote y las ventas lo consumen. Se aplica al momento." />
</fieldset>

<fieldset class="seccion">
  <legend>Lotes</legend>
  <table class="w-full text-[13px]">
    <thead>
      <tr class="text-left text-[11px] font-semibold tracking-wide text-texto-2 uppercase">
        <th class="pb-1.5">Lote</th><th class="pb-1.5">Caducidad</th><th class="pb-1.5 text-right">Entradas</th>
        <th class="pb-1.5 text-right">Salidas</th><th class="pb-1.5 text-right">Existencias</th><th class="pb-1.5 pl-3">Situación</th><th></th>
      </tr>
    </thead>
    <tbody>
      {#each lotes as l (l.lote)}
        <tr class={l.estado}>
          <td class="py-1.5 font-medium tabular-nums">{l.lote}</td>
          <td class="py-1.5 tabular-nums">{formatearFecha(l.caducidad)}</td>
          <td class="py-1.5 text-right tabular-nums">{formatear(l.entradas)}</td>
          <td class="py-1.5 text-right tabular-nums">{formatear(l.salidas)}</td>
          <td class="py-1.5 text-right font-medium tabular-nums">{formatear(l.existencias)}</td>
          <td class="py-1.5 pl-3 text-[12px]">{SITUACION[l.estado]}</td>
          <td class="w-8 text-right">
            {#if l.definido}
              <button type="button" class="grid size-7 place-items-center rounded text-texto-2 hover:bg-peligro-suave hover:text-peligro"
                title="Borrar el alta a mano" aria-label="Borrar el lote {l.lote}" onclick={() => borrar(l.lote)}>
                <Icono nombre="borrar" tamano={14} />
              </button>
            {/if}
          </td>
        </tr>
      {:else}
        <tr><td colspan="7" class="py-3 text-texto-2">Sin lotes: entran con las compras (gastos y pedidos recibidos).</td></tr>
      {/each}
    </tbody>
  </table>
</fieldset>

{#if trazabilidad}
  <fieldset class="seccion">
    <legend>Alta de un lote a mano</legend>
    <div class="grid grid-cols-6 items-start gap-x-3">
      <Campo id="lote-nuevo" etiqueta="Lote" clase="col-span-2">
        <input id="lote-nuevo" class="entrada uppercase tabular-nums" maxlength="10" autocomplete="off" bind:value={nuevo.lote} />
      </Campo>
      <Campo id="lote-caducidad" etiqueta="Caducidad" clase="col-span-2">
        <CampoFechaCalendario id="lote-caducidad" opcional bind:valor={nuevo.caducidad} />
      </Campo>
      <Campo id="lote-iniciales" etiqueta="Existencias" clase="col-span-1">
        <CampoDecimal id="lote-iniciales" bind:valor={nuevo.existencias_iniciales} />
      </Campo>
      <button type="button" class="boton boton-secundario col-span-1 mt-6" disabled={ocupado} onclick={alta}>Dar de alta</button>
    </div>
  </fieldset>
{/if}

<style>
  tr.caducado td {
    color: var(--peligro);
  }
  tr.obsoleto td {
    color: var(--estado-emitida);
  }
  tbody tr td {
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
  }
</style>
