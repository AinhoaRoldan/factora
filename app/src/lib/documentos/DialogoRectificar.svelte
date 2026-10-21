<script lang="ts">
  import { onMount } from "svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialRectificar } from "./tutorial";
  import * as api from "../api";
  import { errorDe, mensajeError } from "../errores";
  import { esCero, formatearFecha, formatearImporte, formatearNumero, leerDecimal } from "../numeros";
  import type { Documento, Linea } from "../tipos";
  import { numeroVisible } from "./configuracion";
  import Campo from "../componentes/Campo.svelte";
  import CampoNumero from "../componentes/CampoNumero.svelte";
  import Dialogo from "../componentes/DialogoAccion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";

  // Factura rectificativa (serie R) de una factura emitida: total (todas las líneas en negativo)
  // o por líneas, indicando cuánto se devuelve de cada una.

  let { id, onhecho, oncerrar }: { id: number; onhecho: (doc: Documento) => void; oncerrar: () => void } = $props();

  usarTutorial(tutorialRectificar);

  let original = $state<Documento | null>(null);
  let modo = $state<"total" | "lineas">("total");
  let motivo = $state("");
  let devoluciones = $state<string[]>([]);
  let error = $state<string | null>(null);
  let errorMotivo = $state<string | null>(null);
  let ocupado = $state(false);

  onMount(async () => {
    try {
      original = await api.documentos.obtener(id);
      devoluciones = original.lineas.map(() => "0");
    } catch (e) {
      error = mensajeError(e);
    }
  });

  function negar(valor: string): string {
    const c = leerDecimal(valor) ?? "0";
    return c.startsWith("-") ? c.slice(1) : `-${c}`;
  }

  function lineasRectificativa(): Linea[] | null {
    if (modo === "total" || !original) return null;
    return original.lineas
      .map((l, i) => ({ l, devolver: devoluciones[i] }))
      .filter(({ l, devolver }) => !l.comentario && !esCero(devolver))
      .map(({ l, devolver }) => ({ ...l, cantidad: negar(devolver) }));
  }

  async function rectificar() {
    if (ocupado || !original) return;
    error = null;
    errorMotivo = null;
    const lineas = lineasRectificativa();
    if (lineas !== null && lineas.length === 0) {
      error = "Indica la cantidad a devolver de alguna línea.";
      return;
    }
    ocupado = true;
    try {
      onhecho(await api.documentos.rectificar(id, motivo, lineas));
    } catch (e) {
      const fallo = errorDe(e);
      if (fallo.tipo === "validacion" && fallo.errores.some((c) => c.campo === "motivo")) {
        errorMotivo = "Indica el motivo de la rectificación.";
      } else {
        error = mensajeError(e);
      }
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo
  titulo="Rectificar la factura {original ? numeroVisible(original.serie, original.ejercicio, original.numero) : ''}"
  descripcion="Se emitirá una factura rectificativa en la serie R que la referencia. La original no cambia."
  ancho="max-w-3xl"
  enfocar="#rectificar-motivo"
  {oncerrar}
  onaceptar={rectificar}
>
  {#if original}
    <div class="mb-4 flex flex-wrap items-center gap-x-6 gap-y-1 text-[13px]">
      <span><span class="text-texto-2">Cliente:</span> <span class="font-medium">{original.tercero.nombre}</span></span>
      <span><span class="text-texto-2">Fecha:</span> {formatearFecha(original.fecha)}</span>
      <span><span class="text-texto-2">Total:</span> <span class="font-medium tabular-nums">{formatearImporte(original.totales.total)}</span></span>
    </div>
    <div class="mb-4 flex items-center gap-3" data-tutorial="rectificar-modo">
      <span class="text-[12px] font-medium text-texto-2">Rectificación</span>
      <Segmentado
        etiqueta="Tipo de rectificación"
        opciones={[
          { valor: "total", etiqueta: "Total (anula todos los importes)" },
          { valor: "lineas", etiqueta: "Por líneas (devolución parcial)" },
        ]}
        bind:valor={modo}
      />
    </div>
    {#if modo === "lineas"}
      <div class="mb-4 max-h-64 overflow-y-auto rounded-md border border-borde" data-tutorial="rectificar-lineas">
        <table class="w-full table-fixed text-[13px]">
          <colgroup><col /><col class="w-24" /><col class="w-28" /><col class="w-32" /></colgroup>
          <thead class="text-[11px] tracking-wide text-texto-2 uppercase">
            <tr class="border-b border-borde">
              <th class="px-3 py-2 text-left font-semibold">Descripción</th>
              <th class="px-3 py-2 text-right font-semibold">Facturado</th>
              <th class="px-3 py-2 text-right font-semibold">Precio</th>
              <th class="px-3 py-2 text-right font-semibold">A devolver</th>
            </tr>
          </thead>
          <tbody>
            {#each original.lineas as linea, i (i)}
              {#if !linea.comentario}
                <tr class="border-b border-borde/60 last:border-0">
                  <td class="truncate px-3 py-1">{linea.descripcion || linea.codigo}</td>
                  <td class="px-3 py-1 text-right tabular-nums">{formatearNumero(linea.cantidad)}</td>
                  <td class="px-3 py-1 text-right tabular-nums">{formatearImporte(linea.precio)}</td>
                  <td class="px-2 py-1">
                    <CampoNumero etiqueta="Cantidad a devolver de {linea.descripcion}" bind:valor={devoluciones[i]} clase="h-7" />
                  </td>
                </tr>
              {/if}
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
    <Campo id="rectificar-motivo" etiqueta="Motivo" error={errorMotivo ?? undefined}>
      <textarea
        id="rectificar-motivo"
        class="entrada"
        rows="2"
        bind:value={motivo}
        aria-invalid={errorMotivo ? "true" : undefined}
        aria-describedby={errorMotivo ? "rectificar-motivo-mensaje" : undefined}
        placeholder="Devolución de mercancía, error en el precio…"
        oninput={() => (errorMotivo = null)}
      ></textarea>
    </Campo>
  {/if}
  {#if error}
    <p role="alert" class="mt-3 flex items-start gap-2 text-[13px] text-peligro">
      <Icono nombre="alerta" clase="mt-px" />{error}
    </p>
  {/if}
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={ocupado || !original} onclick={rectificar} data-tutorial="rectificar-emitir">
      <Icono nombre="rectificar" /> {ocupado ? "Emitiendo…" : "Emitir rectificativa"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
