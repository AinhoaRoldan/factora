
<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import type { EstadoCierre, InformeCierre, ResumenEmpresa } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import BarraAvance from "../multiempresa/BarraAvance.svelte";
  import ElegirEmpresas from "../multiempresa/ElegirEmpresas.svelte";
  import { seguirAvance } from "../multiempresa/avance.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialCierreVarias } from "./tutorial";

  // «Cerrar el ejercicio en varias empresas»: se elige el año y las empresas, se ve qué pasaría con
  // cada una (no cambia nada) y solo después de confirmar se archiva: copia de seguridad y cierre,
  // sin borrar nada. Cada empresa da su resultado en el informe.

  let { oncerrar, onhecho }: { oncerrar: () => void; onhecho?: () => void } = $props();

  usarTutorial(tutorialCierreVarias);

  const ESTADOS: Record<EstadoCierre, { texto: string; clase: string }> = {
    archivable: { texto: "Se puede archivar", clase: "text-estado-emitida" },
    archivado: { texto: "Archivado", clase: "text-estado-cobrada" },
    ya_archivado: { texto: "Ya estaba archivado", clase: "text-texto-2" },
    no_archivable: { texto: "No se puede", clase: "text-estado-pendiente" },
    fallido: { texto: "Error", clase: "text-peligro" },
  };

  const anioActual = new Date().getFullYear();
  const ANIOS = Array.from({ length: 8 }, (_, i) => anioActual - i).map((a) => ({ valor: a, etiqueta: String(a) }));
  const avance = seguirAvance("cierre");

  let empresas = $state<ResumenEmpresa[]>([]);
  let elegidas = $state<string[]>([]);
  let ejercicio = $state(anioActual - 1);
  let avanzar = $state(true);
  let informe = $state<InformeCierre | null>(null);
  let confirmando = $state(false);
  let ocupado = $state(false);
  let botonSimular = $state<HTMLButtonElement>();
  let error = $state<string | null>(null);

  /** Lo que se ha pedido: la simulación solo vale mientras no cambie. */
  const peticion = $derived(`${ejercicio}|${avanzar}|${[...elegidas].sort().join(",")}`);
  let simuladaCon = $state("");
  const archivables = $derived(
    informe?.simulado && simuladaCon === peticion ? informe.empresas.filter((e) => e.estado === "archivable").length : 0,
  );

  onMount(async () => {
    try {
      empresas = await api.empresas.listar();
    } catch (e) {
      error = mensajeError(e);
    }
  });

  async function ejecutar(confirmar: boolean) {
    if (ocupado || elegidas.length === 0) return;
    ocupado = true;
    error = null;
    avance.reiniciar();
    try {
      const pedida = peticion;
      informe = await api.multiempresa.cerrarEjercicio({ ejercicio, empresas: elegidas, confirmar, avanzar_en_curso: avanzar });
      simuladaCon = confirmar ? "" : pedida;
      if (confirmar) onhecho?.();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
      confirmando = false;
      // Con el botón pulsado deshabilitado el foco caía al fondo y Esc dejaba de cerrar la ventana.
      await tick();
      botonSimular?.focus();
    }
  }
</script>

<Dialogo id="cierre-varias" titulo="Cerrar el ejercicio en varias empresas" ancho="max-w-3xl" {error} {oncerrar}>
  <div class="flex flex-col gap-4">
    <p class="text-[13px] text-texto-2">
      Archiva el ejercicio elegido en cada empresa: primero una copia de seguridad y después lo cierra, de modo que sus
      documentos ya no se pueden crear, modificar ni borrar. No se borra nada. Antes de archivar verás qué pasaría con cada una.
    </p>

    <div class="flex flex-wrap items-end gap-4">
      <Campo id="cierre-ejercicio" etiqueta="Ejercicio a cerrar" clase="w-32">
        <Selector id="cierre-ejercicio" opciones={ANIOS} bind:valor={ejercicio} />
      </Campo>
      <div data-tutorial="cierre-varias-avanzar">
        <Casilla
          id="cierre-avanzar"
          etiqueta="Pasar el ejercicio en curso al siguiente"
          descripcion="Un ejercicio en curso no se puede archivar: si es el que cierras, la empresa pasa al siguiente."
          bind:checked={avanzar}
        />
      </div>
    </div>

    <ElegirEmpresas id="cierre-empresas" etiqueta="Empresas en las que cerrar el ejercicio" {empresas} bind:elegidas altura="max-h-48" />

    {#if ocupado}<BarraAvance avance={avance.actual} texto={informe || confirmando ? "Archivando" : "Comprobando"} />{/if}

    {#if informe}
      <section class="flex flex-col gap-2" aria-live="polite" data-tutorial="cierre-varias-informe">
        <h3 class="text-[13px] font-semibold">
          {informe.simulado
            ? `Así quedaría el ejercicio ${informe.ejercicio} (todavía no se ha cambiado nada)`
            : `Resultado: ${informe.archivadas} archivadas${informe.fallidas ? `, ${informe.fallidas} con error` : ""}`}
        </h3>
        <div class="max-h-56 overflow-y-auto rounded-md border border-borde">
          <table class="u-listado" aria-label="Resultado por empresa">
            <colgroup><col class="w-56" /><col class="w-40" /><col /></colgroup>
            <thead><tr><th>Empresa</th><th>Estado</th><th>Detalle</th></tr></thead>
            <tbody>
              {#each informe.empresas as r (r.empresa.codigo)}
                <tr>
                  <td class="truncate" title={r.empresa.nombre}><span class="text-texto-2 tabular-nums">{r.empresa.codigo}</span> · {r.empresa.nombre}</td>
                  <td class={ESTADOS[r.estado].clase}>{ESTADOS[r.estado].texto}</td>
                  <td class="truncate text-texto-2" title={r.copia ?? r.motivo}>{r.copia ? `Copia: ${r.copia.split(/[\\/]/).pop()}` : r.motivo}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {/if}
  </div>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>{informe && !informe.simulado ? "Cerrar" : "Cancelar"} <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-secundario" disabled={ocupado || elegidas.length === 0} onclick={() => ejecutar(false)} data-tutorial="cierre-varias-simular" bind:this={botonSimular}>
      <Icono nombre="buscar" /> Ver qué pasaría
    </button>
    <button type="button" class="boton boton-primario" disabled={ocupado || archivables === 0} onclick={() => (confirmando = true)} data-tutorial="cierre-varias-archivar">
      <Icono nombre="archivar" /> Archivar{archivables ? ` ${archivables}` : ""}…
    </button>
  {/snippet}
</Dialogo>

{#if confirmando}
  <Confirmacion
    titulo="¿Archivar el ejercicio {ejercicio} en {archivables} {archivables === 1 ? 'empresa' : 'empresas'}?"
    mensaje="Se hará una copia de seguridad de cada una y el ejercicio quedará cerrado: sus documentos ya no se podrán crear, modificar ni borrar. Esto no se puede deshacer desde Factora."
    textoConfirmar={ocupado ? "Archivando…" : "Archivar"}
    {ocupado}
    {error}
    onconfirmar={() => ejecutar(true)}
    oncancelar={() => (confirmando = false)}
  />
{/if}
