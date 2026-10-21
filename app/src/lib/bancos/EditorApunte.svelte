<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { hoy } from "../formato";
  import { erroresFormulario } from "../formularios";
  import type { Apunte, Cuenta, DatosApunte } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoImporte from "../componentes/CampoImporte.svelte";
  import CampoSugerencias from "../componentes/CampoSugerencias.svelte";
  import Dialogo from "../componentes/DialogoModal.svelte";
  import Icono from "../componentes/Icono.svelte";
  import SelectorFecha from "../componentes/SelectorFecha.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEditorApunte } from "./tutorial";

  usarTutorial(tutorialEditorApunte);

  const CAMPOS = ["fecha", "concepto", "importe", "notas"] as const;

  /** `apunte` nulo = alta en `cuenta`. */
  let {
    cuenta,
    apunte,
    fechaPropuesta,
    onguardado,
    oncerrar,
  }: {
    cuenta: Cuenta;
    apunte: Apunte | null;
    fechaPropuesta?: string;
    onguardado: (a: Apunte) => void;
    oncerrar: () => void;
  } = $props();

  let fecha = $state<string | null>(null);
  let concepto = $state("");
  /** Importe sin signo; el signo lo da `cargo`. */
  let importe = $state("0");
  let cargo = $state(false);
  let notas = $state("");
  let conceptos = $state<string[]>([]);
  let errores = $state<Record<string, string>>({});
  let general = $state<string | null>(null);
  let guardando = $state(false);

  onMount(async () => {
    fecha = apunte?.fecha ?? fechaPropuesta ?? hoy();
    if (apunte) {
      concepto = apunte.concepto;
      cargo = apunte.importe.startsWith("-");
      importe = apunte.importe.replace(/^-/, "");
      notas = apunte.notas;
    }
    try {
      conceptos = await api.bancos.conceptos();
    } catch {
      conceptos = [];
    }
  });

  async function guardar() {
    if (guardando) return;
    guardando = true;
    general = null;
    errores = {};
    try {
      const datos: DatosApunte = {
        fecha: fecha ?? "",
        concepto,
        importe: cargo && !importe.startsWith("-") ? `-${importe}` : importe,
        documento_id: apunte?.documento_id ?? null,
        notas,
      };
      onguardado(apunte ? await api.bancos.actualizarApunte(apunte.id, datos) : await api.bancos.crearApunte(cuenta.id, datos));
    } catch (e) {
      const r = erroresFormulario(e, CAMPOS);
      errores = r.campos;
      general = r.general;
    } finally {
      guardando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      guardar();
    } else if (e.altKey && (e.key === "i" || e.key === "c")) {
      e.preventDefault();
      cargo = e.key === "c";
    }
  }
</script>

<Dialogo id="editor-apunte" titulo={apunte ? "Editar apunte" : "Nuevo apunte"} subtitulo={cuenta.nombre} {oncerrar} onteclado={teclado}>
  {#if general}
    <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" clase="mt-px" />
      <span>{general}</span>
    </div>
  {/if}
  <div class="grid grid-cols-6 gap-x-3 gap-y-3">
    <Campo id="apunte-fecha" etiqueta="Fecha" error={errores.fecha} clase="col-span-3">
      <SelectorFecha id="apunte-fecha" bind:valor={fecha} invalido={Boolean(errores.fecha)}
        describedby={errores.fecha ? "apunte-fecha-mensaje" : undefined} />
    </Campo>
    <div class="col-span-3 flex flex-col gap-1">
      <span id="apunte-tipo" class="text-[12px] font-medium text-texto-2">Movimiento</span>
      <div role="radiogroup" aria-labelledby="apunte-tipo" data-tutorial="bancos-apunte-tipo" class="flex h-8 rounded-md border border-borde bg-fondo p-0.5">
        {#each [{ v: false, t: "Ingreso", k: "Alt+I" }, { v: true, t: "Cargo", k: "Alt+C" }] as opcion (opcion.t)}
          <button
            type="button"
            role="radio"
            aria-checked={cargo === opcion.v}
            title="{opcion.t} ({opcion.k})"
            onclick={() => (cargo = opcion.v)}
            class={[
              "flex-1 rounded text-[13px] font-medium",
              cargo === opcion.v ? "bg-superficie shadow-sm ring-1 ring-borde" : "text-texto-2 hover:text-texto",
              cargo === opcion.v && (opcion.v ? "text-peligro" : "text-acento"),
            ]}
          >
            {opcion.t}
          </button>
        {/each}
      </div>
    </div>
    <Campo id="apunte-concepto" etiqueta="Concepto" error={errores.concepto} ayuda="Elige de la lista (↓) o escribe otro." clase="col-span-6">
      <CampoSugerencias id="apunte-concepto" bind:valor={concepto} sugerencias={conceptos} maxlength={36}
        invalido={Boolean(errores.concepto)} describedby="apunte-concepto-mensaje" />
    </Campo>
    <Campo id="apunte-importe" etiqueta="Importe" error={errores.importe} clase="col-span-3">
      <CampoImporte id="apunte-importe" etiqueta="Importe" negativos={false} bind:valor={importe}
        invalido={Boolean(errores.importe)} describedby={errores.importe ? "apunte-importe-mensaje" : undefined} />
    </Campo>
    {#if apunte?.documento_id}
      <div class="col-span-3 flex flex-col justify-end pb-1.5 text-[12px] text-texto-2">
        Enlazado con el documento nº {apunte.documento_id}
      </div>
    {/if}
    <Campo id="apunte-notas" etiqueta="Notas" error={errores.notas} clase="col-span-6">
      <input id="apunte-notas" class="entrada" autocomplete="off" bind:value={notas} />
    </Campo>
  </div>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar} data-tutorial="bancos-apunte-cancelar">Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={guardando} onclick={guardar} data-tutorial="bancos-apunte-guardar">
      {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
