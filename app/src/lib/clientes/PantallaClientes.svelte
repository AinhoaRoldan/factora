<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fly } from "svelte/transition";
  import * as api from "../api";
  import { esEditable } from "../acciones";
  import { mensajeError } from "../errores";
  import type { Cliente } from "../tipos";
  import BarraAtajos, { type Atajo } from "../componentes/BarraAtajos.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import EditorCliente from "./EditorCliente.svelte";

  const ESPERA_BUSQUEDA_MS = 200;
  const FILAS_POR_PAGINA = 15;

  let filtro = $state("");
  let clientes = $state<Cliente[]>([]);
  let seleccionado = $state<number | null>(null);
  let cargando = $state(true);
  let errorLista = $state<string | null>(null);
  /** `undefined` = editor cerrado; `null` = alta. */
  let editando = $state<number | null | undefined>(undefined);
  let aBorrar = $state<Cliente | null>(null);
  let borrando = $state(false);
  let errorBorrado = $state<string | null>(null);
  let aviso = $state<string | null>(null);

  let buscador: HTMLInputElement;
  let tabla: HTMLTableElement;
  let peticion = 0;
  let temporizadorBusqueda: ReturnType<typeof setTimeout> | undefined;
  let temporizadorAviso: ReturnType<typeof setTimeout> | undefined;

  const indice = $derived(clientes.findIndex((c) => c.id === seleccionado));
  const actual = $derived(indice >= 0 ? clientes[indice] : null);
  const editorAbierto = $derived(editando !== undefined);

  const atajos = $derived<Atajo[]>(
    editorAbierto
      ? [
          { teclas: ["Ctrl+Intro"], accion: "Guardar" },
          { teclas: ["Intro"], accion: "Campo siguiente" },
          { teclas: ["Esc"], accion: "Cancelar" },
        ]
      : [
          { teclas: ["Ins"], accion: "Nuevo" },
          { teclas: ["Intro"], accion: "Editar" },
          { teclas: ["Supr"], accion: "Borrar" },
          { teclas: ["↑", "↓"], accion: "Moverse" },
          { teclas: ["Ctrl+F", "/"], accion: "Buscar" },
        ],
  );

  onMount(() => {
    cargar();
    buscador.focus();
  });

  /** Recarga la lista con el filtro actual; descarta respuestas de búsquedas anteriores. */
  async function cargar(seleccionar: number | null = seleccionado) {
    const numero = ++peticion;
    try {
      const lista = await api.clientes.listar(filtro);
      if (numero !== peticion) return;
      clientes = lista;
      errorLista = null;
      seleccionado = lista.some((c) => c.id === seleccionar) ? seleccionar : (lista[0]?.id ?? null);
      await mostrarSeleccion();
    } catch (e) {
      if (numero === peticion) errorLista = mensajeError(e);
    } finally {
      if (numero === peticion) cargando = false;
    }
  }

  function buscar() {
    clearTimeout(temporizadorBusqueda);
    temporizadorBusqueda = setTimeout(() => cargar(), ESPERA_BUSQUEDA_MS);
  }

  function limpiarBusqueda() {
    filtro = "";
    clearTimeout(temporizadorBusqueda);
    cargar();
    buscador.focus();
  }

  async function mostrarSeleccion() {
    await tick();
    if (seleccionado !== null) document.getElementById(`cliente-fila-${seleccionado}`)?.scrollIntoView({ block: "nearest" });
  }

  function seleccionar(posicion: number) {
    if (clientes.length === 0) return;
    seleccionado = clientes[Math.max(0, Math.min(clientes.length - 1, posicion))].id;
    mostrarSeleccion();
  }

  function avisar(texto: string) {
    aviso = texto;
    clearTimeout(temporizadorAviso);
    temporizadorAviso = setTimeout(() => (aviso = null), 2500);
  }

  function nuevo() {
    editando = null;
  }

  function editar() {
    if (actual) editando = actual.id;
  }

  async function cerrarEditor() {
    editando = undefined;
    await tick();
    tabla?.focus();
  }

  async function guardado(cliente: Cliente) {
    const alta = editando === null;
    editando = undefined;
    avisar(`${alta ? "Creado" : "Guardado"} el cliente ${cliente.codigo} · ${cliente.nombre}`);
    await cargar(cliente.id);
    tabla?.focus();
  }

  function pedirBorrado() {
    if (!actual) return;
    errorBorrado = null;
    aBorrar = actual;
  }

  async function cancelarBorrado() {
    aBorrar = null;
    await tick();
    tabla?.focus();
  }

  async function borrar() {
    if (!aBorrar || borrando) return;
    const cliente = aBorrar;
    const posicion = clientes.findIndex((c) => c.id === cliente.id);
    const vecino = clientes[posicion + 1] ?? clientes[posicion - 1] ?? null;
    borrando = true;
    try {
      await api.clientes.borrar(cliente.id);
      aBorrar = null;
      avisar(`Borrado el cliente ${cliente.codigo} · ${cliente.nombre}`);
      await cargar(vecino?.id ?? null);
      tabla?.focus();
    } catch (e) {
      errorBorrado = mensajeError(e);
    } finally {
      borrando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (editorAbierto || aBorrar) return;
    const enBuscador = e.target === buscador;
    const enCampo = esEditable(e.target);

    if ((e.ctrlKey && e.key.toLowerCase() === "f") || (e.key === "/" && !enCampo)) {
      e.preventDefault();
      buscador.focus();
      buscador.select();
      return;
    }
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.key === "Insert") {
      e.preventDefault();
      nuevo();
      return;
    }
    // Las teclas propias de botones, enlaces y campos de texto (salvo el buscador) no son atajos.
    if (enCampo && !enBuscador) return;
    if (e.target instanceof HTMLElement && e.target.closest("button, a")) return;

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
        seleccionar(clientes.length - 1);
        break;
      case "Enter":
        editar();
        break;
      case "Delete":
        if (enBuscador) return;
        pedirBorrado();
        break;
      case "Escape":
        if (!filtro) return;
        limpiarBusqueda();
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
    <div class="min-w-0">
      <h1 class="text-xl font-semibold tracking-tight">Clientes</h1>
    </div>
    <div class="ml-auto flex items-center gap-2">
      <button type="button" class="boton boton-secundario" disabled={!actual} onclick={editar} title="Editar (Intro)">
        <Icono nombre="editar" /> Editar
      </button>
      <button type="button" class="boton boton-secundario" disabled={!actual} onclick={pedirBorrado} title="Borrar (Supr)">
        <Icono nombre="borrar" /> Borrar
      </button>
      <button type="button" class="boton boton-primario" onclick={nuevo} title="Nuevo cliente (Ins)">
        <Icono nombre="mas" /> Nuevo cliente
      </button>
    </div>
  </header>

  <div class="flex items-center gap-3">
    <div class="relative w-full max-w-md">
      <label for="buscar-clientes" class="sr-only">Buscar clientes</label>
      <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-texto-2" />
      <input
        id="buscar-clientes"
        bind:this={buscador}
        bind:value={filtro}
        oninput={buscar}
        type="search"
        autocomplete="off"
        spellcheck="false"
        placeholder="Buscar por código, nombre, nombre fiscal o NIF"
        aria-controls="tabla-clientes"
        class="entrada pr-8 pl-8"
      />
      {#if !filtro}
        <kbd class="pointer-events-none absolute top-1/2 right-2 -translate-y-1/2" aria-hidden="true">/</kbd>
      {/if}
    </div>
    <p class="ml-auto text-[12px] text-texto-2" role="status" aria-live="polite">
      {#if !cargando}
        {clientes.length}
        {filtro.trim()
          ? clientes.length === 1
            ? "resultado"
            : "resultados"
          : clientes.length === 1
            ? "cliente"
            : "clientes"}
      {/if}
    </p>
  </div>

  <div class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-borde bg-superficie">
    {#if errorLista}
      <div role="alert" class="flex items-center gap-2 border-b border-borde bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" />
        {errorLista}
        <button type="button" class="ml-auto underline" onclick={() => cargar()}>Reintentar</button>
      </div>
    {/if}

    <div class="min-h-0 flex-1 overflow-auto">
      <table
        id="tabla-clientes"
        bind:this={tabla}
        role="grid"
        aria-label="Clientes"
        aria-rowcount={clientes.length}
        aria-activedescendant={seleccionado !== null ? `cliente-fila-${seleccionado}` : undefined}
        tabindex="0"
        class="tabla w-full table-fixed border-separate border-spacing-0 text-[13px]"
      >
        <colgroup>
          <col class="w-24" />
          <col />
          <col class="w-32" />
          <col class="w-44" />
          <col class="w-32" />
          <col class="w-60" />
        </colgroup>
        <thead>
          <tr>
            <th scope="col">Código</th>
            <th scope="col">Nombre</th>
            <th scope="col">NIF</th>
            <th scope="col">Población</th>
            <th scope="col">Teléfono</th>
            <th scope="col">Email</th>
          </tr>
        </thead>
        <tbody>
          {#each clientes as cliente (cliente.id)}
            <tr
              id="cliente-fila-{cliente.id}"
              aria-selected={cliente.id === seleccionado}
              onclick={() => (seleccionado = cliente.id)}
              ondblclick={() => {
                seleccionado = cliente.id;
                editar();
              }}
            >
              <td class="tabular-nums text-texto-2">{cliente.codigo}</td>
              <td>
                <span class="font-medium">{cliente.nombre}</span>
                {#if cliente.nombre_fiscal && cliente.nombre_fiscal !== cliente.nombre}
                  <span class="ml-1.5 text-texto-2">{cliente.nombre_fiscal}</span>
                {/if}
              </td>
              <td class="tabular-nums">{cliente.nif}</td>
              <td>{cliente.poblacion}</td>
              <td class="tabular-nums">{cliente.telefono}</td>
              <td class="text-texto-2">{cliente.email}</td>
            </tr>
          {/each}
        </tbody>
      </table>

      {#if !cargando && !errorLista && clientes.length === 0}
        <div class="flex flex-col items-center px-6 py-16 text-center">
          <div class="mb-3 grid size-12 place-items-center rounded-full bg-fondo text-texto-2">
            <Icono nombre={filtro.trim() ? "buscar" : "clientes"} tamano={22} />
          </div>
          {#if filtro.trim()}
            <p class="font-medium">Ningún cliente coincide con «{filtro.trim()}»</p>
            <p class="mt-1 text-[13px] text-texto-2">Prueba con otra parte del nombre, el código o el NIF.</p>
            <button type="button" class="boton boton-secundario mt-4" onclick={limpiarBusqueda}>
              Limpiar búsqueda <kbd>Esc</kbd>
            </button>
          {:else}
            <p class="font-medium">Todavía no hay clientes</p>
            <p class="mt-1 text-[13px] text-texto-2">Da de alta el primero para empezar a hacer presupuestos y facturas.</p>
            <button type="button" class="boton boton-primario mt-4" onclick={nuevo}>
              <Icono nombre="mas" /> Nuevo cliente
            </button>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</div>

<BarraAtajos {atajos} />

{#if editando !== undefined}
  <EditorCliente id={editando} onguardado={guardado} oncerrar={cerrarEditor} />
{/if}

{#if aBorrar}
  <Confirmacion
    titulo="¿Borrar este cliente?"
    mensaje="Se borrará {aBorrar.codigo} · {aBorrar.nombre}. Esta acción no se puede deshacer."
    textoConfirmar={borrando ? "Borrando…" : "Borrar"}
    ocupado={borrando}
    error={errorBorrado}
    onconfirmar={borrar}
    oncancelar={cancelarBorrado}
  />
{/if}

{#if aviso}
  <div
    role="status"
    transition:fly={{ y: 8, duration: 150 }}
    class="fixed right-6 bottom-12 z-20 flex items-center gap-2 rounded-md border border-borde bg-superficie px-3 py-2 text-[13px] shadow-panel"
  >
    <Icono nombre="hecho" clase="text-acento" />
    {aviso}
  </div>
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
    height: 2.125rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tabla tbody tr:hover td {
    background: color-mix(in srgb, var(--fondo) 70%, var(--superficie));
  }
  .tabla tbody tr[aria-selected="true"] td {
    background: var(--acento-suave);
  }
  /* La barra de acento indica que el foco del teclado está en la tabla. */
  .tabla:focus tbody tr[aria-selected="true"] td:first-child {
    box-shadow: inset 3px 0 0 var(--acento);
  }
  .tabla:focus {
    outline: none;
  }
</style>
