<script lang="ts">
  import type { Component } from "svelte";
  import "./utilidades.css";
  import BarraAtajos, { type Atajo } from "../componentes/BarraAtajos.svelte";
  import Icono, { type NombreIcono } from "../componentes/Icono.svelte";
  import PanelBorrarRango from "./PanelBorrarRango.svelte";
  import PanelCodigosBarras from "./PanelCodigosBarras.svelte";
  import PanelCopias from "./PanelCopias.svelte";
  import PanelEjercicios from "./PanelEjercicios.svelte";
  import PanelOptimizar from "./PanelOptimizar.svelte";
  import PanelImportarFactuCont from "./PanelImportarFactuCont.svelte";
  import PanelImportarCsv from "./PanelImportarCsv.svelte";
  import PanelCertificados from "../certificados/PanelCertificados.svelte";
  import { enlaceCertificados } from "../certificados/avisoCaducidad.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialUtilidades } from "./tutorial";

  usarTutorial(tutorialUtilidades);

  // Utilidades de FactuCont repartidas por sus menús: Ficheros (copias, optimizar, importar),
  // Editar (borrar un rango de documentos) y Otros (suprimir ejercicio, códigos de barras).
  const PANELES: { id: string; nombre: string; icono: NombreIcono; panel: Component }[] = [
    { id: "copias", nombre: "Copias de seguridad", icono: "guardar", panel: PanelCopias },
    { id: "optimizar", nombre: "Optimizar", icono: "optimizar", panel: PanelOptimizar },
    { id: "ejercicios", nombre: "Ejercicios", icono: "archivar", panel: PanelEjercicios },
    { id: "borrar", nombre: "Borrar un rango", icono: "borrar", panel: PanelBorrarRango },
    { id: "codigos", nombre: "Códigos de barras", icono: "codigo_barras", panel: PanelCodigosBarras },
    { id: "importar", nombre: "Importar de FactuCont", icono: "importar", panel: PanelImportarFactuCont },
    { id: "csv", nombre: "Importar CSV", icono: "lista", panel: PanelImportarCsv },
    { id: "certificados", nombre: "Certificados", icono: "candado", panel: PanelCertificados },
  ];

  const atajos: Atajo[] = [
    { teclas: [`Ctrl+1…${PANELES.length}`], accion: "Cambiar de apartado" },
    { teclas: ["←", "→"], accion: "Apartado (en las pestañas)" },
    { teclas: ["F9"], accion: "Calculadora" },
  ];

  // Si se llega desde el aviso de caducidad de certificados, se abre ese apartado.
  let activo = $state(enlaceCertificados.filtro ? "certificados" : PANELES[0].id);
  let ultimaPeticion = enlaceCertificados.peticion;
  $effect(() => {
    if (enlaceCertificados.peticion === ultimaPeticion) return;
    ultimaPeticion = enlaceCertificados.peticion;
    activo = "certificados";
  });
  const Panel = $derived(PANELES.find((p) => p.id === activo)!.panel);

  function teclado(e: KeyboardEvent) {
    if (e.ctrlKey && /^[1-9]$/.test(e.key) && Number(e.key) <= PANELES.length) {
      e.preventDefault();
      activo = PANELES[Number(e.key) - 1].id;
      document.getElementById(`pestana-${activo}`)?.focus();
    }
  }

  function teclaPestana(e: KeyboardEvent) {
    const i = PANELES.findIndex((p) => p.id === activo);
    const siguiente = e.key === "ArrowRight" ? i + 1 : e.key === "ArrowLeft" ? i - 1 : null;
    if (siguiente === null) return;
    e.preventDefault();
    activo = PANELES[(siguiente + PANELES.length) % PANELES.length].id;
    document.getElementById(`pestana-${activo}`)?.focus();
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col">
  <header class="px-6 pt-5">
    <h1 class="text-xl font-semibold tracking-tight">Utilidades</h1>
    <div role="tablist" aria-label="Utilidades" tabindex="-1" class="mt-3 flex gap-1 border-b border-borde" onkeydown={teclaPestana} data-tutorial="utilidades-pestanas">
      {#each PANELES as p, i (p.id)}
        <button
          id="pestana-{p.id}"
          type="button"
          role="tab"
          aria-selected={p.id === activo}
          aria-controls="panel-utilidades"
          tabindex={p.id === activo ? 0 : -1}
          title="Ctrl+{i + 1}"
          onclick={() => (activo = p.id)}
          class={[
            "-mb-px flex h-9 items-center gap-2 border-b-2 px-3 text-[13px] font-medium",
            p.id === activo ? "border-acento text-texto" : "border-transparent text-texto-2 hover:text-texto",
          ]}
        >
          <Icono nombre={p.icono} tamano={15} clase={p.id === activo ? "text-acento" : ""} />
          {p.nombre}
        </button>
      {/each}
    </div>
  </header>
  <div id="panel-utilidades" role="tabpanel" aria-labelledby="pestana-{activo}" class="min-h-0 flex-1 overflow-y-auto px-6 py-5">
    {#key activo}
      <Panel />
    {/key}
  </div>
</div>

<BarraAtajos {atajos} />
