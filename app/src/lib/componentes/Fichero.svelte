<script lang="ts" module>
  export interface Columna {
    etiqueta: string;
    /** Clase del <col> (ancho), p. ej. "w-24". Sin clase la columna ocupa el resto. */
    ancho?: string;
    derecha?: boolean;
  }

  export interface PropsEditor<R> {
    /** `null` = alta. */
    id: number | null;
    onguardado: (registro: R) => void;
    oncerrar: () => void;
  }
</script>

<script lang="ts" generics="T extends { id: number }">
  import { onMount, tick, type Snippet } from "svelte";
  import { fly } from "svelte/transition";
  import { esEditable } from "../acciones";
  import { mensajeError } from "../errores";
  import BarraAtajos, { type Atajo } from "./BarraAtajos.svelte";
  import Confirmacion from "./Confirmacion.svelte";
  import Icono, { type NombreIcono } from "./Icono.svelte";
  import { VentanaFilas } from "./ventana.svelte";

  // Ventana de fichero de FactuCont (clientes, artículos, proveedores, agentes…): lista con
  // búsqueda, selección por teclado, Ins = nuevo, Intro = editar, Supr = borrar (con
  // confirmación) y barra de atajos. Cada fichero aporta las columnas, la fila y su editor.

  const ESPERA_BUSQUEDA_MS = 200;
  const FILAS_POR_PAGINA = 15;
  // Con muchas filas (miles) solo se pintan las que se ven más unas de margen: pintar las 10.000
  // de golpe bloqueaba la ventana más de un minuto (ver «Mediciones» en docs/escalado-200-empresas.md).
  const vent = new VentanaFilas();

  let {
    prefijo,
    titulo,
    singular,
    textoNuevo,
    icono,
    textoBusqueda,
    columnas,
    vacio,
    cargar,
    borrar,
    describir,
    fila,
    editor,
    acciones,
    filtros,
    bloqueado = false,
    atajosExtra = [],
    onteclado,
  }: {
    /** Prefijo de los id del DOM ("cliente"). */
    prefijo: string;
    titulo: string;
    /** Nombre del registro en los avisos ("cliente", "artículo"). */
    singular: string;
    textoNuevo: string;
    icono: NombreIcono;
    textoBusqueda: string;
    columnas: Columna[];
    vacio: { titulo: string; texto: string };
    cargar: (filtro: string) => Promise<T[]>;
    borrar: (registro: T) => Promise<void>;
    /** "000001 · Ferretería Núñez" */
    describir: (registro: T) => string;
    /** Celdas (<td>) de una fila. */
    fila: Snippet<[T]>;
    editor: Snippet<[PropsEditor<T>]>;
    /** Botones adicionales de la cabecera. */
    acciones?: Snippet<[T | null]>;
    /** Controles adicionales junto al buscador. */
    filtros?: Snippet;
    /** Un diálogo externo está abierto: no responder al teclado. */
    bloqueado?: boolean;
    atajosExtra?: Atajo[];
    /** Atajos propios del fichero; devuelve `true` si ha atendido la tecla. */
    onteclado?: (e: KeyboardEvent) => boolean;
  } = $props();

  let filtro = $state("");
  // Sin proxy profundo: la lista se sustituye entera al recargar y con miles de filas el proxy
  // de cada registro (y su seguimiento) costaba más de un segundo por pulsación de tecla.
  let registros = $state.raw<T[]>([]);
  let seleccionado = $state<number | null>(null);
  let cargando = $state(true);
  let errorLista = $state<string | null>(null);
  /** `undefined` = editor cerrado; `null` = alta. */
  let editando = $state<number | null | undefined>(undefined);
  let aBorrar = $state<T | null>(null);
  let borrando = $state(false);
  let errorBorrado = $state<string | null>(null);
  let aviso = $state<string | null>(null);

  let buscador: HTMLInputElement;
  let tabla = $state<HTMLTableElement>();
  /** Contenedor con la barra de desplazamiento (la cabecera de la tabla va fija dentro de él). */
  let contenedor = $state<HTMLDivElement>();
  let peticion = 0;
  let temporizadorBusqueda: ReturnType<typeof setTimeout> | undefined;
  let temporizadorAviso: ReturnType<typeof setTimeout> | undefined;

  const indice = $derived(registros.findIndex((r) => r.id === seleccionado));
  const actual = $derived(indice >= 0 ? registros[indice] : null);
  const editorAbierto = $derived(editando !== undefined);
  const idTabla = $derived(`tabla-${prefijo}`);
  const virtual = $derived(vent.activa(registros.length));
  /** Filas que se pintan: todas, o las visibles con margen. */
  const ventana = $derived(vent.rango(registros.length));
  const rellenos = $derived(vent.rellenos(registros.length, ventana));
  const filasVisibles = $derived(registros.slice(ventana.inicio, ventana.fin));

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
          ...atajosExtra,
        ],
  );

  onMount(() => {
    recargar();
    buscador.focus();
  });

  // Al cambiar la lista (con muchas filas) se vuelve a medir una fila real.
  $effect(() => {
    registros;
    if (virtual) tick().then(() => vent.medir(tabla));
  });

  /** Recarga la lista con el filtro actual; descarta respuestas de búsquedas anteriores. */
  export async function recargar(seleccionar: number | null = seleccionado) {
    const numero = ++peticion;
    try {
      const lista = await cargar(filtro);
      if (numero !== peticion) return;
      registros = lista;
      errorLista = null;
      seleccionado = lista.some((r) => r.id === seleccionar) ? seleccionar : (lista[0]?.id ?? null);
      await mostrarSeleccion();
    } catch (e) {
      if (numero === peticion) errorLista = mensajeError(e);
    } finally {
      if (numero === peticion) cargando = false;
    }
  }

  /** Muestra un aviso breve en la esquina (resultado de una operación). */
  export function avisar(texto: string) {
    aviso = texto;
    clearTimeout(temporizadorAviso);
    temporizadorAviso = setTimeout(() => (aviso = null), 2500);
  }

  /** Devuelve el foco a la lista (al cerrar un diálogo externo). */
  export async function enfocar() {
    await tick();
    tabla?.focus();
  }

  function buscar() {
    clearTimeout(temporizadorBusqueda);
    temporizadorBusqueda = setTimeout(() => recargar(), ESPERA_BUSQUEDA_MS);
  }

  function limpiarBusqueda() {
    filtro = "";
    clearTimeout(temporizadorBusqueda);
    recargar();
    buscador.focus();
  }

  async function mostrarSeleccion() {
    await tick();
    if (seleccionado === null) return;
    if (!virtual || !contenedor) {
      document.getElementById(`${prefijo}-fila-${seleccionado}`)?.scrollIntoView({ block: "nearest" });
      return;
    }
    // La fila puede no estar pintada: se coloca el desplazamiento por cálculo.
    const posicion = registros.findIndex((r) => r.id === seleccionado);
    if (posicion >= 0) vent.mostrar(contenedor, posicion);
  }

  function seleccionar(posicion: number) {
    if (registros.length === 0) return;
    seleccionado = registros[Math.max(0, Math.min(registros.length - 1, posicion))].id;
    mostrarSeleccion();
  }

  function nuevo() {
    editando = null;
  }

  function editar() {
    if (actual) editando = actual.id;
  }

  async function cerrarEditor() {
    editando = undefined;
    await enfocar();
  }

  async function guardado(registro: T) {
    const alta = editando === null;
    editando = undefined;
    avisar(`${alta ? "Creado" : "Guardado"} el ${singular} ${describir(registro)}`);
    await recargar(registro.id);
    tabla?.focus();
  }

  function pedirBorrado() {
    if (!actual) return;
    errorBorrado = null;
    aBorrar = actual;
  }

  async function cancelarBorrado() {
    aBorrar = null;
    await enfocar();
  }

  async function confirmarBorrado() {
    if (!aBorrar || borrando) return;
    const registro = aBorrar;
    const posicion = registros.findIndex((r) => r.id === registro.id);
    const vecino = registros[posicion + 1] ?? registros[posicion - 1] ?? null;
    borrando = true;
    try {
      await borrar(registro);
      aBorrar = null;
      avisar(`Borrado el ${singular} ${describir(registro)}`);
      await recargar(vecino?.id ?? null);
      tabla?.focus();
    } catch (e) {
      errorBorrado = mensajeError(e);
    } finally {
      borrando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (editorAbierto || aBorrar || bloqueado) return;
    const enBuscador = e.target === buscador;
    const enCampo = esEditable(e.target);

    if ((e.ctrlKey && e.key.toLowerCase() === "f") || (e.key === "/" && !enCampo)) {
      e.preventDefault();
      buscador.focus();
      buscador.select();
      return;
    }
    if (onteclado?.(e)) {
      e.preventDefault();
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
    if (e.target instanceof HTMLElement && e.target.closest("button, a, [role=menu]")) return;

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
        seleccionar(registros.length - 1);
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
      <h1 class="text-xl font-semibold tracking-tight">{titulo}</h1>
    </div>
    <div class="ml-auto flex items-center gap-2">
      {@render acciones?.(actual)}
      <button type="button" class="boton boton-secundario" disabled={!actual} onclick={editar} title="Editar (Intro)" data-tutorial="editar">
        <Icono nombre="editar" /> Editar
      </button>
      <button type="button" class="boton boton-secundario" disabled={!actual} onclick={pedirBorrado} title="Borrar (Supr)" data-tutorial="borrar">
        <Icono nombre="borrar" /> Borrar
      </button>
      <button type="button" class="boton boton-primario" onclick={nuevo} title="{textoNuevo} (Ins)" data-tutorial="nuevo">
        <Icono nombre="mas" /> {textoNuevo}
      </button>
    </div>
  </header>

  <div class="flex items-center gap-3">
    <div class="relative w-full max-w-md" data-tutorial="buscar">
      <label for="buscar-{prefijo}" class="sr-only">Buscar</label>
      <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-texto-2" />
      <input
        id="buscar-{prefijo}"
        bind:this={buscador}
        bind:value={filtro}
        oninput={buscar}
        type="search"
        autocomplete="off"
        spellcheck="false"
        placeholder={textoBusqueda}
        aria-controls={idTabla}
        class="entrada pr-8 pl-8"
      />
      {#if !filtro}
        <kbd class="pointer-events-none absolute top-1/2 right-2 -translate-y-1/2" aria-hidden="true">/</kbd>
      {/if}
    </div>
    {@render filtros?.()}
    <p class="ml-auto text-[12px] whitespace-nowrap text-texto-2" role="status" aria-live="polite" data-tutorial="recuento">
      {#if !cargando}
        {registros.length}
        {registros.length === 1 ? "registro" : "registros"}
      {/if}
    </p>
  </div>

  <div class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-borde bg-superficie" data-tutorial="lista">
    {#if errorLista}
      <div role="alert" class="flex items-center gap-2 border-b border-borde bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" />
        {errorLista}
        <button type="button" class="ml-auto underline" onclick={() => recargar()}>Reintentar</button>
      </div>
    {/if}

    <div
      class="min-h-0 flex-1 overflow-auto"
      bind:this={contenedor}
      bind:clientHeight={vent.altoVisible}
      onscroll={() => (vent.desplazamiento = contenedor?.scrollTop ?? 0)}
    >
      <table
        id={idTabla}
        bind:this={tabla}
        role="grid"
        aria-label={titulo}
        aria-rowcount={registros.length + 1}
        aria-activedescendant={seleccionado !== null ? `${prefijo}-fila-${seleccionado}` : undefined}
        tabindex="0"
        class="tabla w-full table-fixed border-separate border-spacing-0 text-[13px]"
      >
        <colgroup>
          {#each columnas as columna (columna.etiqueta)}
            <col class={columna.ancho} />
          {/each}
        </colgroup>
        <thead>
          <tr>
            {#each columnas as columna (columna.etiqueta)}
              <th scope="col" class={columna.derecha ? "derecha" : undefined}>{columna.etiqueta}</th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#if ventana.inicio > 0}
            <tr class="relleno" aria-hidden="true" style:height="{rellenos.antes}px"><td colspan={columnas.length}></td></tr>
          {/if}
          {#each filasVisibles as registro, i (registro.id)}
            <tr
              id="{prefijo}-fila-{registro.id}"
              aria-rowindex={ventana.inicio + i + 2}
              aria-selected={registro.id === seleccionado}
              onclick={() => (seleccionado = registro.id)}
              ondblclick={() => {
                seleccionado = registro.id;
                editar();
              }}
            >
              {@render fila(registro)}
            </tr>
          {/each}
          {#if ventana.fin < registros.length}
            <tr class="relleno" aria-hidden="true" style:height="{rellenos.despues}px"><td colspan={columnas.length}></td></tr>
          {/if}
        </tbody>
      </table>

      {#if !cargando && !errorLista && registros.length === 0}
        <div class="flex flex-col items-center px-6 py-16 text-center">
          <div class="mb-3 grid size-12 place-items-center rounded-full bg-fondo text-texto-2">
            <Icono nombre={filtro.trim() ? "buscar" : icono} tamano={22} />
          </div>
          {#if filtro.trim()}
            <p class="font-medium">Nada coincide con «{filtro.trim()}»</p>
            <p class="mt-1 text-[13px] text-texto-2">Prueba con otra parte del texto o del código.</p>
            <button type="button" class="boton boton-secundario mt-4" onclick={limpiarBusqueda}>
              Limpiar búsqueda <kbd>Esc</kbd>
            </button>
          {:else}
            <p class="font-medium">{vacio.titulo}</p>
            <p class="mt-1 text-[13px] text-texto-2">{vacio.texto}</p>
            <button type="button" class="boton boton-primario mt-4" onclick={nuevo}>
              <Icono nombre="mas" /> {textoNuevo}
            </button>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</div>

<BarraAtajos {atajos} />

{#if editando !== undefined}
  {@render editor({ id: editando, onguardado: guardado, oncerrar: cerrarEditor })}
{/if}

{#if aBorrar}
  <Confirmacion
    titulo="¿Borrar este {singular}?"
    mensaje="Se borrará {describir(aBorrar)}. Esta acción no se puede deshacer."
    textoConfirmar={borrando ? "Borrando…" : "Borrar"}
    ocupado={borrando}
    error={errorBorrado}
    onconfirmar={confirmarBorrado}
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
  .tabla th.derecha {
    text-align: right;
  }
  .tabla :global(td) {
    height: 2.125rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tabla :global(td.derecha) {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  /* Filas vacías que sustituyen a las que no se pintan: solo ocupan su alto. */
  .tabla tbody tr.relleno :global(td) {
    height: auto;
    padding: 0;
    border: 0;
  }
  .tabla tbody tr:hover :global(td) {
    background: color-mix(in srgb, var(--fondo) 70%, var(--superficie));
  }
  .tabla tbody tr[aria-selected="true"] :global(td) {
    background: var(--acento-suave);
  }
  /* La barra de acento indica que el foco del teclado está en la tabla. */
  .tabla:focus tbody tr[aria-selected="true"] :global(td:first-child) {
    box-shadow: inset 3px 0 0 var(--acento);
  }
  .tabla:focus {
    outline: none;
  }
</style>
