<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import * as api from "../api";
  import { avisos } from "../avisos.svelte";
  import { mensajeError } from "../errores";
    import { formatearFecha, formatearFechaHora, formatearImporte } from "../numeros";
  import { sesion } from "../sesion.svelte";
  import type { QrVerifactu, RegistroFacturacion, SituacionRegistro } from "../tipos";
  import "../utilidades/utilidades.css";
  import BarraAtajos from "../componentes/BarraAtajos.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import { ejercicioCompleto, FILTROS_ESTADO, filtroRegistros, hayFiltro, POR_PAGINA, textoRecuento, type FiltroEstado } from "./filtro";
  import DialogoQr from "../salida/DialogoQr.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialVerifactu } from "./tutorial";
  import PanelEnvioAeat from "./PanelEnvioAeat.svelte";
  import PanelTodasEmpresas from "./PanelTodasEmpresas.svelte";
  import { vistaInicial, type VistaVerifactu } from "./vista.svelte";
  import PanelDeclaracion from "./PanelDeclaracion.svelte";
  import { COLOR_TONO, estadoRegistro, situacionesPorRegistro, textoErrorRegistro } from "./envio";

  // Registros de facturación Veri*factu: la cadena de altas y anulaciones con su huella, la
  // verificación de la cadena, el QR de cada factura y el envío a la AEAT (solo pruebas).

  const VISTAS: { valor: VistaVerifactu; etiqueta: string }[] = [
    { valor: "registros", etiqueta: "Registros" },
    { valor: "envio", etiqueta: "Envío a la AEAT" },
    { valor: "empresas", etiqueta: "Todas las empresas" },
    { valor: "declaracion", etiqueta: "Declaración responsable" },
  ];
  // Al abrir otra empresa desde «Todas las empresas» se entra directamente en su envío.
  let vista = $state<VistaVerifactu>(vistaInicial.tomar());
  let situaciones = $state<Map<number, SituacionRegistro>>(new Map());

  // Por omisión, el ejercicio de la empresa: el histórico entero crece con cada factura.
  const ejercicio = ejercicioCompleto(sesion.empresa?.ejercicio);
  let desde = $state<string | null>(ejercicio.desde);
  let hasta = $state<string | null>(ejercicio.hasta);
  let texto = $state("");
  let estadoFiltro = $state<FiltroEstado>("todos");
  let registros = $state<RegistroFacturacion[]>([]);
  /** Registros que cumplen el filtro (puede haber más que los cargados). */
  let total = $state(0);
  let cargandoMas = $state(false);
  /** Para descartar la respuesta de una consulta que ya no es la última. */
  let consulta = 0;
  let temporizador: ReturnType<typeof setTimeout> | undefined;
  let seleccionado = $state<number | null>(null);
  let cargando = $state(true);
  let error = $state<string | null>(null);
  /** `null` = sin verificar; lista vacía = cadena íntegra. */
  let alterados = $state<number[] | null>(null);
  let verificando = $state(false);
  let qr = $state<QrVerifactu | null>(null);
  let tabla = $state<HTMLTableElement>();

  usarTutorial(tutorialVerifactu);

  const indice = $derived(registros.findIndex((r) => r.id === seleccionado));
  const actual = $derived(indice >= 0 ? registros[indice] : null);

  onMount(async () => {
    await cargar();
    tabla?.focus();
  });
  onDestroy(() => clearTimeout(temporizador));

  function filtroActual(desplazamiento: number) {
    return filtroRegistros({ desde, hasta, texto, estado: estadoFiltro }, POR_PAGINA, desplazamiento);
  }

  /** Vuelve a la primera página con el filtro actual (la selección se mantiene si sigue en la lista). */
  async function cargar() {
    clearTimeout(temporizador);
    const esta = ++consulta;
    try {
      const pagina = await api.verifactu.buscarRegistros(filtroActual(0));
      if (esta !== consulta) return;
      registros = pagina.registros;
      total = pagina.total;
      situaciones = situacionesPorRegistro(pagina.situaciones);
      error = null;
      if (!registros.some((r) => r.id === seleccionado)) seleccionado = registros[0]?.id ?? null;
      await tick();
      if (seleccionado !== null) document.getElementById(`registro-${seleccionado}`)?.scrollIntoView({ block: "nearest" });
    } catch (e) {
      if (esta === consulta) error = mensajeError(e);
    } finally {
      if (esta === consulta) cargando = false;
    }
  }

  /** Mientras se teclea en el buscador: espera un momento para no consultar con cada letra. */
  function buscar() {
    clearTimeout(temporizador);
    temporizador = setTimeout(cargar, 250);
  }

  /** Añade la página siguiente (más antiguos) a la lista. */
  async function verMas() {
    if (cargandoMas || registros.length >= total) return;
    cargandoMas = true;
    const esta = consulta;
    try {
      const pagina = await api.verifactu.buscarRegistros(filtroActual(registros.length));
      if (esta !== consulta) return;
      const vistos = new Set(registros.map((r) => r.id));
      registros = [...registros, ...pagina.registros.filter((r) => !vistos.has(r.id))];
      total = pagina.total;
      for (const s of pagina.situaciones) situaciones.set(s.registro_id, s);
      situaciones = new Map(situaciones);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cargandoMas = false;
    }
  }

  /** Quita el filtro de texto y de estado (las fechas se quedan en el ejercicio). */
  function limpiar() {
    texto = "";
    estadoFiltro = "todos";
    cargar();
  }

  async function verificar() {
    if (verificando) return;
    verificando = true;
    try {
      alterados = await api.verifactu.verificar();
      error = null;
    } catch (e) {
      error = mensajeError(e);
    } finally {
      verificando = false;
    }
  }

  async function verQr() {
    if (!actual) return;
    try {
      qr = await api.verifactu.qr(actual.documento_id);
      if (!qr) avisos.avisar("Esta factura no tiene registro de alta");
    } catch (e) {
      error = mensajeError(e);
    }
  }

  /** Huella abreviada: 10 primeros y 6 últimos caracteres. */
  function abreviar(huella: string): string {
    return huella.length > 20 ? `${huella.slice(0, 10)}…${huella.slice(-6)}` : huella;
  }

  function seleccionar(i: number) {
    if (registros.length === 0) return;
    // Al pasar de la última cargada, trae las siguientes.
    if (i >= registros.length) verMas();
    seleccionado = registros[Math.max(0, Math.min(registros.length - 1, i))].id;
    tick().then(() => document.getElementById(`registro-${seleccionado}`)?.scrollIntoView({ block: "nearest" }));
  }

  function teclado(e: KeyboardEvent) {
    if (vista !== "registros" || qr || e.defaultPrevented) return;
    if (e.key === "F5") {
      e.preventDefault();
      verificar();
      return;
    }
    if (e.target !== tabla) return;
    if (e.key === "ArrowDown") seleccionar(indice + 1);
    else if (e.key === "ArrowUp") seleccionar(indice - 1);
    else if (e.key === "Home") seleccionar(0);
    else if (e.key === "End") seleccionar(registros.length - 1);
    else if (e.key === "PageDown") seleccionar(indice + 10);
    else if (e.key === "PageUp") seleccionar(indice - 10);
    else if (e.key === "Enter") verQr();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col gap-3 px-6 pt-5 pb-4">
  <header class="flex items-center gap-3">
    <h1 class="text-xl font-semibold tracking-tight">Veri*factu</h1>
    <div data-tutorial="verifactu-vistas"><Segmentado etiqueta="Vista" opciones={VISTAS} bind:valor={vista} oncambio={() => { if (vista === "registros") tick().then(() => tabla?.focus()); }} /></div>
    <div class="ml-auto flex items-center gap-2" class:hidden={vista !== "registros"}>
      <button type="button" class="boton boton-secundario" disabled={!actual || actual.tipo !== "alta"} title="Ver el QR (Intro)" data-tutorial="verifactu-qr" onclick={verQr}>
        <Icono nombre="qr" /> Ver QR
      </button>
      <button type="button" class="boton boton-primario" disabled={verificando} title="Verificar la cadena (F5)" data-tutorial="verifactu-verificar" onclick={verificar}>
        <Icono nombre="verifactu" /> {verificando ? "Verificando…" : "Verificar cadena"}
      </button>
    </div>
  </header>

  {#if vista === "registros"}
  <div class="flex flex-wrap items-center gap-2">
    <div class="relative w-64" data-tutorial="verifactu-buscar">
      <label for="verifactu-buscar" class="sr-only">Buscar por número de factura o importe</label>
      <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-texto-2" />
      <input
        id="verifactu-buscar"
        bind:value={texto}
        oninput={buscar}
        type="search"
        autocomplete="off"
        spellcheck="false"
        placeholder="Nº de factura o importe"
        class="entrada pl-8"
      />
    </div>
    <div data-tutorial="verifactu-estado">
      <Segmentado etiqueta="Estado ante la AEAT" opciones={FILTROS_ESTADO} bind:valor={estadoFiltro} oncambio={() => cargar()} />
    </div>
    <CampoFecha id="verifactu-desde" etiqueta="Desde" clase="w-36" bind:valor={desde} opcional oncambio={() => cargar()} />
    <span class="text-texto-2">–</span>
    <CampoFecha id="verifactu-hasta" etiqueta="Hasta" clase="w-36" bind:valor={hasta} opcional oncambio={() => cargar()} />
    {#if hayFiltro(texto, estadoFiltro)}
      <button type="button" class="boton boton-secundario" onclick={limpiar}>Quitar filtros</button>
    {/if}
    <p class="ml-auto text-[12px] text-texto-2" role="status" aria-live="polite" data-tutorial="verifactu-recuento">
      {#if !cargando}{textoRecuento(registros.length, total)}{/if}
    </p>
  </div>

  {#if alterados !== null}
    <div
      role="status"
      data-tutorial="verifactu-resultado"
      class={[
        "flex items-center gap-2 rounded-md border px-4 py-2 text-[13px]",
        alterados.length === 0 ? "border-estado-cobrada/40 bg-estado-cobrada/10 text-estado-cobrada" : "border-peligro/40 bg-peligro-suave text-peligro",
      ]}
    >
      <Icono nombre={alterados.length === 0 ? "hecho" : "alerta"} />
      {#if alterados.length === 0}
        Cadena íntegra: las huellas de todos los registros cuadran y están bien encadenadas.
      {:else}
        {alterados.length === 1 ? "Hay 1 registro alterado" : `Hay ${alterados.length} registros alterados`} (marcados en rojo): su huella o su encadenamiento no cuadran.
      {/if}
    </div>
  {/if}
  {#if error}
    <div role="alert" class="flex items-center gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />
      {error}
    </div>
  {/if}

  <div class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-borde bg-superficie">
    <div class="min-h-0 flex-1 overflow-auto" data-tutorial="verifactu-registros">
      <table
        bind:this={tabla}
        role="grid"
        aria-label="Registros de facturación"
        aria-activedescendant={seleccionado !== null ? `registro-${seleccionado}` : undefined}
        tabindex="0"
        class="tabla w-full table-fixed border-separate border-spacing-0 text-[13px]"
      >
        <colgroup><col class="w-16" /><col class="w-28" /><col class="w-32" /><col class="w-16" /><col class="w-28" /><col class="w-28" /><col /><col class="w-40" /><col class="w-28" /></colgroup>
        <thead>
          <tr>
            <th scope="col">Nº</th>
            <th scope="col">Registro</th>
            <th scope="col">Factura</th>
            <th scope="col">Tipo</th>
            <th scope="col">Expedición</th>
            <th scope="col" class="derecha">Importe</th>
            <th scope="col">Huella</th>
            <th scope="col">Registrado</th>
            <th scope="col" data-tutorial="verifactu-columna-aeat">AEAT</th>
          </tr>
        </thead>
        <tbody>
          {#each registros as r (r.id)}
            {@const situacion = situaciones.get(r.id)}
            {@const estado = estadoRegistro(situacion?.estado)}
            <tr id="registro-{r.id}" aria-selected={r.id === seleccionado} class:alterado={alterados?.includes(r.id)} onclick={() => (seleccionado = r.id)} ondblclick={verQr}>
              <td class="tabular-nums text-texto-2">{r.id}</td>
              <td>
                <span class={["etiqueta", r.tipo === "alta" ? "alta" : "anulacion"]}>{r.tipo === "alta" ? "Alta" : "Anulación"}</span>
              </td>
              <td class="font-medium tabular-nums">{r.num_serie}</td>
              <td class="text-texto-2">{r.tipo_factura ?? ""}</td>
              <td class="tabular-nums">{formatearFecha(r.fecha_expedicion)}</td>
              <td class="derecha tabular-nums">{r.tipo === "alta" ? formatearImporte(r.importe_total) : ""}</td>
              <td class="font-mono text-[12px]" title={r.huella}>{abreviar(r.huella)}</td>
              <td class="tabular-nums text-texto-2">{formatearFechaHora(r.fecha_hora)}</td>
              <td title={situacion ? textoErrorRegistro(situacion) : "Todavía no enviado a la AEAT (pruebas)"}>
                <span class="aeat" style:--color={COLOR_TONO[estado.tono]}>{estado.texto}</span>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if registros.length < total}
        <div class="flex justify-center border-t border-borde px-4 py-3">
          <button type="button" class="boton boton-secundario" disabled={cargandoMas} data-tutorial="verifactu-mas" onclick={verMas}>
            {cargandoMas ? "Cargando…" : `Ver más (${(total - registros.length).toLocaleString("es-ES")} más antiguos)`}
          </button>
        </div>
      {/if}
      {#if !cargando && registros.length === 0}
        <div class="flex flex-col items-center px-6 py-16 text-center text-texto-2">
          <Icono nombre="verifactu" tamano={22} />
          {#if hayFiltro(texto, estadoFiltro)}
            <p class="mt-2 font-medium text-texto">Ningún registro cumple el filtro</p>
            <p class="mt-1 text-[13px]">Prueba con otro número o importe, otro estado u otras fechas.</p>
          {:else}
            <p class="mt-2 font-medium text-texto">No hay registros en este periodo</p>
            <p class="mt-1 text-[13px]">Cada factura o tique emitido genera un registro de alta, y cada anulación uno de anulación.</p>
          {/if}
        </div>
      {/if}
    </div>
    {#if actual}
      <dl data-tutorial="verifactu-detalle" class="grid grid-cols-[8rem_1fr] gap-x-3 gap-y-1 border-t border-borde bg-fondo/60 px-4 py-2.5 text-[12px]">
        <dt class="text-texto-2">Huella</dt>
        <dd><input class="detalle-huella" readonly value={actual.huella} aria-label="Huella" /></dd>
        <dt class="text-texto-2">Huella anterior</dt>
        <dd><input class="detalle-huella" readonly value={actual.huella_anterior || "(primer registro)"} aria-label="Huella anterior" /></dd>
        <dt class="text-texto-2">Emisor · cuota</dt>
        <dd class="tabular-nums">{actual.nif_emisor} · cuota {formatearImporte(actual.cuota_total)}</dd>
      </dl>
    {/if}
  </div>
  {:else if vista === "envio"}
    <PanelEnvioAeat onenviado={cargar} />
  {:else if vista === "empresas"}
    <PanelTodasEmpresas />
  {:else}
    <PanelDeclaracion />
  {/if}
</div>

<BarraAtajos
  atajos={vista === "registros"
    ? [
        { teclas: ["↑", "↓"], accion: "Moverse (al final trae más)" },
        { teclas: ["Intro"], accion: "Ver QR" },
        { teclas: ["F5"], accion: "Verificar cadena" },
      ]
    : [{ teclas: ["←", "→"], accion: "Cambiar de vista (en las pestañas)" }]}
/>

{#if qr && actual}
  <DialogoQr {qr} descripcion="la factura {actual.num_serie}" oncerrar={() => { qr = null; tabla?.focus(); }} />
{/if}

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
  .tabla td {
    height: 2.25rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tabla .derecha {
    text-align: right;
  }
  .tabla tbody tr[aria-selected="true"] td {
    background: var(--acento-suave);
  }
  .tabla:focus {
    outline: none;
  }
  .tabla:focus tbody tr[aria-selected="true"] td:first-child {
    box-shadow: inset 3px 0 0 var(--acento);
  }
  tr.alterado td {
    color: var(--peligro);
    background: var(--peligro-suave);
  }
  .etiqueta {
    display: inline-flex;
    height: 1.375rem;
    align-items: center;
    padding: 0 0.5rem;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 500;
  }
  .aeat {
    display: inline-flex;
    height: 1.375rem;
    align-items: center;
    padding: 0 0.5rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--color) 13%, transparent);
    color: var(--color);
    font-size: 12px;
  }
  .alta {
    background: color-mix(in srgb, var(--estado-emitida) 13%, transparent);
    color: var(--estado-emitida);
  }
  .anulacion {
    background: color-mix(in srgb, var(--estado-rectificada) 13%, transparent);
    color: var(--estado-rectificada);
  }
  .detalle-huella {
    width: 100%;
    border: 0;
    background: transparent;
    color: var(--texto);
    font-family: ui-monospace, "DejaVu Sans Mono", monospace;
    font-size: 12px;
    outline: none;
  }
</style>
