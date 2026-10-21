<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { sesion } from "../sesion.svelte";
  import type { ResumenEmpresa } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import AsistenteEmpresa from "./AsistenteEmpresa.svelte";
  import AsistenteImportacion from "../importacion/AsistenteImportacion.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialBienvenida } from "./tutorial";

  usarTutorial(tutorialBienvenida);

  // Sin empresa abierta: elegir una de las existentes (Intro o doble clic) o crear una nueva.

  let empresas = $state<ResumenEmpresa[]>([]);
  let activa = $state(0);
  let cargando = $state(true);
  let creando = $state(false);
  let importando = $state(false);
  let abriendo = $state(false);
  let error = $state<string | null>(null);
  let lista = $state<HTMLUListElement>();

  onMount(async () => {
    try {
      empresas = await api.empresas.listar();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cargando = false;
    }
    creando = empresas.length === 0;
    await tick();
    lista?.focus();
  });

  async function abrir(i: number = activa) {
    const empresa = empresas[i];
    if (!empresa || abriendo) return;
    abriendo = true;
    error = null;
    try {
      await sesion.abrir(empresa.codigo);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      abriendo = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (creando || importando || e.defaultPrevented || (e.target instanceof HTMLElement && e.target.closest("button"))) return;
    switch (e.key) {
      case "ArrowDown":
        activa = Math.min(empresas.length - 1, activa + 1);
        break;
      case "ArrowUp":
        activa = Math.max(0, activa - 1);
        break;
      case "Home":
        activa = 0;
        break;
      case "End":
        activa = empresas.length - 1;
        break;
      case "Enter":
        abrir();
        break;
      case "Insert":
        creando = true;
        break;
      default:
        return;
    }
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="grid h-screen place-items-center overflow-y-auto bg-fondo p-6 text-texto">
  <div class={["w-full", importando ? "max-w-3xl" : "max-w-2xl"]}>
    <div class="mb-6 flex items-center gap-3">
      <img src="/icon.svg" alt="" width="40" height="40" />
      <div>
        <h1 class="text-2xl font-semibold tracking-tight">Factora</h1>
        <p class="text-[13px] text-texto-2">
          {importando
            ? "Trae tus datos de FactuCont a una empresa nueva."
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
          oncancelar={async () => {
            importando = false;
            await tick();
            lista?.focus();
          }}
        />
      {:else if creando}
        <h2 class="mb-4 flex items-center gap-2 text-[15px] font-semibold">
          <Icono nombre="empresa" clase="text-acento" /> Nueva empresa
          <button type="button" class="boton boton-secundario ml-auto font-normal" onclick={() => (importando = true)} data-tutorial="asistente-importar">
            <Icono nombre="importar" /> Importar desde FactuCont
          </button>
        </h2>
        <AsistenteEmpresa
          oncancelar={empresas.length
            ? async () => {
                creando = false;
                await tick();
                lista?.focus();
              }
            : undefined}
        />
      {:else}
        <div class="mb-3 flex items-center">
          <h2 class="text-[15px] font-semibold">Empresas</h2>
          <button type="button" class="boton boton-secundario ml-auto" onclick={() => (importando = true)} data-tutorial="bienvenida-importar">
            <Icono nombre="importar" /> Importar desde FactuCont
          </button>
          <button type="button" class="boton boton-secundario ml-2" onclick={() => (creando = true)} data-tutorial="bienvenida-nueva">
            <Icono nombre="mas" /> Nueva empresa <kbd>Ins</kbd>
          </button>
        </div>
        {#if error}
          <p role="alert" class="mb-3 flex items-center gap-2 text-[13px] text-peligro"><Icono nombre="alerta" />{error}</p>
        {/if}
        <ul
          bind:this={lista}
          role="listbox"
          tabindex="0"
          aria-label="Empresas"
          aria-activedescendant={empresas[activa] ? `empresa-${empresas[activa].codigo}` : undefined}
          aria-busy={cargando}
          class="max-h-80 overflow-y-auto rounded-lg border border-borde focus:border-acento focus:outline-none"
          data-tutorial="bienvenida-lista"
        >
          {#each empresas as empresa, i (empresa.codigo)}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <li
              id="empresa-{empresa.codigo}"
              role="option"
              aria-selected={i === activa}
              class={["flex items-center gap-4 border-b border-borde/60 px-4 py-3 last:border-0", i === activa ? "bg-acento-suave" : "hover:bg-fondo"]}
              onclick={() => (activa = i)}
              ondblclick={() => abrir(i)}
            >
              <span class="grid size-9 place-items-center rounded-lg bg-fondo text-texto-2"><Icono nombre="empresa" /></span>
              <span class="min-w-0 flex-1">
                <span class="block truncate font-medium">{empresa.nombre}</span>
                <span class="text-[12px] text-texto-2 tabular-nums">{empresa.codigo} · {empresa.nif}</span>
              </span>
              {#if i === activa}<kbd>Intro</kbd>{/if}
            </li>
          {/each}
        </ul>
        <div class="mt-4 flex justify-end">
          <button type="button" class="boton boton-primario" disabled={abriendo || empresas.length === 0} onclick={() => abrir()} data-tutorial="bienvenida-abrir">
            {abriendo ? "Abriendo…" : "Abrir empresa"}
          </button>
        </div>
      {/if}
    </div>
  </div>
</div>
