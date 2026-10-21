<script lang="ts">
  import { formatearFecha, formatearImporte } from "../numeros";
  import { navegacion } from "../navegacion.svelte";
  import type { AvisoAlbaranes } from "../tipos";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialAvisoAlbaranes } from "./tutorial";

  // Aviso al abrir la empresa: albaranes sin facturar cuyo plazo legal de facturación está cerca
  // o ya ha pasado. La factura de las entregas de un mes a un empresario debe expedirse antes del
  // día 16 del mes siguiente (art. 11 del Reglamento de facturación). Solo informa: no cambia nada.

  let {
    aviso,
    ejemplo = false,
    oncerrar,
  }: {
    aviso: AvisoAlbaranes;
    /** Datos inventados del tutorial de Configuración. */
    ejemplo?: boolean;
    oncerrar: () => void;
  } = $props();

  usarTutorial(tutorialAvisoAlbaranes);

  const vencidos = $derived(aviso.albaranes.filter((a) => a.dias < 0).length);

  function plazo(dias: number): string {
    if (dias < 0) return dias === -1 ? "Venció ayer" : `Venció hace ${-dias} días`;
    if (dias === 0) return "Vence hoy";
    return dias === 1 ? "Vence mañana" : `Vence en ${dias} días`;
  }

  function verAlbaranes() {
    oncerrar();
    if (!ejemplo) navegacion.ir("albaranes");
  }
</script>

<Dialogo
  titulo="Albaranes por facturar"
  descripcion="La factura de las entregas de un mes a una empresa o profesional debe hacerse antes del día 16 del mes siguiente."
  ancho={600}
  {oncerrar}
>
  <div class="flex flex-col gap-3">
    <p class="text-[13px] leading-5" data-tutorial="aviso-albaranes-resumen">
      {#if ejemplo}<span class="font-semibold text-acento">Ejemplo · </span>{/if}
      {aviso.albaranes.length === 1 ? "Hay 1 albarán" : `Hay ${aviso.albaranes.length} albaranes`} sin facturar
      {#if vencidos > 0}
        y {vencidos === 1 ? "1 ya ha pasado" : `${vencidos} ya han pasado`} el plazo.
      {:else}
        cuyo plazo acaba en {aviso.dias === 1 ? "1 día" : `${aviso.dias} días`} o menos.
      {/if}
    </p>
    <div class="max-h-72 overflow-y-auto rounded-md border border-borde" data-tutorial="aviso-albaranes-lista">
      <table class="w-full text-[13px]">
        <thead class="sticky top-0 bg-fondo text-left text-[11px] font-semibold tracking-wide text-texto-2 uppercase">
          <tr>
            <th class="px-3 py-1.5 font-semibold">Albarán</th>
            <th class="px-3 py-1.5 font-semibold">Cliente</th>
            <th class="px-3 py-1.5 text-right font-semibold">Total</th>
            <th class="px-3 py-1.5 font-semibold">Facturar hasta</th>
          </tr>
        </thead>
        <tbody>
          {#each aviso.albaranes as a, i (`${a.numero}-${i}`)}
            <tr class="border-t border-borde">
              <td class="px-3 py-1.5 tabular-nums">
                {a.numero}
                <div class="text-[11px] text-texto-2">{formatearFecha(a.fecha)}</div>
              </td>
              <td class="max-w-48 truncate px-3 py-1.5" title={a.tercero}>{a.tercero}</td>
              <td class="px-3 py-1.5 text-right tabular-nums">{formatearImporte(a.total)}</td>
              <td class="px-3 py-1.5 tabular-nums">
                {formatearFecha(a.limite)}
                <div class="flex items-center gap-1 text-[11px] {a.dias < 0 ? 'text-peligro' : 'text-estado-pendiente'}">
                  {#if a.dias < 0}<Icono nombre="alerta" />{/if}
                  {plazo(a.dias)}
                </div>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="text-[12px] leading-5 text-texto-2">
      Si el cliente es un particular, la factura se hace en el momento de la entrega. Este aviso se configura en
      Configuración → «Avisar de albaranes sin facturar».
    </p>
  </div>
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cerrar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" onclick={verAlbaranes} data-tutorial="aviso-albaranes-ver">
      <Icono nombre="albaranes" /> Ver albaranes
    </button>
  {/snippet}
</Dialogo>
