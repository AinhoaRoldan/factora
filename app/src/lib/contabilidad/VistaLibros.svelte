<script lang="ts">
  import * as api from "../api";
  import type { Exportacion, LibroFiscal, LibroRegistro, PeriodoFiscal } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import Segmentos from "./Segmentos.svelte";
  import DialogoExportar from "./DialogoExportar.svelte";
  import { fecha, importe, porcentaje, textoError } from "./formato";

  let { periodo, onaviso }: { periodo: PeriodoFiscal; onaviso: (texto: string) => void } = $props();

  let libro = $state<LibroFiscal>("emitidas");
  let datos = $state<LibroRegistro | null>(null);
  let error = $state<string | null>(null);
  let exportando = $state<{ tipo: Exportacion; titulo: string } | null>(null);
  let peticion = 0;

  const LIBROS = [
    { valor: "emitidas" as const, etiqueta: "Facturas emitidas" },
    { valor: "recibidas" as const, etiqueta: "Facturas recibidas" },
  ];

  $effect(() => {
    cargar(libro, periodo);
  });

  async function cargar(l: LibroFiscal, p: PeriodoFiscal) {
    const numero = ++peticion;
    try {
      const d = await api.fiscal.libro(l, p);
      if (numero !== peticion) return;
      datos = d;
      error = null;
    } catch (e) {
      if (numero === peticion) error = textoError(e);
    }
  }

  function exportar(contable: boolean) {
    const tipo: Exportacion = contable
      ? libro === "emitidas" ? "contable_emitidas" : "contable_recibidas"
      : libro === "emitidas" ? "libro_emitidas" : "libro_recibidas";
    const nombre = libro === "emitidas" ? "emitidas" : "recibidas";
    exportando = { tipo, titulo: contable ? `Libro para el contable de ${nombre}` : `Libro de facturas ${nombre}` };
  }
</script>

<div class="flex min-h-0 flex-1 flex-col gap-3">
  <div class="flex flex-wrap items-center gap-2">
    <Segmentos id="libro" etiqueta="Libro" opciones={LIBROS} bind:valor={libro} />
    <div class="ml-auto flex gap-2">
      <button type="button" class="boton boton-secundario" disabled={!datos} onclick={() => exportar(false)} data-tutorial="contabilidad-exportar-libro">
        <Icono nombre="exportar" /> Exportar libro (CSV)
      </button>
      <button
        type="button"
        class="boton boton-secundario"
        disabled={!datos}
        data-tutorial="contabilidad-libro-contable"
        title="Una fila por documento y una columna por cada % de IVA, recargo y retención"
        onclick={() => exportar(true)}
      >
        <Icono nombre="exportar" /> Libro para el contable
      </button>
    </div>
  </div>

  {#if error}
    <p role="alert" class="flex items-center gap-2 rounded-md bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />{error}
    </p>
  {/if}

  {#if datos}
    <div class="min-h-0 flex-1 overflow-auto rounded-lg border border-borde bg-superficie" data-tutorial="contabilidad-libro-tabla">
      <table class="tabla-fiscal">
        <thead>
          <tr>
            <th class="w-24">Fecha</th>
            <th class="w-28">Número</th>
            {#if libro === "recibidas"}<th class="w-28">Fra. proveedor</th>{/if}
            <th class="w-28">NIF</th>
            <th>{libro === "emitidas" ? "Cliente" : "Proveedor"}</th>
            <th class="w-28 text-right">Base</th>
            <th class="w-24 text-right">IVA</th>
            <th class="w-20 text-right">RE</th>
            <th class="w-24 text-right">Retención</th>
            <th class="w-28 text-right">Total</th>
          </tr>
        </thead>
        <tbody>
          {#each datos.apuntes as a (a.documento_id)}
            <tr>
              <td class="tabular-nums">{fecha(a.fecha)}</td>
              <td class="tabular-nums">
                {#if libro === "recibidas" && !a.deducible}<span title="No deducible" class="text-peligro">*</span>{/if}{a.numero_visible}
                {#if a.tipo === "tique"}<span class="etiqueta">tique</span>{/if}
                {#if a.rectificativa}<span class="etiqueta">rect.</span>{/if}
              </td>
              {#if libro === "recibidas"}<td>{a.referencia_externa}</td>{/if}
              <td class="tabular-nums">{a.nif}</td>
              <td>{a.tercero}</td>
              <td class="text-right tabular-nums">{importe(a.base_imponible)}</td>
              <td class="text-right tabular-nums">{importe(a.cuota_iva)}</td>
              <td class="text-right tabular-nums">{importe(a.cuota_recargo)}</td>
              <td class="text-right tabular-nums">{importe(a.retencion)}</td>
              <td class="text-right tabular-nums font-medium">{importe(a.total)}</td>
            </tr>
          {:else}
            <tr><td colspan="10" class="py-8 text-center text-texto-2">No hay documentos en el periodo.</td></tr>
          {/each}
        </tbody>
        <tfoot>
          <tr>
            <td colspan={libro === "recibidas" ? 5 : 4}>{datos.sumas.documentos} documentos</td>
            <td class="text-right tabular-nums">{importe(datos.sumas.base_imponible)}</td>
            <td class="text-right tabular-nums">{importe(datos.sumas.cuota_iva)}</td>
            <td class="text-right tabular-nums">{importe(datos.sumas.cuota_recargo)}</td>
            <td class="text-right tabular-nums">{importe(datos.sumas.retencion)}</td>
            <td class="text-right tabular-nums">{importe(datos.sumas.total)}</td>
          </tr>
        </tfoot>
      </table>
    </div>

    <div class="flex flex-wrap gap-2" data-tutorial="contabilidad-libro-tipos">
      {#each datos.por_tipo as t (t.iva + "/" + t.recargo)}
        <div class="rounded-md border border-borde bg-superficie px-3 py-1.5 text-[12px]">
          <span class="font-semibold">IVA {porcentaje(t.iva)}{Number(t.recargo) ? ` + RE ${porcentaje(t.recargo)}` : ""}</span>
          <span class="ml-2 text-texto-2">base</span> <span class="tabular-nums">{importe(t.base)}</span>
          <span class="ml-2 text-texto-2">cuota</span> <span class="tabular-nums">{importe(t.cuota_iva)}</span>
          {#if Number(t.recargo)}<span class="ml-2 text-texto-2">RE</span> <span class="tabular-nums">{importe(t.cuota_recargo)}</span>{/if}
        </div>
      {/each}
      {#if libro === "recibidas" && Number(datos.no_deducible)}
        <div class="rounded-md border border-borde bg-superficie px-3 py-1.5 text-[12px]">
          <span class="text-peligro">*</span> No deducibles: <span class="tabular-nums">{importe(datos.no_deducible)}</span>
        </div>
      {/if}
    </div>
  {/if}
</div>

{#if exportando}
  <DialogoExportar
    exportacion={exportando.tipo}
    {periodo}
    titulo={exportando.titulo}
    oncerrar={() => (exportando = null)}
    onexportado={(texto) => {
      exportando = null;
      onaviso(texto);
    }}
  />
{/if}
