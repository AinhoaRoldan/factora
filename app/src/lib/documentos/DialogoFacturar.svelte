<script lang="ts">
  import { onMount, untrack } from "svelte";
  import * as api from "../api";
  import { errorDe, mensajeError } from "../errores";
  import { esCero, formatearFecha, formatearImporte, hoyIso, sumarImportes } from "../numeros";
  import { terceroVacio, type Cliente, type Documento, type ResumenDocumento, type Tercero, type TipoDocumento } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoFecha from "../componentes/CampoFechaCalendario.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Dialogo from "../componentes/DialogoAccion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";
  import BuscadorCliente from "./BuscadorCliente.svelte";
  import { TIPOS } from "./configuracion";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialFacturar } from "./tutorial";

  // Operaciones → Facturar albaranes / presupuestos / tiques / pedidos (ventana de conversión de
  // FactuCont): filtros → Buscar → Disponibles (marcados por omisión) → Añadir (Ins) →
  // Seleccionados (Supr quita) → Aceptar. Se genera un documento por cliente o proveedor.

  let {
    tipo,
    serie: serieInicial = "",
    preseleccion = [],
    onhecho,
    oncerrar,
  }: {
    tipo: TipoDocumento;
    serie?: string;
    preseleccion?: ResumenDocumento[];
    onhecho: (generados: Documento[]) => void;
    oncerrar: () => void;
  } = $props();

  const config = $derived(TIPOS[tipo]);

  usarTutorial(untrack(() => tutorialFacturar(tipo)));
  const destinos = $derived<TipoDocumento[]>(config.facturar?.destinos ?? ["factura"]);

  let series = $state<string[]>([""]);
  let serie = $state("");
  let destino = $state<TipoDocumento>("factura");
  let texto = $state("");
  let desde = $state<string | null>(null);
  let hasta = $state<string | null>(null);
  let soloPagados = $state(false);
  let disponibles = $state<ResumenDocumento[]>([]);
  let marcados = $state<number[]>([]);
  let seleccionados = $state<ResumenDocumento[]>([]);
  let activoSeleccionado = $state<number | null>(null);
  let fecha = $state<string | null>(hoyIso());
  let cabeceras = $state(true);
  let cliente = $state<Tercero>(terceroVacio());
  let buscado = $state(false);
  let error = $state<string | null>(null);
  let errorCliente = $state<string | null>(null);
  let ocupado = $state(false);

  const titulo = $derived(config.facturar?.titulo ?? "Facturar");
  const nombreDestino = $derived(TIPOS[destino].singular);
  const terceros = $derived(new Set(seleccionados.map((d) => (tipo === "tique" ? "" : `${d.tercero_id}|${d.nif}`))).size);

  onMount(async () => {
    serie = serieInicial;
    destino = destinos[0];
    seleccionados = [...preseleccion];
    try {
      const existentes = await api.documentos.series(tipo);
      series = [...new Set(["", ...existentes, serieInicial])];
    } catch {
      // La serie general siempre está.
    }
    await buscar();
  });

  async function buscar() {
    error = null;
    try {
      const lista = await api.documentos.listar({
        tipo,
        serie,
        texto,
        desde,
        hasta,
        estado: "emitido",
        sin_convertir: true,
      });
      const elegidos = new Set(seleccionados.map((d) => d.id));
      disponibles = lista.filter((d) => !elegidos.has(d.id) && (!soloPagados || esCero(d.pendiente))).reverse();
      marcados = disponibles.map((d) => d.id);
      buscado = true;
    } catch (e) {
      error = mensajeError(e);
    }
  }

  function anadir() {
    const nuevos = disponibles.filter((d) => marcados.includes(d.id));
    seleccionados = [...seleccionados, ...nuevos];
    disponibles = disponibles.filter((d) => !marcados.includes(d.id));
    marcados = [];
  }

  function quitar(id: number | null = activoSeleccionado) {
    const doc = seleccionados.find((d) => d.id === id);
    if (!doc) return;
    const i = seleccionados.indexOf(doc);
    seleccionados = seleccionados.filter((d) => d.id !== id);
    disponibles = [...disponibles, doc];
    activoSeleccionado = seleccionados[Math.min(i, seleccionados.length - 1)]?.id ?? null;
  }

  function alternar(id: number) {
    marcados = marcados.includes(id) ? marcados.filter((m) => m !== id) : [...marcados, id];
  }

  function elegirCliente(c: Cliente) {
    cliente = { ...terceroVacio(), id: c.id, nombre: c.nombre_fiscal || c.nombre, nif: c.nif };
    errorCliente = null;
  }

  async function aceptar() {
    if (ocupado) return;
    error = null;
    errorCliente = null;
    if (seleccionados.length === 0) {
      error = "Añade algún documento a la lista de seleccionados.";
      return;
    }
    if (tipo === "tique" && cliente.id === null && !cliente.nombre.trim()) {
      errorCliente = "Indica el cliente al que se factura.";
      return;
    }
    ocupado = true;
    try {
      const generados = await api.documentos.facturar(
        seleccionados.map((d) => d.id),
        destino,
        {
          fecha,
          sin_cabeceras: !cabeceras,
          tercero: tipo === "tique" ? $state.snapshot(cliente) : null,
        },
      );
      onhecho(generados);
    } catch (e) {
      const fallo = errorDe(e);
      if (fallo.tipo === "validacion" && fallo.errores.some((c) => c.campo.startsWith("tercero"))) {
        errorCliente = fallo.errores.map((c) => c.mensaje).join(". ");
      } else {
        error = mensajeError(e);
      }
    } finally {
      ocupado = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if (e.key === "Insert") {
      e.preventDefault();
      anadir();
    } else if (e.key === "Delete" && (e.target as HTMLElement).closest("#facturar-seleccionados")) {
      e.preventDefault();
      quitar();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div onkeydown={teclado}>
  <Dialogo
    {titulo}
    descripcion={tipo === "tique"
      ? "Se genera una factura a nombre del cliente indicado con todos los tiques seleccionados."
      : `Se genera ${TIPOS[destino].femenino ? "una" : "un"} ${nombreDestino} por ${config.compra ? "proveedor" : "cliente"} con todos sus documentos seleccionados.`}
    ancho="max-w-5xl"
    {oncerrar}
    onaceptar={aceptar}
  >
    <div class="grid grid-cols-12 items-end gap-3" data-tutorial="facturar-filtros">
      <Campo id="facturar-serie" etiqueta="Serie" clase="col-span-2">
        <Selector
          id="facturar-serie"
          opciones={series.map((s) => ({ valor: s, etiqueta: s || "General" }))}
          bind:valor={serie}
          oncambio={() => {
            seleccionados = [];
            buscar();
          }}
        />
      </Campo>
      <Campo id="facturar-texto" etiqueta={tipo === "tique" ? "Número" : `${config.tercero} o número`} clase="col-span-4">
        <input
          id="facturar-texto"
          class="entrada"
          autocomplete="off"
          bind:value={texto}
          onkeydown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              buscar();
            }
          }}
        />
      </Campo>
      <Campo id="facturar-desde" etiqueta="Desde" clase="col-span-2">
        <CampoFecha id="facturar-desde" bind:valor={desde} opcional />
      </Campo>
      <Campo id="facturar-hasta" etiqueta="Hasta" clase="col-span-2">
        <CampoFecha id="facturar-hasta" bind:valor={hasta} opcional />
      </Campo>
      <div class="col-span-2 flex justify-end">
        <button type="button" class="boton boton-secundario w-full justify-center" onclick={buscar} data-tutorial="facturar-buscar">
          <Icono nombre="buscar" /> Buscar
        </button>
      </div>
      <div class="col-span-12 -mt-1">
        <Casilla id="facturar-pagados" etiqueta="Solo los totalmente {config.compra ? 'pagados' : 'cobrados'}" bind:checked={soloPagados} oncambio={buscar} />
      </div>
    </div>

    <div class="mt-4 grid grid-cols-2 gap-4">
      <section aria-labelledby="facturar-disponibles-titulo" class="flex min-h-0 flex-col" data-tutorial="facturar-disponibles">
        <div class="mb-1.5 flex items-center gap-2">
          <h3 id="facturar-disponibles-titulo" class="text-[12px] font-semibold tracking-wide text-texto-2 uppercase">
            Disponibles <span class="tabular-nums">({disponibles.length})</span>
          </h3>
          <button
            type="button"
            class="ml-auto text-[12px] text-acento hover:underline"
            onclick={() => (marcados = marcados.length === disponibles.length ? [] : disponibles.map((d) => d.id))}
          >
            {marcados.length === disponibles.length && disponibles.length > 0 ? "Desmarcar todos" : "Marcar todos"}
          </button>
          <button type="button" class="boton boton-secundario h-7" disabled={marcados.length === 0} onclick={anadir} data-tutorial="facturar-anadir">
            Añadir <Icono nombre="derecha" tamano={14} /> <kbd>Ins</kbd>
          </button>
        </div>
        <div class="h-64 overflow-y-auto rounded-md border border-borde">
          {#if disponibles.length === 0}
            <p class="px-3 py-8 text-center text-[13px] text-texto-2">
              {buscado ? `No hay ${config.titulo.toLowerCase()} pendientes con esos filtros.` : "Pulsa Buscar."}
            </p>
          {:else}
            <ul class="divide-y divide-borde/60 text-[13px]">
              {#each disponibles as d (d.id)}
                <li class="flex items-center gap-2.5 px-2.5 py-1.5 hover:bg-fondo">
                  <input
                    type="checkbox"
                    class="casilla shrink-0"
                    checked={marcados.includes(d.id)}
                    onchange={() => alternar(d.id)}
                    aria-label="Marcar {config.singular} {d.numero_visible}"
                  />
                  <span class="w-20 shrink-0 font-medium tabular-nums">{d.numero_visible}</span>
                  <span class="w-20 shrink-0 tabular-nums text-texto-2">{formatearFecha(d.fecha)}</span>
                  <span class="min-w-0 flex-1 truncate">{d.tercero || "—"}</span>
                  <span class="shrink-0 tabular-nums">{formatearImporte(d.total)}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      </section>

      <section aria-labelledby="facturar-seleccionados-titulo" class="flex min-h-0 flex-col" data-tutorial="facturar-seleccionados">
        <div class="mb-1.5 flex items-center gap-2">
          <h3 id="facturar-seleccionados-titulo" class="text-[12px] font-semibold tracking-wide text-texto-2 uppercase">
            Seleccionados <span class="tabular-nums">({seleccionados.length})</span>
          </h3>
          <button type="button" class="boton boton-secundario ml-auto h-7" disabled={activoSeleccionado === null} onclick={() => quitar()}>
            Quitar <kbd>Supr</kbd>
          </button>
        </div>
        <div
          id="facturar-seleccionados"
          role="listbox"
          tabindex="0"
          aria-label="Documentos seleccionados"
          aria-activedescendant={activoSeleccionado !== null ? `facturar-sel-${activoSeleccionado}` : undefined}
          class="h-64 overflow-y-auto rounded-md border border-borde focus:border-acento focus:outline-none"
          onkeydown={(e) => {
            const i = seleccionados.findIndex((d) => d.id === activoSeleccionado);
            if (e.key === "ArrowDown" || e.key === "ArrowUp") {
              e.preventDefault();
              const j = Math.max(0, Math.min(seleccionados.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)));
              activoSeleccionado = seleccionados[j]?.id ?? null;
            }
          }}
        >
          {#if seleccionados.length === 0}
            <p class="px-3 py-8 text-center text-[13px] text-texto-2">Marca documentos y pulsa Añadir.</p>
          {:else}
            <ul class="divide-y divide-borde/60 text-[13px]">
              {#each seleccionados as d (d.id)}
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <li
                  id="facturar-sel-{d.id}"
                  role="option"
                  aria-selected={d.id === activoSeleccionado}
                  class={["flex items-center gap-2.5 px-2.5 py-1.5", d.id === activoSeleccionado ? "bg-acento-suave" : "hover:bg-fondo"]}
                  onclick={() => (activoSeleccionado = d.id)}
                  ondblclick={() => quitar(d.id)}
                >
                  <span class="w-20 shrink-0 font-medium tabular-nums">{d.numero_visible}</span>
                  <span class="w-20 shrink-0 tabular-nums text-texto-2">{formatearFecha(d.fecha)}</span>
                  <span class="min-w-0 flex-1 truncate">{d.tercero || "—"}</span>
                  <span class="shrink-0 tabular-nums">{formatearImporte(d.total)}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
        <p class="mt-1.5 text-right text-[12px] text-texto-2">
          {#if seleccionados.length > 0}
            Total {formatearImporte(sumarImportes(seleccionados.map((d) => d.total)))} ·
            {tipo === "tique" ? 1 : terceros}
            {(tipo === "tique" ? 1 : terceros) === 1 ? nombreDestino : `${nombreDestino}s`} a generar
          {/if}
        </p>
      </section>
    </div>

    <div class="mt-4 grid grid-cols-12 items-end gap-3 border-t border-borde pt-4">
      {#if destinos.length > 1}
        <div class="col-span-4 flex flex-col gap-1" data-tutorial="facturar-destino">
          <span class="text-[12px] font-medium text-texto-2">Convertir en</span>
          <Segmentado etiqueta="Convertir en" opciones={destinos.map((d) => ({ valor: d, etiqueta: TIPOS[d].singular.replace(/^./, (c) => c.toUpperCase()) }))} bind:valor={destino} />
        </div>
      {/if}
      <Campo id="facturar-fecha" etiqueta="Fecha {TIPOS[destino].femenino ? 'de la' : 'del'} {nombreDestino}" clase="col-span-3">
        <CampoFecha id="facturar-fecha" bind:valor={fecha} />
      </Campo>
      {#if tipo === "tique"}
        <Campo id="facturar-cliente" etiqueta="Cliente de la factura" error={errorCliente ?? undefined} clase="col-span-5">
          <BuscadorCliente
            id="facturar-cliente"
            bind:texto={cliente.nombre}
            invalido={Boolean(errorCliente)}
            describedby={errorCliente ? "facturar-cliente-mensaje" : undefined}
            onelegir={elegirCliente}
            onescribir={() => (cliente.id = null)}
          />
        </Campo>
      {/if}
      <div class="col-span-4 pb-1.5">
        <Casilla id="facturar-cabeceras" etiqueta="Usar cabeceras como separadores" bind:checked={cabeceras} />
      </div>
    </div>

    {#if error}
      <p role="alert" class="mt-3 flex items-start gap-2 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px" />{error}</p>
    {/if}

    {#snippet pie()}
      <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
      <button type="button" class="boton boton-primario" disabled={ocupado || seleccionados.length === 0} onclick={aceptar} data-tutorial="facturar-aceptar">
        <Icono nombre="convertir" /> {ocupado ? "Generando…" : "Aceptar"} <kbd>Ctrl+Intro</kbd>
      </button>
    {/snippet}
  </Dialogo>
</div>
