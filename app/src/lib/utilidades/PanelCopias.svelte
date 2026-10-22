
<script lang="ts">
  import { formatearFechaHora, formatearTamano, hoyIso } from "../numeros";
  import { onMount } from "svelte";
  import * as api from "../api";
  import { elegirCopia, elegirDestinoCopia } from "../dialogos";
  import { mensajeError } from "../errores";
  import type { InfoCopia, InformeCopiaMasiva } from "../tipos";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import BarraAvance from "../multiempresa/BarraAvance.svelte";
  import { seguirAvance } from "../multiempresa/avance.svelte";
  import DialogoRestaurar from "./DialogoRestaurar.svelte";
  import ProgramacionCopias from "./ProgramacionCopias.svelte";
  import { SIN_FILTRO, TIPOS_COPIA, empresasConCopias, filtrarCopias, hayFiltro, nombreFichero, tipoDe, type FiltroCopias } from "./copias";

  let copias = $state<InfoCopia[]>([]);
  let seleccionada = $state<string | null>(null);
  let ocupado = $state(false);
  let resultado = $state<{ ok: boolean; texto: string } | null>(null);
  let aRestaurar = $state<InfoCopia | null>(null);
  let filtro = $state<FiltroCopias>({ ...SIN_FILTRO });
  let copiandoTodas = $state(false);
  let informeTodas = $state<InformeCopiaMasiva | null>(null);

  const avance = seguirAvance("copias");

  const vistas = $derived(filtrarCopias(copias, filtro));
  const empresas = $derived(empresasConCopias(copias));
  const copiaSeleccionada = $derived(vistas.find((c) => c.ruta === seleccionada) ?? null);
  const empresaFiltrada = $derived(empresas.find((e) => e.codigo === filtro.empresa) ?? null);
  const fallidas = $derived(informeTodas?.empresas.filter((e) => e.error) ?? []);

  onMount(cargar);

  // La selección siempre es una fila que se ve: si el filtro la oculta, pasa a la primera.
  $effect(() => {
    if (!vistas.some((c) => c.ruta === seleccionada)) seleccionada = vistas[0]?.ruta ?? null;
  });

  async function cargar() {
    try {
      copias = await api.utilidades.listarCopias(null);
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
  }

  async function hacerCopia(elegir: boolean) {
    if (ocupado) return;
    let destino: string | null = null;
    if (elegir) {
      destino = await elegirDestinoCopia(`copia-${hoyIso()}.factora`);
      if (!destino) return;
    }
    ocupado = true;
    try {
      const copia = await api.utilidades.hacerCopia(destino);
      resultado = { ok: true, texto: `Copia guardada en ${copia.ruta} (${formatearTamano(copia.tamano)}).` };
      await cargar();
      seleccionada = copia.ruta;
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    } finally {
      ocupado = false;
    }
  }

  async function copiarTodas() {
    if (ocupado) return;
    ocupado = copiandoTodas = true;
    informeTodas = null;
    resultado = null;
    avance.reiniciar();
    try {
      informeTodas = await api.multiempresa.copiarTodas();
      await cargar();
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    } finally {
      ocupado = copiandoTodas = false;
    }
  }

  async function restaurarDeFichero() {
    const origen = await elegirCopia();
    if (!origen) return;
    try {
      aRestaurar = await api.utilidades.leerCopia(origen);
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
  }

  function restaurada(texto: string) {
    aRestaurar = null;
    resultado = { ok: true, texto };
    cargar();
  }

  function teclaTabla(e: KeyboardEvent) {
    const i = vistas.findIndex((c) => c.ruta === seleccionada);
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const j = Math.max(0, Math.min(vistas.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)));
      seleccionada = vistas[j]?.ruta ?? null;
    } else if (e.key === "Enter" && i >= 0) {
      e.preventDefault();
      aRestaurar = vistas[i];
    }
  }

  function teclaBuscador(e: KeyboardEvent) {
    // Esc borra lo escrito (y solo entonces: sin texto, Esc sigue su camino).
    if (e.key === "Escape" && filtro.texto !== "") {
      e.preventDefault();
      e.stopPropagation();
      filtro.texto = "";
    }
  }

  const contenido = (c: InfoCopia) =>
    ({ programadas: "Programada", ejercicio: `Ejercicio ${c.manifiesto.ejercicio}`, manuales: "Completa" })[tipoDe(c)];
</script>

<div class="flex max-w-5xl flex-col gap-4">
  <section class="u-tarjeta flex items-center gap-4" data-tutorial="utilidades-copia">
    <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="guardar" tamano={20} /></div>
    <div class="min-w-0">
      <h2 class="u-titulo">Copia de la empresa abierta</h2>
      <p class="u-texto">Se hace en caliente, sin cerrar el programa: un fichero <strong>.factora</strong> con la base de datos y sus datos de identificación.</p>
    </div>
    <div class="ml-auto flex shrink-0 gap-2">
      <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={() => hacerCopia(true)} data-tutorial="utilidades-guardar-en">
        <Icono nombre="carpeta" /> Guardar en…
      </button>
      <button type="button" class="boton boton-primario" disabled={ocupado} onclick={() => hacerCopia(false)} data-tutorial="utilidades-hacer-copia">
        <Icono nombre="guardar" /> {ocupado && !copiandoTodas ? "Copiando…" : "Hacer copia"}
      </button>
    </div>
  </section>

  <section class="u-tarjeta flex flex-col gap-3" data-tutorial="utilidades-copia-todas">
    <div class="flex items-center gap-4">
      <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="empresa" tamano={20} /></div>
      <div class="min-w-0">
        <h2 class="u-titulo">Copia de todas las empresas</h2>
        <p class="u-texto">
          Una copia de cada empresa, una tras otra, en la carpeta de copias. No pisa ninguna copia anterior y, si una empresa
          falla, sigue con las demás y te dice cuál.
        </p>
      </div>
      <button type="button" class="boton boton-primario ml-auto shrink-0" disabled={ocupado} onclick={copiarTodas} data-tutorial="utilidades-copiar-todas">
        <Icono nombre="guardar" /> {copiandoTodas ? "Copiando…" : "Copiar todas"}
      </button>
    </div>
    {#if copiandoTodas}<BarraAvance avance={avance.actual} texto="Copiando" />{/if}
    {#if informeTodas}
      <div class="flex flex-col gap-2" aria-live="polite" data-tutorial="utilidades-copia-resultado">
        <p class={["u-resultado", fallidas.length ? "u-error" : "u-ok"]}>
          <Icono nombre={fallidas.length ? "alerta" : "hecho"} clase={["mt-px", !fallidas.length && "text-estado-cobrada"].filter(Boolean).join(" ")} />
          <span class="min-w-0">
            {informeTodas.correctas} {informeTodas.correctas === 1 ? "empresa copiada" : "empresas copiadas"}{fallidas.length ? ` y ${fallidas.length} con error` : ""}.
          </span>
        </p>
        {#if fallidas.length}
          <ul class="seleccionable flex max-h-40 flex-col gap-0.5 overflow-y-auto text-[12px]">
            {#each fallidas as f (f.empresa.codigo)}
              <li><span class="font-medium tabular-nums">{f.empresa.codigo} · {f.empresa.nombre}</span> — <span class="text-peligro">{f.error}</span></li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}
  </section>

  <ProgramacionCopias oncopiada={cargar} />

  {#if resultado}
    <p role="status" class={["u-resultado", resultado.ok ? "u-ok" : "u-error"]}>
      <Icono nombre={resultado.ok ? "hecho" : "alerta"} clase={["mt-px", resultado.ok && "text-estado-cobrada"].filter(Boolean).join(" ")} />
      <span class="seleccionable min-w-0 break-all">{resultado.texto}</span>
    </p>
  {/if}

  <section class="u-tarjeta p-0!" data-tutorial="utilidades-copias">
    <header class="flex items-center gap-3 px-4 py-3">
      <div>
        <h2 class="u-titulo">Copias guardadas</h2>
        <p class="text-[12px] text-texto-2">De todas las empresas, en la carpeta de copias, de la más reciente a la más antigua.</p>
      </div>
      <div class="ml-auto flex gap-2">
        <button type="button" class="boton boton-secundario" onclick={restaurarDeFichero} data-tutorial="utilidades-restaurar-fichero">
          <Icono nombre="carpeta" /> Restaurar otro fichero…
        </button>
        <button type="button" class="boton boton-secundario" disabled={!copiaSeleccionada} data-tutorial="utilidades-restaurar"
          onclick={() => (aRestaurar = copiaSeleccionada)}>
          <Icono nombre="restaurar" /> Restaurar…
        </button>
      </div>
    </header>

    <div class="flex flex-wrap items-end gap-x-4 gap-y-2 border-t border-borde px-4 py-3" data-tutorial="utilidades-copias-filtros">
      <div class="relative min-w-60 flex-1" data-tutorial="utilidades-copias-buscar">
        <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-texto-2" />
        <input
          id="copias-buscar"
          type="text"
          class="entrada pl-9"
          placeholder="Buscar por empresa, NIF o fichero…"
          aria-label="Buscar copias por empresa, NIF o fichero"
          autocomplete="off"
          spellcheck="false"
          bind:value={filtro.texto}
          onkeydown={teclaBuscador}
        />
      </div>
      <div class="flex flex-col gap-1" data-tutorial="utilidades-copias-fechas">
        <span class="text-[12px] font-medium text-texto-2">Entre el</span>
        <div class="flex items-center gap-2">
          <CampoFecha id="copias-desde" bind:valor={filtro.desde} opcional placeholder="Cualquiera" clase="w-36" etiqueta="Copias desde" />
          <span class="text-[12px] text-texto-2">y el</span>
          <CampoFecha id="copias-hasta" bind:valor={filtro.hasta} opcional placeholder="Cualquiera" clase="w-36" etiqueta="Copias hasta" />
        </div>
      </div>
      <div class="flex flex-col gap-1" data-tutorial="utilidades-copias-tipo">
        <span class="text-[12px] font-medium text-texto-2">Cuáles</span>
        <Segmentado etiqueta="Tipo de copia" opciones={TIPOS_COPIA} bind:valor={filtro.tipo} />
      </div>
    </div>
    <div class="flex flex-wrap items-center gap-2 px-4 pb-3 text-[12px] text-texto-2" data-tutorial="utilidades-copias-empresa">
      <span aria-live="polite" class="tabular-nums">{vistas.length} de {copias.length} copias · {empresas.length} {empresas.length === 1 ? "empresa" : "empresas"}</span>
      {#if empresaFiltrada}
        <span class="inline-flex items-center gap-1 rounded-full bg-acento-suave px-2 py-0.5 text-acento">
          Empresa: {empresaFiltrada.codigo} · {empresaFiltrada.nombre}
          <button type="button" class="grid size-4 place-items-center rounded-full hover:bg-acento/20" aria-label="Quitar el filtro de empresa" onclick={() => (filtro.empresa = "")}>
            <Icono nombre="cerrar" tamano={11} />
          </button>
        </span>
      {:else}
        <button type="button" class="boton boton-secundario h-6 px-2 text-[12px]" disabled={!copiaSeleccionada}
          onclick={() => copiaSeleccionada && (filtro.empresa = copiaSeleccionada.manifiesto.empresa.codigo)}>
          Solo la empresa de la copia marcada
        </button>
      {/if}
      {#if hayFiltro(filtro)}
        <button type="button" class="boton boton-secundario ml-auto h-6 px-2 text-[12px]" onclick={() => (filtro = { ...SIN_FILTRO })}>Quitar filtros</button>
      {/if}
    </div>

    <div class="max-h-96 overflow-y-auto border-t border-borde">
      <table class="u-listado" role="grid" aria-label="Copias guardadas" tabindex="0" onkeydown={teclaTabla}
        aria-activedescendant={copiaSeleccionada ? `copia-${vistas.indexOf(copiaSeleccionada)}` : undefined}>
        <colgroup><col class="w-40" /><col class="w-56" /><col class="w-36" /><col class="w-24" /><col /></colgroup>
        <thead>
          <tr><th>Fecha</th><th>Empresa</th><th>Contenido</th><th class="text-right!">Tamaño</th><th>Fichero</th></tr>
        </thead>
        <tbody>
          {#each vistas as c, i (c.ruta)}
            <tr id="copia-{i}" aria-selected={c.ruta === seleccionada} onclick={() => (seleccionada = c.ruta)}
              ondblclick={() => (aRestaurar = c)}>
              <td class="tabular-nums">{formatearFechaHora(c.manifiesto.creada)}</td>
              <td><span class="text-texto-2 tabular-nums">{c.manifiesto.empresa.codigo}</span> · {c.manifiesto.empresa.nombre}</td>
              <td>{contenido(c)}</td>
              <td class="text-right tabular-nums">{formatearTamano(c.tamano)}</td>
              <td class="text-texto-2" title={c.ruta}>{nombreFichero(c.ruta)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if copias.length === 0}
        <p class="px-4 py-8 text-center text-[13px] text-texto-2">Todavía no hay copias en la carpeta de copias.</p>
      {:else if vistas.length === 0}
        <p class="px-4 py-8 text-center text-[13px] text-texto-2">Ninguna copia coincide con los filtros.</p>
      {/if}
    </div>
  </section>
</div>

{#if aRestaurar}
  <DialogoRestaurar copia={aRestaurar} onrestaurada={restaurada} oncerrar={() => (aRestaurar = null)} />
{/if}
