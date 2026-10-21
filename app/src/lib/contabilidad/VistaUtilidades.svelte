<script lang="ts">
  import * as api from "../api";
  import type { CambioNumero, OperacionesTercero, PeriodoFiscal } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { importe, limites, nombrePeriodo, textoError } from "./formato";

  let { periodo, onaviso }: { periodo: PeriodoFiscal; onaviso: (texto: string) => void } = $props();

  // Reordenar gastos
  let serie = $state("");
  let numeroInicial = $state("1");
  let cambios = $state<CambioNumero[] | null>(null);
  let errorReordenar = $state<string | null>(null);
  let ocupado = $state(false);

  // Clientes y proveedores que superan una cantidad
  let umbral = $state("3005,06");
  let terceros = $state<OperacionesTercero[] | null>(null);
  let errorTerceros = $state<string | null>(null);

  async function simular() {
    errorReordenar = null;
    try {
      cambios = await api.fiscal.reordenarGastos(periodo.ejercicio, serie, Number(numeroInicial) || 1, true);
    } catch (e) {
      errorReordenar = textoError(e);
    }
  }

  async function reordenar() {
    ocupado = true;
    try {
      const hechos = await api.fiscal.reordenarGastos(periodo.ejercicio, serie, Number(numeroInicial) || 1, false);
      onaviso(`Renumerados ${hechos.length} gastos de ${periodo.ejercicio}`);
      cambios = null;
    } catch (e) {
      errorReordenar = textoError(e);
    } finally {
      ocupado = false;
    }
  }

  async function buscarTerceros() {
    errorTerceros = null;
    const [desde, hasta] = limites(periodo);
    const texto = umbral.trim();
    const valor = texto.includes(",") ? texto.replace(/\./g, "").replace(",", ".") : texto;
    try {
      terceros = await api.fiscal.tercerosSuperan(desde, hasta, valor || "0");
    } catch (e) {
      errorTerceros = textoError(e);
    }
  }
</script>

<div class="grid grid-cols-1 gap-4 xl:grid-cols-2">
  <section class="flex flex-col gap-3 rounded-lg border border-borde bg-superficie p-4" aria-labelledby="titulo-reordenar">
    <div>
      <h3 id="titulo-reordenar" class="text-[14px] font-semibold">Reordenar gastos</h3>
      <p class="mt-0.5 text-[12px] text-texto-2">
        Renumera por fecha los gastos de {periodo.ejercicio} de una serie. No cambia el número de la factura del proveedor
        ni toca los documentos de venta.
      </p>
    </div>
    <div class="flex items-end gap-3">
      <Campo id="reordenar-serie" etiqueta="Serie (vacía = general)" clase="w-40">
        <input id="reordenar-serie" class="entrada uppercase" maxlength="3" autocomplete="off" bind:value={serie} />
      </Campo>
      <Campo id="reordenar-inicial" etiqueta="Primer número" clase="w-32">
        <input id="reordenar-inicial" class="entrada text-right tabular-nums" inputmode="numeric" autocomplete="off" bind:value={numeroInicial} />
      </Campo>
      <button type="button" class="boton boton-secundario" onclick={simular} data-tutorial="contabilidad-ver-cambios">Ver cambios</button>
      <button type="button" class="boton boton-primario" disabled={!cambios?.length || ocupado} onclick={reordenar} data-tutorial="contabilidad-reordenar">
        <Icono nombre="hecho" /> Reordenar
      </button>
    </div>
    {#if errorReordenar}
      <p role="alert" class="text-[13px] text-peligro">{errorReordenar}</p>
    {/if}
    {#if cambios}
      {#if cambios.length === 0}
        <p class="text-[13px] text-texto-2">Los gastos ya están en orden: no hay nada que cambiar.</p>
      {:else}
        <div class="max-h-72 overflow-auto rounded-md border border-borde">
          <table class="tabla-fiscal">
            <thead><tr><th>Número actual</th><th>Pasa a ser</th></tr></thead>
            <tbody>
              {#each cambios as c (c.id)}
                <tr><td class="tabular-nums">{c.anterior}</td><td class="tabular-nums font-medium">{c.nuevo}</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    {/if}
  </section>

  <section class="flex flex-col gap-3 rounded-lg border border-borde bg-superficie p-4" aria-labelledby="titulo-superan">
    <div>
      <h3 id="titulo-superan" class="text-[14px] font-semibold">Clientes y proveedores que superan una cantidad</h3>
      <p class="mt-0.5 text-[12px] text-texto-2">
        Operaciones de {nombrePeriodo(periodo)} con IVA incluido, agrupadas por NIF. Sin nóminas ni Seguridad Social.
      </p>
    </div>
    <div class="flex items-end gap-3">
      <Campo id="superan-umbral" etiqueta="Cantidad a superar (€)" clase="w-44">
        <input id="superan-umbral" class="entrada text-right tabular-nums" inputmode="decimal" autocomplete="off" bind:value={umbral} />
      </Campo>
      <button type="button" class="boton boton-primario" onclick={buscarTerceros} data-tutorial="contabilidad-buscar-terceros">
        <Icono nombre="buscar" /> Buscar
      </button>
    </div>
    {#if errorTerceros}
      <p role="alert" class="text-[13px] text-peligro">{errorTerceros}</p>
    {/if}
    {#if terceros}
      <div class="max-h-72 overflow-auto rounded-md border border-borde">
        <table class="tabla-fiscal">
          <thead>
            <tr><th class="w-24">Tipo</th><th class="w-28">NIF</th><th>Nombre</th><th class="w-16 text-right">Docs.</th><th class="w-28 text-right">Importe</th></tr>
          </thead>
          <tbody>
            {#each terceros as t (t.clave + t.nif + t.nombre)}
              <tr>
                <td>{t.lado === "venta" ? "Cliente" : "Proveedor"}</td>
                <td class="tabular-nums">{t.nif}</td>
                <td>{t.nombre}</td>
                <td class="text-right tabular-nums">{t.documentos}</td>
                <td class="text-right tabular-nums font-medium">{importe(t.importe)}</td>
              </tr>
            {:else}
              <tr><td colspan="5" class="py-6 text-center text-texto-2">Nadie supera esa cantidad en el periodo.</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>
