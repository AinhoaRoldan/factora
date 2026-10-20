<script lang="ts">
  import type { Perceptor } from "../tipos";
  import { importe } from "./formato";

  let { perceptores, conClave = false }: { perceptores: Perceptor[]; conClave?: boolean } = $props();
</script>

{#if perceptores.length > 0}
  <div class="overflow-hidden rounded-lg border border-borde bg-superficie">
    <table class="tabla-fiscal">
      <thead>
        <tr>
          {#if conClave}<th class="w-14">Clave</th>{/if}
          <th class="w-28">NIF</th>
          <th>Perceptor</th>
          <th class="w-16 text-right">Docs.</th>
          <th class="w-28 text-right">Base</th>
          <th class="w-28 text-right">Retenciones</th>
        </tr>
      </thead>
      <tbody>
        {#each perceptores as p (p.renta + p.nif + p.nombre)}
          <tr>
            {#if conClave}<td>{p.clave}</td>{/if}
            <td class="tabular-nums">{p.nif}</td>
            <td>{p.nombre}</td>
            <td class="text-right tabular-nums">{p.documentos}</td>
            <td class="text-right tabular-nums">{importe(p.base)}</td>
            <td class="text-right tabular-nums">{importe(p.retenciones)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}
