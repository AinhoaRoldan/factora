<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import * as api from "../api";
  import { esEditable } from "../acciones";
  import { avisos } from "../avisos.svelte";
  import { mensajeError } from "../errores";
  import { esCero, formatearFecha, formatearImporte, sumarImportes } from "../numeros";
  import { sesion } from "../sesion.svelte";
  import type { Acciones, Documento, FiltroDocumentos, ResumenDocumento, TipoDocumento } from "../tipos";
  import BarraAtajos, { type Atajo } from "../componentes/BarraAtajos.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import ChipEstado from "../componentes/ChipEstado.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { VentanaFilas } from "../componentes/ventana.svelte";
  import DialogoAnular from "./DialogoAnular.svelte";
  import DialogoFacturar from "./DialogoFacturar.svelte";
  import DialogoRectificar from "./DialogoRectificar.svelte";
  import DialogoSerie from "./DialogoSerie.svelte";
  import EditorDocumento from "./EditorDocumento.svelte";
  import SalidaDocumento from "../salida/SalidaDocumento.svelte";
  import { TIPOS, numeroVisible, textoSituacion } from "./configuracion";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDocumentos } from "./tutorial";

  // Fichero de documentos de un tipo (facturas, albaranes…): serie, filtros, lista con situación
  // y totales al pie, y las operaciones de FactuCont sobre el documento seleccionado.

  const ESPERA_BUSQUEDA_MS = 200;
  const FILAS_POR_PAGINA = 15;
  const TODAS = "*";
  const NUEVA = "+";

  let { tipo, titulo: tituloPropio }: { tipo: TipoDocumento; titulo?: string } = $props();

  // La pantalla se vuelve a montar al cambiar de ruta, así que el tipo no cambia mientras vive.
  usarTutorial(untrack(() => tutorialDocumentos(tipo)));

  const config = $derived(TIPOS[tipo]);
  const titulo = $derived(tituloPropio ?? config.titulo);

  let series = $state<string[]>([""]);
  let seriesNuevas = $state<string[]>([]);
  let serie = $state("");
  let ejercicio = $state(0);
  let desde = $state<string | null>(null);
  let hasta = $state<string | null>(null);
  let texto = $state("");
  let pendientes = $state(false);
  let vencidos = $state(false);
  let sinConvertir = $state(false);

  // Sin proxy profundo y solo con las filas visibles pintadas: con miles de documentos, pintarlos
  // todos bloqueaba la ventana más de 30 s (ver «Mediciones» en docs/escalado-200-empresas.md).
  let lista = $state.raw<ResumenDocumento[]>([]);
  const vent = new VentanaFilas();
  let seleccionado = $state<number | null>(null);
  let acciones = $state<Acciones | null>(null);
  let cargando = $state(true);
  let errorLista = $state<string | null>(null);
  /** `undefined` = cerrado; `null` = alta. */
  let editando = $state<number | null | undefined>(undefined);
  let dialogo = $state<"facturar" | "rectificar" | "anular" | "borrar" | "serie" | null>(null);
  let preseleccion = $state<ResumenDocumento[]>([]);
  let errorBorrado = $state<string | null>(null);
  let borrando = $state(false);

  let buscador: HTMLInputElement;
  let tabla = $state<HTMLTableElement>();
  let contenedor = $state<HTMLDivElement>();
  let peticion = 0;
  let peticionAcciones = 0;
  let temporizador: ReturnType<typeof setTimeout> | undefined;

  const indice = $derived(lista.findIndex((d) => d.id === seleccionado));
  /** Columnas de la tabla: siete fijas más «Pendiente» y «S/F» según el tipo de documento. */
  const numeroColumnas = $derived(7 + (config.cobros ? 1 : 0) + (config.sinConvertir ? 1 : 0));
  const virtual = $derived(vent.activa(lista.length));
  const ventana = $derived(vent.rango(lista.length));
  const rellenos = $derived(vent.rellenos(lista.length, ventana));
  const filasVisibles = $derived(lista.slice(ventana.inicio, ventana.fin));
  // Al cambiar la lista (con muchas filas) se vuelve a medir una fila real.
  $effect(() => {
    lista;
    if (virtual) tick().then(() => vent.medir(tabla));
  });
  const actual = $derived(indice >= 0 ? lista[indice] : null);
  let salidaAbierta = $state(false);
  const ocupado = $derived(editando !== undefined || dialogo !== null || salidaAbierta);
  const serieDeTrabajo = $derived(serie === TODAS ? (actual?.serie ?? "") : serie);

  const opcionesSerie = $derived([
    { valor: TODAS, etiqueta: "Todas las series" },
    ...[...new Set([...series, ...seriesNuevas])].sort().map((s) => ({ valor: s, etiqueta: s ? `Serie ${s}` : "Serie general" })),
    { valor: NUEVA, etiqueta: "Nueva serie…" },
  ]);
  const opcionesEjercicio = $derived.by(() => {
    const actualEj = sesion.empresa?.ejercicio ?? new Date().getFullYear();
    return [
      { valor: 0, etiqueta: "Todos los años" },
      ...Array.from({ length: 6 }, (_, i) => actualEj + 1 - i).map((a) => ({ valor: a, etiqueta: String(a) })),
    ];
  });

  const sumas = $derived({
    base: sumarImportes(lista.filter((d) => d.estado !== "anulado").map((d) => d.base_imponible)),
    total: sumarImportes(lista.filter((d) => d.estado !== "anulado").map((d) => d.total)),
    pendiente: sumarImportes(lista.map((d) => d.pendiente)),
  });

  const atajos = $derived<Atajo[]>([
    { teclas: ["Ins"], accion: "Nuevo" },
    { teclas: ["Intro"], accion: "Abrir" },
    { teclas: ["Supr"], accion: "Borrar" },
    ...(config.facturar ? [{ teclas: ["F9"], accion: config.facturar.titulo }] : []),
    ...(tipo === "factura" ? [{ teclas: ["F7"], accion: "Rectificar" }, { teclas: ["F8"], accion: "Anular" }] : []),
    { teclas: ["Alt+↓"], accion: "Series" },
    { teclas: ["Ctrl+F", "/"], accion: "Buscar" },
    { teclas: ["Ctrl+P"], accion: "Imprimir" },
  ]);

  onMount(() => {
    ejercicio = sesion.empresa?.ejercicio ?? 0;
    cargarSeries();
    cargar();
    buscador.focus();
  });

  async function cargarSeries() {
    try {
      series = [...new Set(["", ...(await api.documentos.series(tipo))])];
    } catch {
      series = [""];
    }
  }

  function filtro(): FiltroDocumentos {
    return {
      tipo,
      serie: serie === TODAS ? null : serie,
      ejercicio: ejercicio || null,
      desde,
      hasta,
      texto,
      pendientes,
      vencidos,
      sin_convertir: sinConvertir,
    };
  }

  async function cargar(elegir: number | null = seleccionado) {
    const numero = ++peticion;
    try {
      const resultado = await api.documentos.listar(filtro());
      if (numero !== peticion) return;
      lista = resultado;
      errorLista = null;
      seleccionado = resultado.some((d) => d.id === elegir) ? elegir : (resultado[0]?.id ?? null);
      await mostrarSeleccion();
    } catch (e) {
      if (numero === peticion) errorLista = mensajeError(e);
    } finally {
      if (numero === peticion) cargando = false;
    }
  }

  function recargarPronto() {
    clearTimeout(temporizador);
    temporizador = setTimeout(() => cargar(), ESPERA_BUSQUEDA_MS);
  }

  // Las operaciones disponibles dependen del documento seleccionado: se piden al backend.
  $effect(() => {
    const id = seleccionado;
    acciones = null;
    if (id === null) return;
    const numero = ++peticionAcciones;
    api.documentos
      .acciones(id)
      .then((a) => {
        if (numero === peticionAcciones) acciones = a;
      })
      .catch(() => {});
  });

  async function mostrarSeleccion() {
    await tick();
    if (seleccionado === null) return;
    if (!virtual || !contenedor) {
      document.getElementById(`${tipo}-fila-${seleccionado}`)?.scrollIntoView({ block: "nearest" });
      return;
    }
    // La fila puede no estar pintada: se coloca el desplazamiento por cálculo.
    const posicion = lista.findIndex((d) => d.id === seleccionado);
    if (posicion >= 0) vent.mostrar(contenedor, posicion);
  }

  function seleccionar(posicion: number) {
    if (lista.length === 0) return;
    seleccionado = lista[Math.max(0, Math.min(lista.length - 1, posicion))].id;
    mostrarSeleccion();
  }

  function cambiarSerie(valor: string) {
    if (valor === NUEVA) {
      serie = "";
      dialogo = "serie";
      return;
    }
    cargar();
  }

  async function cerrarDialogo() {
    dialogo = null;
    await tick();
    tabla?.focus();
  }

  async function terminado(doc: Documento, aviso: string) {
    editando = undefined;
    dialogo = null;
    avisos.avisar(aviso);
    await cargarSeries();
    await cargar(doc.tipo === tipo ? doc.id : seleccionado);
    tabla?.focus();
  }

  async function facturados(generados: Documento[]) {
    dialogo = null;
    const destino = generados[0] ? TIPOS[generados[0].tipo] : TIPOS.factura;
    avisos.avisar(
      generados.length === 1
        ? `Generad${destino.femenino ? "a" : "o"} 1 ${destino.singular}`
        : `Generad${destino.femenino ? "a" : "o"}s ${generados.length} ${destino.singular}s`,
    );
    await cargar();
    tabla?.focus();
  }

  function abrirFacturar() {
    if (!config.facturar) return;
    preseleccion = actual && acciones?.convertir_a.length ? [actual] : [];
    dialogo = "facturar";
  }

  async function borrar() {
    if (!actual || borrando) return;
    const doc = actual;
    const vecino = lista[indice + 1] ?? lista[indice - 1] ?? null;
    borrando = true;
    try {
      await api.documentos.borrar(doc.id);
      dialogo = null;
      avisos.avisar(`Borrado ${config.articulo} ${config.singular} ${doc.numero_visible}`);
      await cargarSeries();
      await cargar(vecino?.id ?? null);
      tabla?.focus();
    } catch (e) {
      errorBorrado = mensajeError(e);
    } finally {
      borrando = false;
    }
  }

  async function emitir() {
    if (!actual || !acciones?.emitir) return;
    try {
      const doc = await api.documentos.emitir(actual.id);
      avisos.avisar(`Emitid${config.femenino ? "a" : "o"} ${config.articulo} ${config.singular} ${numeroVisible(doc.serie, doc.ejercicio, doc.numero)}`);
      await cargar(doc.id);
    } catch (e) {
      errorLista = `No se puede emitir: ${mensajeError(e)} Ábrelo (Intro) para completarlo.`;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (ocupado) return;
    const enBuscador = e.target === buscador;
    const enCampo = esEditable(e.target);
    if ((e.ctrlKey && e.key.toLowerCase() === "f") || (e.key === "/" && !enCampo)) {
      e.preventDefault();
      buscador.focus();
      buscador.select();
      return;
    }
    if (e.key === "F9" && config.facturar) {
      e.preventDefault();
      abrirFacturar();
      return;
    }
    if (e.key === "F7" && acciones?.rectificar) {
      e.preventDefault();
      dialogo = "rectificar";
      return;
    }
    if (e.key === "F8" && acciones?.anular) {
      e.preventDefault();
      dialogo = "anular";
      return;
    }
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.key === "Insert") {
      e.preventDefault();
      editando = null;
      return;
    }
    if (enCampo && !enBuscador) return;
    if (e.target instanceof HTMLElement && e.target.closest("button, a, [role=combobox]")) return;
    switch (e.key) {
      case "ArrowDown":
        seleccionar(indice + 1);
        break;
      case "ArrowUp":
        seleccionar(indice - 1);
        break;
      case "PageDown":
        seleccionar(indice + FILAS_POR_PAGINA);
        break;
      case "PageUp":
        seleccionar(indice - FILAS_POR_PAGINA);
        break;
      case "Home":
        if (enBuscador) return;
        seleccionar(0);
        break;
      case "End":
        if (enBuscador) return;
        seleccionar(lista.length - 1);
        break;
      case "Enter":
        if (actual) editando = actual.id;
        break;
      case "Delete":
        if (enBuscador || !actual) return;
        errorBorrado = acciones?.bloqueo_borrar ?? null;
        dialogo = "borrar";
        break;
      case "Escape":
        if (!texto) return;
        texto = "";
        cargar();
        break;
      default:
        return;
    }
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col gap-3 px-6 pt-5 pb-4">
  <header class="flex items-center gap-3">
    <h1 class="text-xl font-semibold tracking-tight">{titulo}</h1>
    <div class="ml-auto flex items-center gap-2">
      <div data-tutorial="documento-salida">
        <SalidaDocumento
          id={actual?.id ?? null}
          descripcion="{config.articulo} {config.singular} {actual?.numero_visible ?? ''}"
          fiscal={tipo === "factura" || tipo === "tique"}
          desactivado={editando !== undefined || dialogo !== null}
          idBase="{tipo}-salida"
          bind:abierto={salidaAbierta}
        />
      </div>
      {#if acciones?.emitir}
        <button type="button" class="boton boton-secundario" onclick={emitir} data-tutorial="documento-emitir"><Icono nombre="emitir" /> Emitir</button>
      {/if}
      {#if acciones?.rectificar}
        <button type="button" class="boton boton-secundario" title="Rectificar (F7)" onclick={() => (dialogo = "rectificar")} data-tutorial="documento-rectificar">
          <Icono nombre="rectificar" /> Rectificar
        </button>
      {/if}
      {#if acciones?.anular}
        <button type="button" class="boton boton-secundario" title="Anular (F8)" onclick={() => (dialogo = "anular")} data-tutorial="documento-anular">
          <Icono nombre="anular" /> Anular
        </button>
      {/if}
      <button
        type="button"
        class="boton boton-secundario"
        disabled={!actual}
        title="Borrar (Supr)"
        data-tutorial="documento-borrar"
        onclick={() => {
          errorBorrado = acciones?.bloqueo_borrar ?? null;
          dialogo = "borrar";
        }}
      >
        <Icono nombre="borrar" /> Borrar
      </button>
      {#if config.facturar}
        <button type="button" class="boton boton-secundario" title="{config.facturar.titulo} (F9)" onclick={abrirFacturar} data-tutorial="documento-facturar">
          <Icono nombre="convertir" /> {config.facturar.titulo}
        </button>
      {/if}
      <button type="button" class="boton boton-primario" title="Nuevo (Ins)" onclick={() => (editando = null)} data-tutorial="documento-nuevo">
        <Icono nombre="mas" /> {config.femenino ? "Nueva" : "Nuevo"} {config.singular}
      </button>
    </div>
  </header>

  <div class="flex flex-wrap items-center gap-2">
    <div class="w-44" data-tutorial="documento-serie">
      <Selector id="{tipo}-serie" opciones={opcionesSerie} bind:valor={serie} oncambio={cambiarSerie} />
    </div>
    <div class="w-36" data-tutorial="documento-ejercicio">
      <Selector id="{tipo}-ejercicio" opciones={opcionesEjercicio} bind:valor={ejercicio} oncambio={() => cargar()} />
    </div>
    <div class="flex items-center gap-1.5" data-tutorial="documento-fechas">
      <CampoFecha id="{tipo}-desde" etiqueta="Desde" clase="w-36" bind:valor={desde} opcional oncambio={() => cargar()} />
      <span class="text-texto-2">–</span>
      <CampoFecha id="{tipo}-hasta" etiqueta="Hasta" clase="w-36" bind:valor={hasta} opcional oncambio={() => cargar()} />
    </div>
    <div class="relative min-w-56 flex-1" data-tutorial="documento-buscar">
      <label for="{tipo}-buscar" class="sr-only">Buscar</label>
      <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-texto-2" />
      <input
        id="{tipo}-buscar"
        bind:this={buscador}
        bind:value={texto}
        oninput={recargarPronto}
        type="search"
        autocomplete="off"
        spellcheck="false"
        placeholder="Número, {config.tercero.toLowerCase()} o NIF"
        class="entrada pr-8 pl-8"
      />
      {#if !texto}<kbd class="pointer-events-none absolute top-1/2 right-2 -translate-y-1/2" aria-hidden="true">/</kbd>{/if}
    </div>
  </div>

  <div class="flex items-center gap-2" role="group" aria-label="Filtros rápidos" data-tutorial="documento-filtros">
    {#if config.cobros}
      <button type="button" class="filtro" aria-pressed={pendientes} onclick={() => { pendientes = !pendientes; cargar(); }}>
        {config.compra ? "Pendientes de pago" : "Pendientes de cobro"}
      </button>
      <button type="button" class="filtro" aria-pressed={vencidos} onclick={() => { vencidos = !vencidos; cargar(); }}>
        Con plazos vencidos
      </button>
    {/if}
    {#if config.sinConvertir}
      <button type="button" class="filtro" aria-pressed={sinConvertir} onclick={() => { sinConvertir = !sinConvertir; cargar(); }}>
        {config.sinConvertir}
      </button>
    {/if}
    <p class="ml-auto text-[12px] text-texto-2" role="status" aria-live="polite">
      {#if !cargando}{lista.length} {lista.length === 1 ? config.singular : config.titulo.toLowerCase()}{/if}
    </p>
  </div>

  <div class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-borde bg-superficie" data-tutorial="documento-lista">
    {#if errorLista}
      <div role="alert" class="flex items-center gap-2 border-b border-borde bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" />
        {errorLista}
        <button type="button" class="ml-auto underline" onclick={() => cargar()}>Reintentar</button>
      </div>
    {/if}
    <div
      class="min-h-0 flex-1 overflow-auto"
      bind:this={contenedor}
      bind:clientHeight={vent.altoVisible}
      onscroll={() => (vent.desplazamiento = contenedor?.scrollTop ?? 0)}
    >
      <table
        bind:this={tabla}
        role="grid"
        aria-label={titulo}
        aria-rowcount={lista.length + 1}
        aria-activedescendant={seleccionado !== null ? `${tipo}-fila-${seleccionado}` : undefined}
        tabindex="0"
        class="tabla w-full table-fixed border-separate border-spacing-0 text-[13px]"
      >
        <colgroup>
          <col class="w-28" />
          <col class="w-28" />
          <col />
          <col class="w-28" />
          <col class="w-28" />
          <col class="w-28" />
          {#if config.cobros}<col class="w-28" />{/if}
          <col class="w-32" />
          {#if config.sinConvertir}<col class="w-12" />{/if}
        </colgroup>
        <thead data-tutorial="documento-columnas">
          <tr>
            <th scope="col">Número</th>
            <th scope="col">Fecha</th>
            <th scope="col">{config.tercero}</th>
            <th scope="col">NIF</th>
            <th scope="col" class="text-right">Base</th>
            <th scope="col" class="text-right">Total</th>
            {#if config.cobros}<th scope="col" class="text-right">Pendiente</th>{/if}
            <th scope="col">Estado</th>
            {#if config.sinConvertir}<th scope="col" class="text-center" title="Sin facturar">S/F</th>{/if}
          </tr>
        </thead>
        <tbody>
          {#if ventana.inicio > 0}
            <tr class="relleno" aria-hidden="true" style:height="{rellenos.antes}px"><td colspan={numeroColumnas}></td></tr>
          {/if}
          {#each filasVisibles as doc, i (doc.id)}
            <tr
              id="{tipo}-fila-{doc.id}"
              aria-rowindex={ventana.inicio + i + 2}
              aria-selected={doc.id === seleccionado}
              class:anulado={doc.estado === "anulado"}
              onclick={() => (seleccionado = doc.id)}
              ondblclick={() => {
                seleccionado = doc.id;
                editando = doc.id;
              }}
            >
              <td class="font-medium tabular-nums">
                {#if doc.numero === null}<span class="text-texto-2 italic">Borrador</span>{:else}{doc.numero_visible}{/if}
              </td>
              <td class="tabular-nums">{formatearFecha(doc.fecha)}</td>
              <td>{doc.tercero || (tipo === "tique" ? "Cliente de mostrador" : "—")}</td>
              <td class="tabular-nums text-texto-2">{doc.nif}</td>
              <td class="text-right tabular-nums">{formatearImporte(doc.base_imponible)}</td>
              <td class="text-right font-medium tabular-nums">{formatearImporte(doc.total)}</td>
              {#if config.cobros}
                <td class="text-right tabular-nums" class:text-texto-2={esCero(doc.pendiente)}>
                  {esCero(doc.pendiente) ? "—" : formatearImporte(doc.pendiente)}
                </td>
              {/if}
              <td><ChipEstado situacion={doc.situacion} texto={textoSituacion(doc.situacion, config, doc.convertido)} /></td>
              {#if config.sinConvertir}
                <td class="text-center">
                  {#if doc.estado === "emitido" && !doc.convertido}
                    <span class="punto-sf" title={config.sinConvertir} aria-label={config.sinConvertir}></span>
                  {:else if doc.convertido}
                    <span class="text-[11px] font-semibold text-texto-2" title="Convertido">F</span>
                  {/if}
                </td>
              {/if}
            </tr>
          {/each}
          {#if ventana.fin < lista.length}
            <tr class="relleno" aria-hidden="true" style:height="{rellenos.despues}px"><td colspan={numeroColumnas}></td></tr>
          {/if}
        </tbody>
      </table>

      {#if !cargando && !errorLista && lista.length === 0}
        <div class="flex flex-col items-center px-6 py-16 text-center">
          <div class="mb-3 grid size-12 place-items-center rounded-full bg-fondo text-texto-2">
            <Icono nombre={config.icono} tamano={22} />
          </div>
          <p class="font-medium">No hay {config.titulo.toLowerCase()} con estos filtros</p>
          <p class="mt-1 text-[13px] text-texto-2">Cambia la serie, el año o los filtros, o crea {config.femenino ? "una nueva" : "uno nuevo"}.</p>
          <button type="button" class="boton boton-primario mt-4" onclick={() => (editando = null)}>
            <Icono nombre="mas" /> {config.femenino ? "Nueva" : "Nuevo"} {config.singular} <kbd>Ins</kbd>
          </button>
        </div>
      {/if}
    </div>

    {#if lista.length > 0}
      <footer class="flex h-10 shrink-0 items-center gap-6 border-t border-borde bg-fondo/60 px-3 text-[13px]" aria-label="Totales del listado" data-tutorial="documento-totales-lista">
        <span class="text-texto-2">{lista.length} {lista.length === 1 ? "documento" : "documentos"}{lista.some((d) => d.estado === "anulado") ? " (los anulados no suman)" : ""}</span>
        <span class="ml-auto"><span class="text-texto-2">Base</span> <span class="font-medium tabular-nums">{formatearImporte(sumas.base)}</span></span>
        <span><span class="text-texto-2">Total</span> <span class="font-semibold tabular-nums">{formatearImporte(sumas.total)}</span></span>
        {#if config.cobros}
          <span><span class="text-texto-2">Pendiente</span> <span class="font-medium tabular-nums">{formatearImporte(sumas.pendiente)}</span></span>
        {/if}
      </footer>
    {/if}
  </div>
</div>

<BarraAtajos {atajos} />

{#if editando !== undefined}
  <EditorDocumento
    {tipo}
    id={editando}
    serie={serie === TODAS ? "" : serie}
    resumen={editando !== null ? lista.find((d) => d.id === editando) : undefined}
    onguardado={terminado}
    oncerrar={async (cambios) => {
      editando = undefined;
      if (cambios) await cargar();
      await tick();
      tabla?.focus();
    }}
  />
{/if}

{#if dialogo === "facturar"}
  <DialogoFacturar {tipo} serie={serieDeTrabajo} {preseleccion} onhecho={facturados} oncerrar={cerrarDialogo} />
{/if}

{#if dialogo === "rectificar" && actual}
  <DialogoRectificar id={actual.id} oncerrar={cerrarDialogo} onhecho={(r) => terminado(r, `Emitida la rectificativa ${numeroVisible(r.serie, r.ejercicio, r.numero)}`)} />
{/if}

{#if dialogo === "anular" && actual}
  <DialogoAnular
    id={actual.id}
    descripcion="{config.articulo} {config.singular} {actual.numero_visible}"
    oncerrar={cerrarDialogo}
    onhecho={(a) => terminado(a, `Anulad${config.femenino ? "a" : "o"} ${config.articulo} ${config.singular} ${actual?.numero_visible ?? ""}`)}
  />
{/if}

{#if dialogo === "borrar" && actual}
  <Confirmacion
    titulo="¿Borrar {config.articulo} {config.singular}?"
    mensaje="Se borrará {config.articulo} {config.singular} {actual.numero_visible} de {actual.tercero || 'cliente de mostrador'} ({formatearImporte(actual.total)}). Esta acción no se puede deshacer."
    textoConfirmar={borrando ? "Borrando…" : "Borrar"}
    ocupado={borrando || Boolean(acciones?.bloqueo_borrar)}
    error={errorBorrado ? errorBorrado.charAt(0).toUpperCase() + errorBorrado.slice(1) + "." : null}
    onconfirmar={borrar}
    oncancelar={cerrarDialogo}
  />
{/if}

{#if dialogo === "serie"}
  <DialogoSerie
    existentes={[...series, ...seriesNuevas]}
    reservadaR={tipo === "factura"}
    oncerrar={async () => {
      await cerrarDialogo();
      cargar();
    }}
    oncrear={async (nueva) => {
      seriesNuevas = [...seriesNuevas, nueva];
      serie = nueva;
      dialogo = null;
      await cargar();
      editando = null;
    }}
  />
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
  .tabla th.text-right {
    text-align: right;
  }
  .tabla th.text-center {
    text-align: center;
  }
  .tabla td {
    height: 2.25rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Filas vacías que sustituyen a las que no se pintan: solo ocupan su alto. */
  .tabla tbody tr.relleno td {
    height: auto;
    padding: 0;
    border: 0;
  }
  .tabla tbody tr:hover td {
    background: color-mix(in srgb, var(--fondo) 70%, var(--superficie));
  }
  .tabla tbody tr[aria-selected="true"] td {
    background: var(--acento-suave);
  }
  .tabla:focus tbody tr[aria-selected="true"] td:first-child {
    box-shadow: inset 3px 0 0 var(--acento);
  }
  .tabla:focus {
    outline: none;
  }
  tr.anulado td:not(:last-child) {
    color: var(--texto-secundario);
  }
  .punto-sf {
    display: inline-block;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 999px;
    background: var(--estado-cobrada);
  }
  .filtro {
    height: 1.75rem;
    padding: 0 0.75rem;
    border: 1px solid var(--borde);
    border-radius: 999px;
    background: var(--superficie);
    color: var(--texto-secundario);
    font-size: 12px;
    font-weight: 500;
  }
  .filtro:hover {
    color: var(--texto);
  }
  .filtro[aria-pressed="true"] {
    border-color: var(--acento);
    background: var(--acento-suave);
    color: var(--texto);
  }
</style>
