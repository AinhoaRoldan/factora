<script lang="ts">
  import type { FormatoHoja } from "../tipos";

  // Vista previa de la primera hoja: huecos ya gastados (antes de «Empezar en»), los que se
  // imprimirán y los que quedan libres. Solo dibuja; el PDF lo compone el backend.

  let { formato, usadas }: { formato: FormatoHoja; usadas: number } = $props();

  const filas = $derived(Math.max(1, Math.min(40, Math.round(formato.filas))));
  const columnas = $derived(Math.max(1, Math.min(10, Math.round(formato.columnas))));
  const ancho = $derived((210 - formato.margen_izquierdo - formato.margen_derecho - formato.separacion_horizontal * (columnas - 1)) / columnas);
  const alto = $derived((297 - formato.margen_superior - formato.margen_inferior - formato.separacion_vertical * (filas - 1)) / filas);
  const porHoja = $derived(filas * columnas);
  const saltadas = $derived(Math.max(0, Math.min(porHoja - 1, Math.round(formato.primera) - 1)));
  const hojas = $derived(usadas > 0 ? Math.ceil((saltadas + usadas) / porHoja) : 0);
  const valida = $derived(ancho >= 10 && alto >= 10);

  function decimal(n: number): string {
    return (Math.round(n * 10) / 10).toLocaleString("es-ES");
  }
</script>

<figure class="flex flex-col items-center gap-2">
  <svg viewBox="-2 -2 214 301" class="h-56 rounded-sm bg-white shadow-sm ring-1 ring-borde" role="img"
    aria-label="Hoja A4 de {columnas} por {filas} etiquetas">
    <rect x="0" y="0" width="210" height="297" fill="#fff" />
    {#if valida}
      {#each Array.from({ length: porHoja }, (_, i) => i) as i (i)}
        {@const x = formato.margen_izquierdo + (i % columnas) * (ancho + formato.separacion_horizontal)}
        {@const y = formato.margen_superior + Math.floor(i / columnas) * (alto + formato.separacion_vertical)}
        <rect {x} {y} width={ancho} height={alto} rx="1.5"
          class={i < saltadas ? "gastada" : i < saltadas + usadas ? "impresa" : "libre"} />
      {/each}
    {/if}
  </svg>
  <figcaption class="text-center text-[12px] text-texto-2">
    {#if valida}
      Etiquetas de {decimal(ancho)} × {decimal(alto)} mm · {porHoja} por hoja{#if hojas > 0}{" · "}{hojas} {hojas === 1 ? "hoja" : "hojas"}{/if}
    {:else}
      <span class="text-peligro">Las etiquetas quedarían de menos de 10 mm.</span>
    {/if}
  </figcaption>
</figure>

<style>
  rect.libre {
    fill: #fff;
    stroke: #c9ccc8;
    stroke-width: 0.6;
  }
  rect.gastada {
    fill: #e9eae7;
    stroke: #c9ccc8;
    stroke-width: 0.6;
  }
  rect.impresa {
    fill: color-mix(in srgb, var(--acento) 22%, #fff);
    stroke: var(--acento);
    stroke-width: 0.8;
  }
</style>
