<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fly } from "svelte/transition";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { erroresFormulario } from "../formularios";
  import { formatear } from "../decimal";
  import type { ConfiguracionVariantes, ExistenciaVariante, LecturaCodigo, PatronColor } from "../tipos";
  import BarraAtajos, { type Atajo } from "../componentes/BarraAtajos.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";
  import MuestraColor from "./MuestraColor.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialVariantes } from "./tutorial";

  // Otros → Configurar → Tallas y colores / Trazabilidad de FactuCont: activación, listas de
  // tallas y colores (con sus equivalencias de código de barras) y patrones de códigos compuestos.
  type Pestana = "activacion" | "tallas" | "colores" | "codigos" | "existencias";
  const PESTANAS: { valor: Pestana; etiqueta: string }[] = [
    { valor: "activacion", etiqueta: "Activación" },
    { valor: "tallas", etiqueta: "Tallas" },
    { valor: "colores", etiqueta: "Colores" },
    { valor: "codigos", etiqueta: "Códigos de barras" },
    { valor: "existencias", etiqueta: "Existencias" },
  ];
  const PATRONES: { valor: PatronColor; etiqueta: string }[] = [
    { valor: "liso", etiqueta: "Liso" },
    { valor: "listas_horizontales", etiqueta: "Listas horizontales" },
    { valor: "listas_verticales", etiqueta: "Listas verticales" },
    { valor: "cuadros", etiqueta: "Cuadros" },
    { valor: "estampado", etiqueta: "Estampado" },
  ];
  const CAMPOS = ["tallas", "colores", "equivalencias", "patrones"];

  usarTutorial(tutorialVariantes);

  let pestana = $state<Pestana>("activacion");
  let config = $state<ConfiguracionVariantes | null>(null);
  let guardada = $state("");
  let errores = $state<Record<string, string>>({});
  let general = $state<string | null>(null);
  let guardando = $state(false);
  let aviso = $state<string | null>(null);
  let leido = $state("");
  let lectura = $state<LecturaCodigo | null | undefined>(undefined);
  let tabla = $state<HTMLElement>();
  let existencias = $state<ExistenciaVariante[]>([]);
  let bajoMinimos = $state(false);

  async function cargarExistencias() {
    try {
      existencias = await api.variantes.existencias({ articulo_id: null, familia: null, bajo_minimos: bajoMinimos });
    } catch (e) {
      general = mensajeError(e);
    }
  }

  $effect(() => {
    if (pestana === "existencias") cargarExistencias();
  });

  const cambiada = $derived(config !== null && JSON.stringify(config) !== guardada);
  const atajos: Atajo[] = [
    { teclas: ["Ins"], accion: "Añadir fila" },
    { teclas: ["Ctrl+Supr"], accion: "Quitar fila" },
    { teclas: ["Ctrl+Intro"], accion: "Guardar" },
    { teclas: ["Esc"], accion: "Descartar cambios" },
  ];

  onMount(cargar);

  function mostrar(c: ConfiguracionVariantes) {
    config = c;
    guardada = JSON.stringify(c);
    errores = {};
    general = null;
  }

  async function cargar() {
    try {
      mostrar(await api.variantes.configuracion());
    } catch (e) {
      general = mensajeError(e);
    }
  }

  async function guardar() {
    if (!config || guardando || !cambiada) return;
    guardando = true;
    try {
      mostrar(await api.variantes.configurar($state.snapshot(config)));
      aviso = "Configuración de tallas y colores guardada";
      setTimeout(() => (aviso = null), 2500);
    } catch (e) {
      const r = erroresFormulario(e, CAMPOS);
      errores = r.campos;
      general = r.general;
    } finally {
      guardando = false;
    }
  }

  async function anadir() {
    if (!config) return;
    if (pestana === "tallas") config.tallas.push({ nombre: "", codigo: "" });
    else if (pestana === "colores")
      config.colores.push({ nombre: "", principal: "#FFFFFF", secundario: "", patron: "liso", codigo: "" });
    else if (pestana === "codigos") config.patrones.push({ nombre: "", plantilla: "AAAAAAAATTCC" });
    else return;
    await tick();
    const entradas = tabla?.querySelectorAll<HTMLInputElement>("tbody tr:last-child input");
    entradas?.[0]?.focus();
  }

  function quitar(lista: unknown[], i: number) {
    lista.splice(i, 1);
  }

  function mover(lista: unknown[], i: number, desplazamiento: number) {
    const j = i + desplazamiento;
    if (j < 0 || j >= lista.length) return;
    const [elemento] = lista.splice(i, 1);
    lista.splice(j, 0, elemento);
  }

  function filaActiva(): number {
    const fila = (document.activeElement as HTMLElement | null)?.closest<HTMLElement>("[data-fila]");
    return fila ? Number(fila.dataset.fila) : -1;
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented || !config) return;
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      guardar();
    } else if (e.key === "Escape" && cambiada) {
      e.preventDefault();
      cargar();
    } else if (e.key === "Insert") {
      e.preventDefault();
      anadir();
    } else if (e.key === "Delete" && e.ctrlKey) {
      const i = filaActiva();
      if (i < 0) return;
      e.preventDefault();
      if (pestana === "tallas") quitar(config.tallas, i);
      else if (pestana === "colores") quitar(config.colores, i);
      else if (pestana === "codigos" && i > 0) quitar(config.patrones, i);
    }
  }

  async function probarLectura() {
    try {
      lectura = await api.variantes.leerCodigo(leido);
    } catch (e) {
      general = mensajeError(e);
    }
  }
</script>

<svelte:window onkeydown={teclado} />

{#snippet botonesFila(lista: unknown[], i: number, nombre: string, fijo = false)}
  <td class="w-24 text-right whitespace-nowrap">
    <button type="button" tabindex="-1" class="accion" title="Subir" aria-label="Subir {nombre}" disabled={i === 0 || fijo} onclick={() => mover(lista, i, -1)}>
      <Icono nombre="desplegar" tamano={14} clase="rotate-180" />
    </button>
    <button type="button" tabindex="-1" class="accion" title="Bajar" aria-label="Bajar {nombre}" disabled={i === lista.length - 1 || fijo} onclick={() => mover(lista, i, 1)}>
      <Icono nombre="desplegar" tamano={14} />
    </button>
    <button type="button" tabindex="-1" class="accion peligro" title="Quitar (Ctrl+Supr)" aria-label="Quitar {nombre}" disabled={fijo} onclick={() => quitar(lista, i)}>
      <Icono nombre="borrar" tamano={14} />
    </button>
  </td>
{/snippet}

<div class="flex min-h-0 flex-1 flex-col">
  <header class="flex items-center gap-3 px-6 pt-5 pb-3">
    <div>
      <h1 class="text-xl font-semibold tracking-tight">Tallas y colores</h1>
      <p class="text-[12px] text-texto-2">Existencias por talla y color, códigos de barras compuestos y trazabilidad por lotes</p>
    </div>
    <div class="ml-auto flex items-center gap-2">
      {#if cambiada}<span class="text-[12px] text-estado-pendiente">Cambios sin guardar</span>{/if}
      <button type="button" class="boton boton-secundario" disabled={!cambiada} data-tutorial="variantes-descartar" onclick={cargar}>Descartar <kbd>Esc</kbd></button>
      <button type="button" class="boton boton-primario" disabled={!cambiada || guardando} data-tutorial="variantes-guardar" onclick={guardar}>
        {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
      </button>
    </div>
  </header>

  <div class="px-6 pb-3" data-tutorial="variantes-apartados">
    <Segmentado etiqueta="Apartado" opciones={PESTANAS} bind:valor={pestana} />
  </div>

  <div class="min-h-0 flex-1 overflow-y-auto px-6 pb-6" bind:this={tabla}>
    {#if general}
      <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" clase="mt-px" />
        <span>{general}</span>
      </div>
    {/if}
    {#each CAMPOS.filter((c) => errores[c]) as campo (campo)}
      <p class="mb-2 flex items-center gap-1 text-[12px] text-peligro"><Icono nombre="alerta" tamano={13} />{errores[campo]}</p>
    {/each}

    {#if config}
      {#if pestana === "activacion"}
        <div class="grid max-w-3xl grid-cols-2 gap-4">
          <section class="tarjeta">
            <h2 class="titulo">Tallas y colores</h2>
            <div class="flex flex-col gap-3">
              <Casilla id="variantes-tallas" etiqueta="Usar tallas" bind:checked={config.usar_tallas}
                descripcion="Las líneas de los documentos llevan talla y las existencias se llevan por talla." />
              <Casilla id="variantes-colores" etiqueta="Usar colores" bind:checked={config.usar_colores}
                descripcion="Igual con los colores; se pueden combinar con las tallas." />
            </div>
          </section>
          <section class="tarjeta">
            <h2 class="titulo">Trazabilidad (alimentación, medicamentos)</h2>
            <Casilla id="variantes-trazabilidad" etiqueta="Habilitar trazabilidad" bind:checked={config.usar_trazabilidad}
              descripcion="Existencias por lote y caducidad; las compras dan entrada a los lotes y las ventas los consumen." />
          </section>
          <p class="col-span-2 text-[12px] text-texto-2">
            A diferencia de FactuCont, activar o desactivar no reestructura la base de datos ni borra nada: se puede
            cambiar en cualquier momento. Cada artículo elige después sus tallas, colores o lotes en su ficha.
          </p>
        </div>
      {:else if pestana === "tallas"}
        <table class="tabla max-w-xl" data-tutorial="variantes-tallas-tabla">
          <thead><tr><th class="w-12">#</th><th>Talla</th><th>Equivalencia en códigos de barras</th><th></th></tr></thead>
          <tbody>
            {#each config.tallas as talla, i (i)}
              <tr data-fila={i}>
                <td class="text-right text-texto-2 tabular-nums">{i + 1}</td>
                <td><input class="celda uppercase" maxlength="4" aria-label="Talla {i + 1}" bind:value={talla.nombre} /></td>
                <td><input class="celda tabular-nums" maxlength="6" aria-label="Equivalencia de la talla {i + 1}" bind:value={talla.codigo} /></td>
                {@render botonesFila(config.tallas, i, `la talla ${talla.nombre}`)}
              </tr>
            {/each}
          </tbody>
        </table>
        <button type="button" class="boton boton-secundario mt-3" data-tutorial="variantes-anadir" onclick={anadir}><Icono nombre="mas" tamano={14} /> Añadir talla <kbd>Ins</kbd></button>
      {:else if pestana === "colores"}
        <table class="tabla max-w-4xl" data-tutorial="variantes-colores-tabla">
          <thead>
            <tr><th class="w-10"></th><th>Color</th><th class="w-28">Principal</th><th class="w-28">Secundario</th><th class="w-48">Patrón</th><th class="w-28">Equivalencia</th><th></th></tr>
          </thead>
          <tbody>
            {#each config.colores as color, i (i)}
              <tr data-fila={i}>
                <td class="text-center"><MuestraColor {color} /></td>
                <td><input class="celda" maxlength="20" aria-label="Nombre del color {i + 1}" bind:value={color.nombre} /></td>
                <td><input class="celda uppercase tabular-nums" maxlength="7" aria-label="Color principal de {color.nombre}" bind:value={color.principal} /></td>
                <td>
                  <input class="celda uppercase tabular-nums" maxlength="7" aria-label="Segundo color de {color.nombre}" placeholder={color.patron === "liso" ? "—" : "#RRGGBB"}
                    disabled={color.patron === "liso"} bind:value={color.secundario} />
                </td>
                <td class="celda-selector"><Selector id="color-{i}-patron" opciones={PATRONES} bind:valor={color.patron} /></td>
                <td><input class="celda tabular-nums" maxlength="6" aria-label="Equivalencia del color {color.nombre}" bind:value={color.codigo} /></td>
                {@render botonesFila(config.colores, i, `el color ${color.nombre}`)}
              </tr>
            {/each}
          </tbody>
        </table>
        <button type="button" class="boton boton-secundario mt-3" data-tutorial="variantes-anadir" onclick={anadir}><Icono nombre="mas" tamano={14} /> Añadir color <kbd>Ins</kbd></button>
      {:else if pestana === "existencias"}
        <div class="mb-3 flex items-center gap-4">
          <Casilla id="variantes-bajo-minimos" etiqueta="Solo bajo mínimos" bind:checked={bajoMinimos} oncambio={cargarExistencias} />
          <p class="text-[12px] text-texto-2">Cada combinación se trata como un artículo independiente.</p>
        </div>
        <table class="tabla max-w-5xl" data-tutorial="variantes-existencias">
          <thead>
            <tr><th class="w-28">Código</th><th>Descripción</th><th class="w-20">Talla</th><th class="w-32">Color</th>
              <th class="w-24 numero">Entradas</th><th class="w-24 numero">Salidas</th><th class="w-24 numero">Existencias</th><th class="w-24 numero">Mínimo</th></tr>
          </thead>
          <tbody>
            {#each existencias as f (`${f.articulo_id}/${f.talla}/${f.color}`)}
              {@const color = config.colores.find((c) => c.nombre === f.color)}
              <tr class:bajo={Number(f.existencias) < Number(f.minimas)}>
                <td class="px-2 tabular-nums text-texto-2">{f.codigo}</td>
                <td class="px-2 font-medium">{f.descripcion}</td>
                <td class="px-2">{f.talla || "Genérica"}</td>
                <td class="px-2"><span class="flex items-center gap-2">{#if color}<MuestraColor {color} tamano={14} />{/if}{f.color || "Genérico"}</span></td>
                <td class="numero">{formatear(f.entradas)}</td>
                <td class="numero">{formatear(f.salidas)}</td>
                <td class="numero font-medium">{formatear(f.existencias)}</td>
                <td class="numero text-texto-2">{formatear(f.minimas)}</td>
              </tr>
            {:else}
              <tr><td colspan="8" class="py-6 text-center text-texto-2">Ningún artículo usa tallas ni colores todavía.</td></tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <div class="grid max-w-5xl grid-cols-5 gap-6">
          <div class="col-span-3">
            <p class="mb-3 text-[13px] text-texto-2">
              Un código de barras compuesto lleva el artículo (<b>A</b>), la talla (<b>T</b>) y el color (<b>C</b>); las cifras
              son fijas. Con 12 posiciones numéricas se añade el control y es un EAN-13. Al leer, los patrones se prueban en
              orden; el Estándar se usa al imprimir etiquetas.
            </p>
            <table class="tabla" data-tutorial="variantes-patrones">
              <thead><tr><th>Patrón</th><th>Plantilla</th><th></th></tr></thead>
              <tbody>
                {#each config.patrones as patron, i (i)}
                  <tr data-fila={i}>
                    <td><input class="celda" aria-label="Nombre del patrón {i + 1}" readonly={i === 0} bind:value={patron.nombre} /></td>
                    <td><input class="celda uppercase tabular-nums tracking-wider" maxlength="20" aria-label="Plantilla del patrón {patron.nombre}" bind:value={patron.plantilla} /></td>
                    {@render botonesFila(config.patrones, i, `el patrón ${patron.nombre}`, i === 0)}
                  </tr>
                {/each}
              </tbody>
            </table>
            <button type="button" class="boton boton-secundario mt-3" data-tutorial="variantes-anadir" onclick={anadir}><Icono nombre="mas" tamano={14} /> Añadir patrón <kbd>Ins</kbd></button>
          </div>
          <section class="tarjeta col-span-2 self-start" data-tutorial="variantes-leer">
            <h2 class="titulo">Probar la lectura</h2>
            <form class="flex gap-2" onsubmit={(e) => { e.preventDefault(); probarLectura(); }}>
              <input class="entrada tabular-nums" aria-label="Código leído" placeholder="Código leído con el lector" bind:value={leido} />
              <button type="submit" class="boton boton-secundario" data-tutorial="variantes-leer-boton">Leer</button>
            </form>
            {#if lectura === null}
              <p class="mt-3 text-[13px] text-peligro">Ningún patrón ni artículo reconoce ese código.</p>
            {:else if lectura}
              <dl class="mt-3 grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 text-[13px]">
                <dt class="text-texto-2">Artículo</dt><dd>{lectura.codigo} · {lectura.descripcion}</dd>
                <dt class="text-texto-2">Talla</dt><dd>{lectura.talla || "—"}</dd>
                <dt class="text-texto-2">Color</dt><dd>{lectura.color || "—"}</dd>
                <dt class="text-texto-2">Patrón</dt><dd>{lectura.patron || "código del artículo"}</dd>
              </dl>
            {/if}
            <p class="mt-3 text-[12px] text-texto-2">Usa la configuración guardada.</p>
          </section>
        </div>
      {/if}
    {/if}
  </div>
</div>

<BarraAtajos {atajos} />

{#if aviso}
  <div role="status" transition:fly={{ y: 8, duration: 150 }}
    class="fixed right-6 bottom-12 z-20 flex items-center gap-2 rounded-md border border-borde bg-superficie px-3 py-2 text-[13px] shadow-panel">
    <Icono nombre="hecho" clase="text-acento" />
    {aviso}
  </div>
{/if}

<style>
  .tarjeta {
    border: 1px solid var(--borde);
    border-radius: 0.5rem;
    background: var(--superficie);
    padding: 0.875rem 1rem 1rem;
    min-width: 0;
  }
  .titulo {
    margin-bottom: 0.75rem;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--texto-secundario);
  }
  .tabla {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
    border: 1px solid var(--borde);
    border-radius: 0.5rem;
    background: var(--superficie);
    font-size: 13px;
  }
  .tabla th {
    height: 2rem;
    padding: 0 0.5rem;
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
    padding: 0 0.25rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
  }
  .tabla tbody tr:last-child td {
    border-bottom: none;
  }
  .celda {
    width: 100%;
    height: 1.75rem;
    padding: 0 0.375rem;
    border: 1px solid transparent;
    border-radius: 0.25rem;
    background: transparent;
    color: inherit;
  }
  .celda:hover:not([readonly]):not(:disabled) {
    border-color: var(--borde);
  }
  .celda:focus {
    outline: none;
    border-color: var(--acento);
    background: var(--superficie);
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--acento) 20%, transparent);
  }
  .celda:disabled {
    opacity: 0.5;
  }
  .celda-selector :global(.entrada) {
    height: 1.75rem;
    border-color: transparent;
    background: transparent;
  }
  .numero {
    padding: 0 0.5rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .tabla th.numero {
    text-align: right;
  }
  tr.bajo td {
    color: var(--peligro);
  }
  .accion {
    display: inline-grid;
    width: 1.75rem;
    height: 1.75rem;
    place-items: center;
    border-radius: 0.25rem;
    color: var(--texto-secundario);
  }
  .accion:hover:not(:disabled) {
    background: var(--fondo);
    color: var(--texto);
  }
  .accion.peligro:hover:not(:disabled) {
    color: var(--peligro);
  }
  .accion:disabled {
    opacity: 0.3;
  }
</style>
