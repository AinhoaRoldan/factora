<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { ariaCampo, enfocarPrimerError, repartirErrores } from "../formulario";
  import { datosAgenteVacios, type Agente, type CampoAgente, type DatosAgente } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoDecimal from "../componentes/CampoDecimal.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import PanelEditor from "../componentes/PanelEditor.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEditorAgente } from "./tutorial";

  usarTutorial(tutorialEditorAgente);

  /** `id` nulo = alta de un agente nuevo. */
  let {
    id,
    onguardado,
    oncerrar,
  }: { id: number | null; onguardado: (agente: Agente) => void; oncerrar: () => void } = $props();

  let datos = $state<DatosAgente>(datosAgenteVacios());
  let rutas = $state<string[]>([]);
  let errores = $state<Partial<Record<CampoAgente, string>>>({});
  let errorGeneral = $state<string | null>(null);
  let cargando = $state(true);
  let guardando = $state(false);
  let formulario = $state<HTMLFormElement>();

  /** Rutas de la empresa más las que tenga asignadas el agente aunque ya no estén en la lista. */
  const todasLasRutas = $derived([...new Set([...rutas, ...datos.rutas])]);

  onMount(async () => {
    try {
      rutas = await api.listas.obtener("rutas");
      if (id === null) {
        const codigo = await api.agentes.siguienteCodigo();
        if (!datos.codigo) datos.codigo = codigo;
      } else {
        const { id: _, ...guardados } = await api.agentes.obtener(id);
        datos = guardados;
      }
    } catch (e) {
      errorGeneral = mensajeError(e);
    } finally {
      cargando = false;
    }
    await tick();
    document.getElementById("agente-nombre")?.focus();
  });

  function esCampo(campo: string): campo is CampoAgente {
    return campo in datos;
  }

  function limpiar(campo: CampoAgente) {
    if (errores[campo]) delete errores[campo];
  }

  const aria = (campo: CampoAgente) => ariaCampo("agente", campo, errores[campo]);

  function alternarRuta(ruta: string, marcada: boolean) {
    datos.rutas = marcada ? [...datos.rutas, ruta] : datos.rutas.filter((r) => r !== ruta);
  }

  async function guardar() {
    if (guardando || cargando) return;
    guardando = true;
    errores = {};
    errorGeneral = null;
    try {
      const enviados = $state.snapshot(datos);
      onguardado(id === null ? await api.agentes.crear(enviados) : await api.agentes.actualizar(id, enviados));
    } catch (e) {
      const { campos, general } = repartirErrores(e, esCampo);
      errores = campos;
      errorGeneral = general;
      await enfocarPrimerError(formulario);
    } finally {
      guardando = false;
    }
  }
</script>

<PanelEditor
  titulo={id === null ? "Nuevo agente" : "Editar agente"}
  subtitulo={id !== null ? datos.codigo : undefined}
  ancho={520}
  {errorGeneral}
  {cargando}
  {guardando}
  bind:formulario
  onguardar={guardar}
  {oncerrar}
>
  <fieldset class="seccion">
    <legend>Agente o vendedor</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="agente-codigo" etiqueta="Código" error={errores.codigo} clase="col-span-2">
        <input id="agente-codigo" class="entrada tabular-nums" maxlength="10" autocomplete="off" bind:value={datos.codigo} oninput={() => limpiar("codigo")} {...aria("codigo")} />
      </Campo>
      <Campo id="agente-nombre" etiqueta="Nombre" error={errores.nombre} clase="col-span-4">
        <input id="agente-nombre" class="entrada" autocomplete="off" bind:value={datos.nombre} oninput={() => limpiar("nombre")} {...aria("nombre")} />
      </Campo>
      <Campo id="agente-comision" etiqueta="Comisión" error={errores.comision} clase="col-span-2">
        <CampoDecimal id="agente-comision" bind:valor={datos.comision} sufijo="%" invalido={Boolean(errores.comision)} oncambio={() => limpiar("comision")} />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion" data-tutorial="agente-rutas">
    <legend>Rutas que atiende</legend>
    {#if todasLasRutas.length === 0}
      <p class="text-[13px] text-texto-2">No hay rutas. Créalas en «Listas».</p>
    {:else}
      <div class="grid grid-cols-2 gap-x-3 gap-y-2.5">
        {#each todasLasRutas as ruta, i (ruta)}
          <Casilla
            id="agente-ruta-{i}"
            etiqueta={ruta}
            bind:checked={() => datos.rutas.includes(ruta), (marcada) => alternarRuta(ruta, marcada)}
          />
        {/each}
      </div>
    {/if}
  </fieldset>

  <fieldset class="seccion">
    <legend>Notas</legend>
    <Campo id="agente-notas" etiqueta="Observaciones internas" error={errores.notas}>
      <textarea id="agente-notas" class="entrada" rows="3" bind:value={datos.notas} {...aria("notas")}></textarea>
    </Campo>
  </fieldset>
</PanelEditor>
