<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { formatear } from "../decimal";
  import { mensajeError } from "../errores";
  import type { Combinacion, ConfiguracionVariantes, ExistenciaVariante, VariantesArticulo } from "../tipos";
  import CampoDecimal from "../componentes/CampoDecimal.svelte";
  import MuestraColor from "../variantes/MuestraColor.svelte";

  // Pestaña «Tallas y colores» del editor de artículos: tallas y colores en uso y existencias
  // iniciales y mínimas de cada combinación. Se guarda con la ficha (ver `guardar`).
  let {
    articuloId,
    config,
    activas = $bindable(false),
  }: { articuloId: number; config: ConfiguracionVariantes; activas?: boolean } = $props();

  let variantes = $state<VariantesArticulo>({ tallas: [], colores: [], combinaciones: [] });
  let original = $state("");
  let existencias = $state<ExistenciaVariante[]>([]);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      const [v, e] = await Promise.all([
        api.variantes.delArticulo(articuloId),
        api.variantes.existencias({ articulo_id: articuloId, familia: null, bajo_minimos: false }),
      ]);
      variantes = v;
      original = JSON.stringify(v);
      existencias = e;
    } catch (e) {
      error = mensajeError(e);
    }
  });

  $effect(() => {
    activas = variantes.tallas.length > 0 || variantes.colores.length > 0;
  });

  export function cambiada(): boolean {
    return original !== "" && JSON.stringify(variantes) !== original;
  }

  /** Guarda las combinaciones; las existencias del artículo pasan a ser su suma. */
  export async function guardar() {
    variantes = await api.variantes.guardarDelArticulo(articuloId, $state.snapshot(variantes));
    original = JSON.stringify(variantes);
  }

  function ejes(lista: string[]): string[] {
    return lista.length ? lista : [""];
  }

  /** Una combinación por talla × color en uso, conservando las existencias ya escritas. */
  function recombinar() {
    const anteriores = variantes.combinaciones;
    const nuevas: Combinacion[] = [];
    for (const talla of ejes(variantes.tallas))
      for (const color of ejes(variantes.colores)) {
        const previa = anteriores.find((c) => c.talla === talla && c.color === color);
        nuevas.push(previa ?? { talla, color, existencias_iniciales: "0", existencias_minimas: "0" });
      }
    variantes.combinaciones = nuevas;
  }

  function alternar(lista: "tallas" | "colores", nombre: string) {
    const orden = (lista === "tallas" ? config.tallas : config.colores).map((x) => x.nombre);
    const actual = variantes[lista];
    const nueva = actual.includes(nombre) ? actual.filter((x) => x !== nombre) : [...actual, nombre];
    variantes[lista] = nueva.sort((a, b) => orden.indexOf(a) - orden.indexOf(b));
    recombinar();
  }

  function actuales(c: Combinacion): string {
    const fila = existencias.find((e) => e.talla === c.talla && e.color === c.color);
    return fila ? formatear(fila.existencias) : formatear(c.existencias_iniciales);
  }
</script>

{#if error}
  <p role="alert" class="mb-3 text-[13px] text-peligro">{error}</p>
{/if}

{#if config.usar_tallas}
  <fieldset class="seccion">
    <legend>Tallas en uso</legend>
    <div class="flex flex-wrap gap-1.5" role="group" aria-label="Tallas en uso">
      {#each config.tallas as talla (talla.nombre)}
        <button type="button" class="chip tabular-nums" aria-pressed={variantes.tallas.includes(talla.nombre)} onclick={() => alternar("tallas", talla.nombre)}>
          {talla.nombre}
        </button>
      {/each}
    </div>
  </fieldset>
{/if}

{#if config.usar_colores}
  <fieldset class="seccion">
    <legend>Colores en uso</legend>
    <div class="flex flex-wrap gap-1.5" role="group" aria-label="Colores en uso">
      {#each config.colores as color (color.nombre)}
        <button type="button" class="chip" aria-pressed={variantes.colores.includes(color.nombre)} onclick={() => alternar("colores", color.nombre)}>
          <MuestraColor {color} tamano={12} />
          {color.nombre}
        </button>
      {/each}
    </div>
  </fieldset>
{/if}

<fieldset class="seccion">
  <legend>Existencias por combinación</legend>
  {#if variantes.tallas.length || variantes.colores.length}
    <table class="w-full text-[13px]">
      <thead>
        <tr class="text-left text-[11px] font-semibold tracking-wide text-texto-2 uppercase">
          <th class="pb-1.5">Talla</th><th class="pb-1.5">Color</th><th class="w-32 pb-1.5">Iniciales</th><th class="w-32 pb-1.5">Mínimas</th><th class="w-24 pb-1.5 text-right">Actuales</th>
        </tr>
      </thead>
      <tbody>
        {#each variantes.combinaciones as c, i (`${c.talla}/${c.color}`)}
          <tr>
            <td class="py-1 pr-2">{c.talla || "Genérica"}</td>
            <td class="py-1 pr-2">{c.color || "Genérico"}</td>
            <td class="py-1 pr-2">
              <CampoDecimal id="combinacion-{i}-iniciales" etiquetaAccesible="Existencias iniciales de {c.talla} {c.color}" bind:valor={c.existencias_iniciales} />
            </td>
            <td class="py-1 pr-2">
              <CampoDecimal id="combinacion-{i}-minimas" etiquetaAccesible="Existencias mínimas de {c.talla} {c.color}" bind:valor={c.existencias_minimas} />
            </td>
            <td class="py-1 text-right font-medium tabular-nums">{actuales(c)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="mt-2 text-[12px] text-texto-2">
      Las existencias iniciales y mínimas del artículo pasan a ser la suma de las combinaciones. Se guarda con la ficha.
    </p>
  {:else}
    <p class="text-[13px] text-texto-2">
      El artículo no usa tallas ni colores (útil para portes, arreglos…). Marca las tallas o colores que tiene para
      llevar sus existencias por combinación.
    </p>
  {/if}
</fieldset>

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    height: 1.75rem;
    padding: 0 0.625rem;
    border: 1px solid var(--borde);
    border-radius: 0.375rem;
    background: var(--fondo);
    color: var(--texto-secundario);
    font-size: 12px;
    font-weight: 500;
  }
  .chip:hover {
    color: var(--texto);
  }
  .chip[aria-pressed="true"] {
    border-color: var(--acento);
    background: var(--acento-suave);
    color: var(--texto);
  }
</style>
