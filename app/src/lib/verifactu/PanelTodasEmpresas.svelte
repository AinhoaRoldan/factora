<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { formatearFechaHora } from "../numeros";
  import { sesion } from "../sesion.svelte";
  import type { ResumenEnvioEmpresa } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { guardarReciente } from "../empresas/busqueda";
  import { COLOR_TONO } from "./envio";
  import { contarProblemas, filtrarFilas, ordenarFilas, textoCertificado, textoEnvioEmpresa, ultimaRespuesta, type ClaveOrden } from "./todasEmpresas";
  import { vistaInicial } from "./vista.svelte";

  // «Todas las empresas»: cómo va el envío a la AEAT (pruebas) de cada empresa de la gestoría, con
  // buscador, filtro de problemas y orden. Solo consulta: no envía nada. «Abrir» cambia a esa empresa
  // y la deja en su pantalla de envío.

  const PERIODO = 30_000;

  let filas = $state<ResumenEnvioEmpresa[]>([]);
  let cargando = $state(true);
  let actualizando = $state(false);
  let error = $state<string | null>(null);
  let texto = $state("");
  let soloProblemas = $state(false);
  let orden = $state<ClaveOrden>("problemas");
  let ascendente = $state(false);
  let abriendo = $state<string | null>(null);
  let entrada = $state<HTMLInputElement>();
  let temporizador: ReturnType<typeof setInterval> | undefined;

  const visibles = $derived(ordenarFilas(filtrarFilas(filas, texto, soloProblemas), orden, ascendente));
  const conProblemas = $derived(contarProblemas(filas));

  onMount(() => {
    cargar();
    entrada?.focus();
    temporizador = setInterval(() => cargar(true), PERIODO);
  });
  onDestroy(() => clearInterval(temporizador));

  async function cargar(silencioso = false) {
    if (actualizando) return;
    actualizando = true;
    try {
      filas = await api.verifactu.todasEmpresas();
      error = null;
    } catch (e) {
      if (!silencioso) error = mensajeError(e);
    } finally {
      cargando = false;
      actualizando = false;
    }
  }

  function ordenarPor(clave: ClaveOrden) {
    if (orden === clave) ascendente = !ascendente;
    else {
      orden = clave;
      // Los números y los problemas, de más a menos; los nombres, de la A a la Z.
      ascendente = clave === "empresa" || clave === "codigo";
    }
  }

  const sentido = (clave: ClaveOrden) => (orden !== clave ? "none" : ascendente ? "ascending" : "descending");

  async function abrir(codigo: string) {
    if (abriendo || codigo === sesion.empresa?.codigo) return;
    abriendo = codigo;
    error = null;
    try {
      vistaInicial.pedir("envio");
      await sesion.abrir(codigo);
      guardarReciente(codigo);
    } catch (e) {
      error = mensajeError(e);
      abriendo = null;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && visibles.length > 0) {
      e.preventDefault();
      abrir(visibles[0].codigo);
    } else if (e.key === "Escape" && texto !== "") {
      e.preventDefault();
      e.stopPropagation();
      texto = "";
    }
  }
</script>

{#snippet orden_boton(clave: ClaveOrden, etiqueta: string)}
  <button type="button" class="orden" onclick={() => ordenarPor(clave)}>
    {etiqueta}{#if orden === clave}<span aria-hidden="true">{ascendente ? " ▲" : " ▼"}</span>{/if}
  </button>
{/snippet}

<div class="flex min-h-0 flex-1 flex-col gap-3">
  <div class="flex flex-wrap items-center gap-3">
    <div class="relative w-80" data-tutorial="todas-buscar">
      <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-texto-2" />
      <input
        bind:this={entrada}
        bind:value={texto}
        onkeydown={teclado}
        type="text"
        aria-label="Buscar empresa por nombre, código o NIF"
        placeholder="Buscar por nombre, código o NIF…"
        autocomplete="off"
        spellcheck="false"
        class="entrada pl-9"
      />
    </div>
    <div data-tutorial="todas-filtro">
      <Casilla id="todas-solo-problemas" etiqueta="Solo con problemas" bind:checked={soloProblemas} />
    </div>
    <p class="text-[12px] text-texto-2" role="status" aria-live="polite" data-tutorial="todas-recuento">
      {#if !cargando}
        {visibles.length} de {filas.length} {filas.length === 1 ? "empresa" : "empresas"} ·
        <span class={conProblemas > 0 ? "font-medium text-peligro" : ""}>{conProblemas} con problemas</span>
      {/if}
    </p>
    <button type="button" class="boton boton-secundario ml-auto" disabled={actualizando} onclick={() => cargar()} data-tutorial="todas-actualizar">
      <Icono nombre="restaurar" /> {actualizando ? "Actualizando…" : "Actualizar"}
    </button>
  </div>

  {#if error}
    <div role="alert" class="flex items-center gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />{error}
    </div>
  {/if}

  <div class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-borde bg-superficie">
    <div class="min-h-0 flex-1 overflow-auto" data-tutorial="todas-tabla">
      <table class="tabla w-full table-fixed border-separate border-spacing-0 text-[13px]" aria-label="Envío a la AEAT de todas las empresas">
        <colgroup><col /><col class="w-28" /><col class="w-28" /><col class="w-56" /><col class="w-40" /><col class="w-48" /><col class="w-28" /></colgroup>
        <thead>
          <tr>
            <th scope="col" aria-sort={sentido("empresa")} data-tutorial="todas-col-empresa">{@render orden_boton("empresa", "Empresa")}</th>
            <th scope="col" aria-sort={sentido("pendientes")} class="text-right" data-tutorial="todas-col-pendientes">{@render orden_boton("pendientes", "Pendientes")}</th>
            <th scope="col" aria-sort={sentido("por_subsanar")} class="text-right" data-tutorial="todas-col-subsanar">{@render orden_boton("por_subsanar", "Por corregir")}</th>
            <th scope="col" aria-sort={sentido("problemas")} data-tutorial="todas-col-envio">{@render orden_boton("problemas", "Envío")}</th>
            <th scope="col" data-tutorial="todas-col-certificado">Certificado</th>
            <th scope="col" data-tutorial="todas-col-respuesta">Última respuesta</th>
            <th scope="col"><span class="sr-only">Abrir</span></th>
          </tr>
        </thead>
        <tbody>
          {#each visibles as f (f.codigo)}
            {@const envio = textoEnvioEmpresa(f)}
            {@const cert = textoCertificado(f.certificado)}
            {@const respuesta = ultimaRespuesta(f)}
            {@const abierta = f.codigo === sesion.empresa?.codigo}
            <tr id="empresa-envio-{f.codigo}" class:con-problemas={f.con_problemas} ondblclick={() => abrir(f.codigo)}>
              <td>
                <span class="block truncate font-medium" title={f.nombre}>{f.nombre}</span>
                <span class="text-[12px] text-texto-2 tabular-nums">{f.codigo} · {f.nif}{#if f.representante} · representada por {f.representante.nombre}{/if}</span>
              </td>
              <td class="text-right tabular-nums">{f.pendientes}</td>
              <td class={["text-right tabular-nums", f.por_subsanar > 0 && "font-medium text-peligro"]}>{f.por_subsanar}</td>
              <td title={f.error ?? (f.decision?.tipo === "bloqueado" ? f.decision.motivo : (f.ultimo_error ?? ""))}>
                <span class="chip" style:--color={COLOR_TONO[envio.tono]}><span class="punto" aria-hidden="true"></span>{envio.texto}</span>
              </td>
              <td title={f.titular_certificado ?? ""}>
                <span class="chip" style:--color={COLOR_TONO[cert.tono]}><span class="punto" aria-hidden="true"></span>{cert.texto}</span>
              </td>
              <td title={respuesta ? (f.ultima_respuesta?.error ?? "") : "Todavía no ha enviado nada"}>
                {#if respuesta}
                  <span class="block tabular-nums text-texto-2">{formatearFechaHora(respuesta.fecha)}</span>
                  <span class="chip" style:--color={COLOR_TONO[respuesta.tono]}><span class="punto" aria-hidden="true"></span>{respuesta.texto}</span>
                {:else}
                  <span class="text-texto-2">–</span>
                {/if}
              </td>
              <td class="text-right">
                {#if abierta}
                  <span class="text-[12px] text-acento">Abierta</span>
                {:else}
                  <button type="button" class="boton boton-secundario" disabled={abriendo !== null} onclick={() => abrir(f.codigo)} data-tutorial="todas-abrir">
                    {abriendo === f.codigo ? "Abriendo…" : "Abrir"}
                  </button>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if cargando}
        <p class="px-6 py-10 text-center text-[13px] text-texto-2">Mirando cómo va cada empresa…</p>
      {:else if visibles.length === 0}
        <div class="flex flex-col items-center px-6 py-14 text-center text-texto-2">
          <Icono nombre="empresa" tamano={22} />
          <p class="mt-2 font-medium text-texto">
            {filas.length === 0 ? "No hay empresas" : soloProblemas && texto.trim() === "" ? "Ninguna empresa tiene problemas" : "Ninguna empresa coincide"}
          </p>
          {#if filas.length > 0 && (soloProblemas || texto.trim() !== "")}
            <p class="mt-1 text-[13px]">Cambia la búsqueda o quita el filtro «Solo con problemas».</p>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .tabla th {
    position: sticky;
    top: 0;
    z-index: 1;
    height: 2.25rem;
    padding: 0 0.75rem;
    background: var(--superficie);
    border-bottom: 1px solid var(--borde);
    color: var(--texto-secundario);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-align: left;
    text-transform: uppercase;
  }
  .tabla th.text-right {
    text-align: right;
  }
  .orden {
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    color: inherit;
    cursor: default;
  }
  .orden:hover {
    color: var(--texto);
  }
  .tabla td {
    height: 2.75rem;
    padding: 0.25rem 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tabla tr.con-problemas td {
    background: color-mix(in srgb, var(--peligro-suave) 55%, transparent);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    height: 1.375rem;
    padding: 0 0.5rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--color) 13%, transparent);
    font-size: 12px;
  }
  .punto {
    width: 0.4375rem;
    height: 0.4375rem;
    border-radius: 999px;
    background: var(--color);
  }
</style>
