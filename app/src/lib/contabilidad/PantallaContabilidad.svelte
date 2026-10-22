<script lang="ts">
  import { fly } from "svelte/transition";
  import type { Periodo, PeriodoFiscal } from "../tipos";
  import BarraAtajos, { type Atajo } from "../componentes/BarraAtajos.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import Segmentos from "./Segmentos.svelte";
  import Vista130 from "./Vista130.svelte";
  import Vista303 from "./Vista303.svelte";
  import VistaBienes from "./VistaBienes.svelte";
  import VistaLibros from "./VistaLibros.svelte";
  import VistaResumenes from "./VistaResumenes.svelte";
  import VistaRetenciones from "./VistaRetenciones.svelte";
  import VistaUtilidades from "./VistaUtilidades.svelte";
  import VistaVariasEmpresas from "./VistaVariasEmpresas.svelte";
  import { NOMBRES_PERIODO } from "./formato";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialContabilidad } from "./tutorial";

  usarTutorial(tutorialContabilidad);

  type Pestana = "303" | "130" | "retenciones" | "libros" | "anuales" | "bienes" | "utilidades" | "varias";
  const PESTANAS: { id: Pestana; nombre: string; detalle: string; anual?: boolean }[] = [
    { id: "303", nombre: "IVA", detalle: "Modelo 303" },
    { id: "130", nombre: "IRPF", detalle: "Modelo 130" },
    { id: "retenciones", nombre: "Retenciones", detalle: "111 y 115" },
    { id: "libros", nombre: "Libros registro", detalle: "Emitidas y recibidas" },
    { id: "anuales", nombre: "Resúmenes anuales", detalle: "390, 347, 190, 180", anual: true },
    { id: "bienes", nombre: "Bienes de inversión", detalle: "Amortización", anual: true },
    { id: "utilidades", nombre: "Utilidades", detalle: "Reordenar, terceros" },
    { id: "varias", nombre: "Varias empresas", detalle: "Pendientes de todas" },
  ];

  const hoy = new Date();
  const anioActual = hoy.getFullYear();
  const EJERCICIOS = Array.from({ length: 8 }, (_, i) => anioActual + 1 - i).map((a) => ({ valor: a, etiqueta: String(a) }));
  const PERIODOS = (["1T", "2T", "3T", "4T", "0A"] as Periodo[]).map((p) => ({
    valor: p,
    etiqueta: p === "0A" ? "Año" : p,
    titulo: NOMBRES_PERIODO[p],
  }));

  // Por defecto, el trimestre que toca declarar: el anterior al actual.
  const trimestreAnterior = Math.floor(hoy.getMonth() / 3) - 1;
  let ejercicio = $state(trimestreAnterior < 0 ? anioActual - 1 : anioActual);
  let periodoElegido = $state<Periodo>((["1T", "2T", "3T", "4T"] as Periodo[])[(trimestreAnterior + 4) % 4]);
  let pestana = $state<Pestana>("303");
  let aviso = $state<string | null>(null);
  let temporizador: ReturnType<typeof setTimeout> | undefined;

  const periodo = $derived<PeriodoFiscal>({ ejercicio, periodo: periodoElegido });
  const actual = $derived(PESTANAS.find((p) => p.id === pestana)!);

  const atajos = $derived<Atajo[]>([
    { teclas: ["Ctrl+1…8"], accion: "Cambiar de apartado" },
    { teclas: ["Alt+←", "Alt+→"], accion: "Periodo anterior / siguiente" },
    ...(pestana === "bienes"
      ? [
          { teclas: ["Ins"], accion: "Nuevo bien" },
          { teclas: ["Intro"], accion: "Editar" },
          { teclas: ["Supr"], accion: "Borrar" },
          { teclas: ["↑", "↓"], accion: "Moverse" },
        ]
      : []),
  ]);

  function avisar(texto: string) {
    aviso = texto;
    clearTimeout(temporizador);
    temporizador = setTimeout(() => (aviso = null), 3500);
  }

  function moverPeriodo(paso: number) {
    const orden: Periodo[] = ["1T", "2T", "3T", "4T"];
    if (periodoElegido === "0A") {
      ejercicio += paso;
      return;
    }
    let i = orden.indexOf(periodoElegido) + paso;
    if (i < 0) {
      i = 3;
      ejercicio -= 1;
    } else if (i > 3) {
      i = 0;
      ejercicio += 1;
    }
    periodoElegido = orden[i];
  }

  function teclado(e: KeyboardEvent) {
    if (e.ctrlKey && /^[1-8]$/.test(e.key)) {
      e.preventDefault();
      pestana = PESTANAS[Number(e.key) - 1].id;
    } else if (e.altKey && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      e.preventDefault();
      moverPeriodo(e.key === "ArrowLeft" ? -1 : 1);
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col gap-4 px-6 pt-5 pb-4">
  <header class="flex flex-wrap items-center gap-3">
    <h1 class="text-xl font-semibold tracking-tight">Contabilidad</h1>
    <div class="ml-auto flex items-center gap-2" data-tutorial="contabilidad-periodo">
      <span id="etiqueta-ejercicio" class="text-[12px] font-medium text-texto-2">Ejercicio</span>
      <div class="w-24" data-tutorial="contabilidad-ejercicio">
        <Selector id="contabilidad-ejercicio" opciones={EJERCICIOS} bind:valor={ejercicio} describedby="etiqueta-ejercicio" />
      </div>
      <button
        type="button"
        class="grid size-8 place-items-center rounded-md text-texto-2 hover:bg-superficie hover:text-texto"
        title="Periodo anterior (Alt+←)"
        aria-label="Periodo anterior"
        onclick={() => moverPeriodo(-1)}
      >
        <Icono nombre="desplegar" clase="rotate-90" />
      </button>
      <div class={[actual.anual && "opacity-50"]} data-tutorial="contabilidad-trimestre" title={actual.anual ? "Este apartado es anual" : undefined}>
        <Segmentos id="contabilidad-periodo" etiqueta="Periodo" opciones={PERIODOS} bind:valor={periodoElegido} />
      </div>
      <button
        type="button"
        class="grid size-8 place-items-center rounded-md text-texto-2 hover:bg-superficie hover:text-texto"
        title="Periodo siguiente (Alt+→)"
        aria-label="Periodo siguiente"
        onclick={() => moverPeriodo(1)}
      >
        <Icono nombre="desplegar" clase="-rotate-90" />
      </button>
    </div>
  </header>

  <div role="tablist" aria-label="Apartados de contabilidad" class="flex gap-1 border-b border-borde" data-tutorial="contabilidad-pestanas">
    {#each PESTANAS as p, i (p.id)}
      <button
        type="button"
        role="tab"
        id="pestana-{p.id}"
        aria-selected={pestana === p.id}
        aria-controls="panel-contabilidad"
        title="{p.detalle} (Ctrl+{i + 1})"
        onclick={() => (pestana = p.id)}
        class={[
          "-mb-px flex flex-col items-start border-b-2 px-3 pt-1 pb-2 text-left",
          pestana === p.id ? "border-acento text-texto" : "border-transparent text-texto-2 hover:text-texto",
        ]}
      >
        <span class="text-[13px] font-medium">{p.nombre}</span>
        <span class="text-[11px] text-texto-2">{p.detalle}</span>
      </button>
    {/each}
  </div>

  <div
    id="panel-contabilidad"
    role="tabpanel"
    aria-labelledby="pestana-{pestana}"
    class="flex min-h-0 flex-1 flex-col overflow-y-auto pr-1"
  >
    {#if pestana === "303"}
      <Vista303 {periodo} onaviso={avisar} />
    {:else if pestana === "130"}
      <Vista130 {periodo} onaviso={avisar} />
    {:else if pestana === "retenciones"}
      <VistaRetenciones {periodo} onaviso={avisar} />
    {:else if pestana === "libros"}
      <VistaLibros {periodo} onaviso={avisar} />
    {:else if pestana === "anuales"}
      <VistaResumenes {ejercicio} onaviso={avisar} />
    {:else if pestana === "bienes"}
      <VistaBienes {ejercicio} onaviso={avisar} />
    {:else if pestana === "varias"}
      <VistaVariasEmpresas {periodo} onaviso={avisar} />
    {:else}
      <VistaUtilidades {periodo} onaviso={avisar} />
    {/if}
  </div>

  <p class="text-[11px] text-texto-2" data-tutorial="contabilidad-aviso">
    Cálculo orientativo para preparar las declaraciones; Factora no presenta modelos ante la AEAT (genera los ficheros
    para presentarlos tú en su Sede). Revisa los datos antes de presentarlos.
  </p>
</div>

<BarraAtajos {atajos} />

{#if aviso}
  <div
    role="status"
    transition:fly={{ y: 8, duration: 150 }}
    class="fixed right-6 bottom-12 z-20 flex max-w-xl items-center gap-2 rounded-md border border-borde bg-superficie px-3 py-2 text-[13px] shadow-panel"
  >
    <Icono nombre="hecho" clase="text-acento" />
    {aviso}
  </div>
{/if}

<style>
  /* Tablas de libros, modelos y bienes (las comparten todas las vistas de contabilidad). */
  :global(.tabla-fiscal) {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
    font-size: 13px;
  }
  :global(.tabla-fiscal th) {
    position: sticky;
    top: 0;
    z-index: 1;
    height: 2.125rem;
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
  :global(.tabla-fiscal th.text-right) {
    text-align: right;
  }
  :global(.tabla-fiscal td) {
    height: 2rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 22rem;
  }
  :global(.tabla-fiscal tfoot td) {
    position: sticky;
    bottom: 0;
    background: var(--superficie);
    border-top: 1px solid var(--borde);
    border-bottom: 0;
    font-weight: 600;
  }
  :global(.tabla-fiscal tbody tr:hover td) {
    background: color-mix(in srgb, var(--fondo) 70%, var(--superficie));
  }
  :global(.tabla-fiscal tbody tr[aria-selected="true"] td) {
    background: var(--acento-suave);
  }
  :global(.tabla-fiscal .etiqueta) {
    margin-left: 0.375rem;
    padding: 0 0.3rem;
    border: 1px solid var(--borde);
    border-radius: 0.25rem;
    color: var(--texto-secundario);
    font-size: 10px;
    text-transform: uppercase;
  }
</style>
