<script lang="ts">
  import * as api from "../api";
  import { avisos } from "../avisos.svelte";
  import { mensajeError } from "../errores";
  import type { PlantillaCorreo, TipoDocumento } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { TIPOS } from "../documentos/configuracion";

  // Correspondencia de formatos de correo: asunto y texto con que se envía cada tipo de documento.

  let { oncerrar }: { oncerrar: () => void } = $props();

  const CAMPOS = ["documento", "numero", "fecha", "total", "cliente", "empresa"];
  const opcionesTipo = (Object.values(TIPOS) as { tipo: TipoDocumento; titulo: string }[])
    .filter((t) => t.tipo !== "gasto")
    .map((t) => ({ valor: t.tipo, etiqueta: t.titulo }));

  let tipo = $state<TipoDocumento>("factura");
  let plantilla = $state<PlantillaCorreo | null>(null);
  let error = $state<string | null>(null);
  let ocupado = $state(false);

  $effect(() => {
    cargar(tipo);
  });

  async function cargar(t: TipoDocumento) {
    plantilla = null;
    try {
      plantilla = await api.correo.plantilla(t);
      error = null;
    } catch (e) {
      error = mensajeError(e);
    }
  }

  async function guardar(restablecer: boolean) {
    if (!plantilla || ocupado) return;
    ocupado = true;
    try {
      await api.correo.guardarPlantilla(tipo, restablecer ? null : $state.snapshot(plantilla));
      avisos.avisar(restablecer ? `Restablecido el correo de ${TIPOS[tipo].titulo.toLowerCase()}` : `Guardado el correo de ${TIPOS[tipo].titulo.toLowerCase()}`);
      await cargar(tipo);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      guardar(false);
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div onkeydown={teclado}>
  <Dialogo titulo="Plantillas de correo" descripcion="Asunto y texto con que se envía cada tipo de documento." ancho={640} {error} {oncerrar}>
    <div class="flex flex-col gap-3">
      <div class="flex items-center gap-3">
        <span id="plantilla-tipo-etiqueta" class="w-24 text-[12px] font-medium text-texto-2">Documento</span>
        <div class="w-56"><Selector id="plantilla-tipo" opciones={opcionesTipo} bind:valor={tipo} describedby="plantilla-tipo-etiqueta" /></div>
      </div>
      {#if plantilla}
        <Campo id="plantilla-asunto" etiqueta="Asunto">
          <input id="plantilla-asunto" class="entrada" autocomplete="off" bind:value={plantilla.asunto} />
        </Campo>
        <Campo id="plantilla-cuerpo" etiqueta="Mensaje">
          <textarea id="plantilla-cuerpo" class="entrada" rows="9" bind:value={plantilla.cuerpo}></textarea>
        </Campo>
      {/if}
      <p class="text-[12px] leading-5 text-texto-2" data-tutorial="correo-campos">
        Campos que se sustituyen:
        {#each CAMPOS as c, i (c)}{i > 0 ? " " : ""}<code class="rounded bg-fondo px-1 font-mono text-[11px] text-texto">{`{${c}}`}</code>{/each}
      </p>
    </div>
    {#snippet pie()}
      <button type="button" class="boton boton-secundario mr-auto" disabled={!plantilla || ocupado} onclick={() => guardar(true)}>Restablecer</button>
      <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cerrar <kbd>Esc</kbd></button>
      <button type="button" class="boton boton-primario" disabled={!plantilla || ocupado} onclick={() => guardar(false)}>Guardar <kbd>Ctrl+Intro</kbd></button>
    {/snippet}
  </Dialogo>
</div>
