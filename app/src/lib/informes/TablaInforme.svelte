<script lang="ts">
  import type { Informe } from "../tipos";

  // Tabla genérica de un listado o estadística: el backend da las filas ya formateadas; las
  // columnas numéricas van a la derecha y la fila de totales, fija al pie.

  let { informe }: { informe: Informe } = $props();
</script>

<table class="tabla w-full border-separate border-spacing-0 text-[13px]" aria-label={informe.titulo}>
  <thead>
    <tr>
      {#each informe.columnas as columna, i (i)}
        <th scope="col" class:derecha={columna.numerica}>{columna.titulo}</th>
      {/each}
    </tr>
  </thead>
  <tbody>
    {#each informe.filas as fila, f (f)}
      <tr>
        {#each fila as celda, i (i)}
          <td class:derecha={informe.columnas[i]?.numerica}>{celda}</td>
        {/each}
      </tr>
    {/each}
  </tbody>
  {#if informe.totales}
    <tfoot>
      <tr>
        {#each informe.totales as celda, i (i)}
          <td class:derecha={informe.columnas[i]?.numerica}>{celda}</td>
        {/each}
      </tr>
    </tfoot>
  {/if}
</table>

<style>
  .tabla th {
    position: sticky;
    top: 0;
    z-index: 1;
    height: 2.25rem;
    padding: 0 0.75rem;
    background: var(--superficie);
    border-bottom: 1px solid var(--borde);
    color: var(--texto-secundario);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-align: left;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .tabla td {
    height: 2rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    white-space: nowrap;
  }
  .tabla tbody tr:hover td {
    background: color-mix(in srgb, var(--fondo) 70%, var(--superficie));
  }
  .tabla tfoot td {
    position: sticky;
    bottom: 0;
    height: 2.25rem;
    border-top: 1px solid var(--borde);
    border-bottom: 0;
    background: var(--fondo);
    font-weight: 600;
  }
  .derecha {
    text-align: right !important;
    font-variant-numeric: tabular-nums;
  }
</style>
