<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { sesion } from "../sesion.svelte";
  import type { ResumenEmpresa } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import AsistenteEmpresa from "./AsistenteEmpresa.svelte";
  import SelectorEmpresa from "./SelectorEmpresa.svelte";
  import { guardarReciente } from "./busqueda";
  import AsistenteImportacion from "../importacion/AsistenteImportacion.svelte";
  import AsistenteCsvEmpresas from "../importacion/AsistenteCsvEmpresas.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialBienvenida } from "./tutorial";

  usarTutorial(tutorialBienvenida);

  // Sin empresa abierta: elegir una de las existentes (Intro o doble clic) o crear una nueva.

  let empresas = $state<ResumenEmpresa[]>([]);
  let cargando = $state(true);
  let creando = $state(false);
  let importando = $state(false);
  let importandoCsv = $state(false);
  let abriendo = $state(false);
  let elegida = $state<string | null>(null);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      empresas = await api.empresas.listar();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cargando = false;
    }
    creando = empresas.length === 0;
  });

  /** Tras importar empresas: vuelve a leer la lista. */
  async function recargar() {
    try {
      empresas = await api.empresas.listar();
    } catch (e) {
      error = mensajeError(e);
    }
  }

  async function abrir(codigo: string) {
    if (abriendo) return;
    abriendo = true;
    error = null;
    try {
      await sesion.abrir(codigo);
      guardarReciente(codigo);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      abriendo = false;
    }
  }

  /** Ins crea una empresa; el resto de teclas son del buscador. */
  function teclado(e: KeyboardEvent) {
    if (creando || importando || importandoCsv || e.defaultPrevented) return;
    if (e.key === "Insert") {
      e.preventDefault();
      creando = true;
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="grid h-screen place-items-center overflow-y-auto bg-fondo p-6 text-texto">
  <div class={["w-full", creando && !importando && !importandoCsv ? "max-w-2xl" : "max-w-3xl"]}>
    <div class="mb-6 flex items-center gap-3">
      <img src="/icon.svg" alt="" width="40" height="40" />
      <div>
        <h1 class="text-2xl font-semibold tracking-tight">Factora</h1>
        <p class="text-[13px] text-texto-2">
          {importando
            ? "Trae tus datos de FactuCont a una empresa nueva."
            : importandoCsv
              ? "Da de alta muchas empresas desde una hoja de cálculo."
              : creando
              ? "Crea la empresa con la que vas a facturar."
              : "Elige la empresa con la que vas a trabajar."}
        </p>
      </div>
    </div>

    <div class="rounded-xl border border-borde bg-superficie p-6 shadow-panel">
      {#if importando}
        <h2 class="mb-4 flex items-center gap-2 text-[15px] font-semibold"><Icono nombre="importar" clase="text-acento" /> Importar desde FactuCont</h2>
        <AsistenteImportacion
          onabrir={(codigo) => sesion.abrir(codigo)}
          oncambio={recargar}
          oncancelar={async () => {
            importando = false;
          }}
        />
      {:else if importandoCsv}
        <h2 class="mb-4 flex items-center gap-2 text-[15px] font-semibold"><Icono nombre="lista" clase="text-acento" /> Importar empresas desde un CSV</h2>
        <AsistenteCsvEmpresas
          oncambio={recargar}
          oncancelar={() => {
            importandoCsv = false;
            creando = empresas.length === 0;
          }}
        />
      {:else if creando}
        <h2 class="mb-4 flex flex-wrap items-center gap-2 text-[15px] font-semibold">
          <Icono nombre="empresa" clase="text-acento" /> <span class="mr-auto">Nueva empresa</span>
          <button type="button" class="boton boton-secundario font-normal" onclick={() => (importandoCsv = true)} data-tutorial="asistente-importar-csv">
            <Icono nombre="lista" /> Importar CSV
          </button>
          <button type="button" class="boton boton-secundario font-normal" onclick={() => (importando = true)} data-tutorial="asistente-importar">
            <Icono nombre="importar" /> Importar desde FactuCont
          </button>
        </h2>
        <AsistenteEmpresa
          oncancelar={empresas.length
            ? () => {
                creando = false;
              }
            : undefined}
        />
      {:else}
        <div class="mb-3 flex flex-wrap items-center gap-2">
          <h2 class="mr-auto text-[15px] font-semibold">Empresas</h2>
          <button type="button" class="boton boton-secundario" onclick={() => (importandoCsv = true)} data-tutorial="bienvenida-importar-csv">
            <Icono nombre="lista" /> Importar CSV
          </button>
          <button type="button" class="boton boton-secundario" onclick={() => (importando = true)} data-tutorial="bienvenida-importar">
            <Icono nombre="importar" /> Importar desde FactuCont
          </button>
          <button type="button" class="boton boton-secundario" onclick={() => (creando = true)} data-tutorial="bienvenida-nueva">
            <Icono nombre="mas" /> Nueva empresa <kbd>Ins</kbd>
          </button>
        </div>
        {#if error}
          <p role="alert" class="mb-3 flex items-center gap-2 text-[13px] text-peligro"><Icono nombre="alerta" />{error}</p>
        {/if}
        <div class="max-h-[60vh] overflow-hidden" aria-busy={cargando}>
          <SelectorEmpresa {empresas} ocupado={abriendo} altura="max-h-[42vh]" bind:elegida onabrir={abrir} />
        </div>
        <div class="mt-4 flex justify-end">
          <p class="mr-auto self-center text-[12px] text-texto-2" data-tutorial="bienvenida-ayuda">
            {abriendo ? "Abriendo…" : "Intro o doble clic abren la empresa marcada."}
          </p>
          <button type="button" class="boton boton-primario" disabled={abriendo || elegida === null} onclick={() => elegida && abrir(elegida)} data-tutorial="bienvenida-abrir">
            {abriendo ? "Abriendo…" : "Abrir empresa"}
          </button>
        </div>
      {/if}
    </div>
  </div>
</div>
