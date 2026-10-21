<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { formatear } from "../decimal";
  import { mensajeError } from "../errores";
  import { TIPOS } from "../documentos/configuracion";
  import { formatearFecha } from "../numeros";
  import type { Articulo, ExistenciaLote, TrazaLote } from "../tipos";
  import CampoFechaCalendario from "../componentes/CampoFechaCalendario.svelte";
  import Campo from "../componentes/Campo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialTrazabilidad } from "./tutorial";

  // Listados → Caducidad de lotes y Estadística → Trazar un lote de FactuCont, más las
  // existencias de todos los lotes.
  type Pestana = "caducidades" | "trazar" | "existencias";
  const PESTANAS: { valor: Pestana; etiqueta: string }[] = [
    { valor: "caducidades", etiqueta: "Caducidad de lotes" },
    { valor: "trazar", etiqueta: "Trazar un lote" },
    { valor: "existencias", etiqueta: "Existencias por lote" },
  ];

  usarTutorial(tutorialTrazabilidad);

  let pestana = $state<Pestana>("caducidades");
  let error = $state<string | null>(null);
  let activa = $state(true);
  let familias = $state<string[]>([]);
  let articulos = $state<Articulo[]>([]);

  let hasta = $state<string | null>(null);
  let familia = $state<string | null>(null);
  let caducan = $state<ExistenciaLote[]>([]);

  let articuloId = $state<number | null>(null);
  let lotesArticulo = $state<ExistenciaLote[]>([]);
  let lote = $state<string | null>(null);
  let traza = $state<TrazaLote | null>(null);

  let todos = $state<ExistenciaLote[]>([]);

  const opcionesFamilia = $derived([
    { valor: null as string | null, etiqueta: "Todas las familias" },
    ...familias.map((f) => ({ valor: f as string | null, etiqueta: f })),
  ]);
  const opcionesArticulo = $derived([
    { valor: null as number | null, etiqueta: "Elige un artículo" },
    ...articulos.map((a) => ({ valor: a.id as number | null, etiqueta: `${a.codigo} · ${a.descripcion}` })),
  ]);
  const opcionesLote = $derived([
    { valor: null as string | null, etiqueta: lotesArticulo.length ? "Elige un lote" : "Sin lotes" },
    ...lotesArticulo.map((l) => ({ valor: l.lote as string | null, etiqueta: l.caducidad ? `${l.lote} · caduca ${formatearFecha(l.caducidad)}` : l.lote })),
  ]);

  onMount(async () => {
    try {
      const [config, listaFamilias, listaArticulos] = await Promise.all([
        api.variantes.configuracion(),
        api.listas.obtener("familias"),
        api.articulos.listar({ texto: "", familia: null, proveedor_id: null, bajo_minimos: false }),
      ]);
      activa = config.usar_trazabilidad;
      familias = listaFamilias;
      articulos = listaArticulos;
      await Promise.all([buscarCaducidades(), cargarTodos()]);
    } catch (e) {
      error = mensajeError(e);
    }
  });

  async function intentar(accion: () => Promise<void>) {
    error = null;
    try {
      await accion();
    } catch (e) {
      error = mensajeError(e);
    }
  }

  const buscarCaducidades = () => intentar(async () => void (caducan = await api.lotes.caducidades(hasta, familia)));
  const cargarTodos = () => intentar(async () => void (todos = await api.lotes.listar(null)));

  async function elegirArticulo() {
    lote = null;
    traza = null;
    lotesArticulo = [];
    if (articuloId !== null) await intentar(async () => void (lotesArticulo = await api.lotes.listar(articuloId)));
  }

  async function trazar() {
    const articulo = articulos.find((a) => a.id === articuloId);
    if (!articulo || !lote) return;
    await intentar(async () => void (traza = await api.lotes.trazar(articulo.codigo, lote ?? "")));
  }

  const SITUACION: Record<string, string> = { vigente: "", caducado: "Caducado", obsoleto: "Obsoleto" };
</script>

{#snippet tablaLotes(filas: ExistenciaLote[], vacio: string)}
  <table class="tabla" data-tutorial="trazabilidad-lotes">
    <thead>
      <tr>
        <th class="w-28">Código</th><th>Descripción</th><th class="w-28">Lote</th><th class="w-28">Caducidad</th>
        <th class="w-28 text-right">Entradas</th><th class="w-28 text-right">Salidas</th><th class="w-28 text-right">Existencias</th><th class="w-28">Situación</th>
      </tr>
    </thead>
    <tbody>
      {#each filas as l (`${l.articulo_id}/${l.lote}`)}
        <tr class={l.estado}>
          <td class="tabular-nums text-texto-2">{l.codigo}</td>
          <td class="font-medium">{l.descripcion}</td>
          <td class="tabular-nums">{l.lote}</td>
          <td class="tabular-nums">{formatearFecha(l.caducidad)}</td>
          <td class="text-right tabular-nums">{formatear(l.entradas)}</td>
          <td class="text-right tabular-nums">{formatear(l.salidas)}</td>
          <td class="text-right font-medium tabular-nums">{formatear(l.existencias)}</td>
          <td class="situacion">{SITUACION[l.estado]}</td>
        </tr>
      {:else}
        <tr><td colspan="8" class="py-6 text-center text-texto-2">{vacio}</td></tr>
      {/each}
    </tbody>
  </table>
{/snippet}

<div class="flex min-h-0 flex-1 flex-col">
  <header class="flex items-center gap-3 px-6 pt-5 pb-3">
    <div>
      <h1 class="text-xl font-semibold tracking-tight">Trazabilidad</h1>
      <p class="text-[12px] text-texto-2">Lotes, caducidades y de qué proveedor entró y a qué clientes salió cada lote</p>
    </div>
    <div class="ml-auto" data-tutorial="trazabilidad-apartados">
      <Segmentado etiqueta="Apartado" opciones={PESTANAS} bind:valor={pestana} />
    </div>
  </header>

  <div class="min-h-0 flex-1 overflow-y-auto px-6 pb-6">
    {#if !activa}
      <div class="mb-4 flex items-start gap-2 rounded-md border border-borde bg-superficie px-3 py-2 text-[13px] text-texto-2" data-tutorial="trazabilidad-inactiva">
        <Icono nombre="alerta" clase="mt-px" />
        <span>La empresa no tiene la trazabilidad habilitada. Actívala en <a class="text-acento underline" href="#variantes">Tallas y colores</a>.</span>
      </div>
    {/if}
    {#if error}
      <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" clase="mt-px" />
        <span>{error}</span>
      </div>
    {/if}

    {#if pestana === "caducidades"}
      <form class="mb-4 flex items-start gap-3" onsubmit={(e) => { e.preventDefault(); buscarCaducidades(); }}>
        <Campo id="caducan-hasta" etiqueta="Caducan hasta" ayuda="En blanco: en los próximos 30 días." clase="w-56">
          <CampoFechaCalendario id="caducan-hasta" opcional bind:valor={hasta} oncambio={() => buscarCaducidades()} />
        </Campo>
        <Campo id="caducan-familia" etiqueta="Familia" clase="w-56">
          <Selector id="caducan-familia" opciones={opcionesFamilia} bind:valor={familia} oncambio={() => buscarCaducidades()} />
        </Campo>
        <button type="submit" class="boton boton-secundario mt-6" data-tutorial="trazabilidad-actualizar">Actualizar</button>
      </form>
      {@render tablaLotes(caducan, "Ningún lote con existencias caduca en ese plazo.")}
      <p class="mt-2 text-[12px] text-texto-2">Incluye los lotes ya caducados que aún tienen existencias (en rojo).</p>
    {:else if pestana === "trazar"}
      <form class="mb-4 flex items-start gap-3" data-tutorial="trazabilidad-formulario" onsubmit={(e) => { e.preventDefault(); trazar(); }}>
        <Campo id="trazar-articulo" etiqueta="Artículo" clase="w-80">
          <Selector id="trazar-articulo" opciones={opcionesArticulo} bind:valor={articuloId} oncambio={elegirArticulo} />
        </Campo>
        <Campo id="trazar-lote" etiqueta="Lote" ayuda="Los lotes conocidos del artículo, también los agotados." clase="w-72">
          <Selector id="trazar-lote" opciones={opcionesLote} bind:valor={lote} oncambio={() => trazar()} />
        </Campo>
        <button type="submit" class="boton boton-primario mt-6" disabled={!lote} data-tutorial="trazabilidad-trazar">Trazar</button>
      </form>
      {#if traza}
        <div class="mb-3 flex gap-6 text-[13px]">
          <span><span class="text-texto-2">Lote</span> <b class="tabular-nums">{traza.lote}</b></span>
          <span><span class="text-texto-2">Caducidad</span> <b class="tabular-nums">{formatearFecha(traza.caducidad) || "—"}</b></span>
          <span><span class="text-texto-2">Entradas</span> <b class="tabular-nums">{formatear(traza.entradas)}</b></span>
          <span><span class="text-texto-2">Salidas</span> <b class="tabular-nums">{formatear(traza.salidas)}</b></span>
        </div>
        <table class="tabla">
          <thead>
            <tr><th class="w-28">Fecha</th><th class="w-44">Documento</th><th class="w-28">Número</th><th>Titular</th><th class="w-32">NIF</th><th class="w-28 text-right">Entrada</th><th class="w-28 text-right">Salida</th></tr>
          </thead>
          <tbody>
            {#each traza.movimientos as m (`${m.documento_id}/${m.cantidad}`)}
              <tr>
                <td class="tabular-nums">{formatearFecha(m.fecha)}</td>
                <td class="first-letter:uppercase">{TIPOS[m.tipo].singular}</td>
                <td class="tabular-nums">{m.numero}</td>
                <td class="font-medium">{m.tercero}</td>
                <td class="tabular-nums text-texto-2">{m.nif}</td>
                <td class="text-right tabular-nums">{m.lado === "compra" ? formatear(m.cantidad) : ""}</td>
                <td class="text-right tabular-nums">{m.lado === "venta" ? formatear(m.cantidad.replace("-", "")) : ""}</td>
              </tr>
            {:else}
              <tr><td colspan="7" class="py-6 text-center text-texto-2">El lote no tiene movimientos en los documentos.</td></tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="text-[13px] text-texto-2">Elige el artículo y el lote para ver de qué proveedor entró y a qué clientes salió (para retiradas sanitarias).</p>
      {/if}
    {:else}
      {@render tablaLotes(todos, "Todavía no hay lotes: entran con las compras de artículos con trazabilidad.")}
    {/if}
  </div>
</div>

<style>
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
    padding: 0 0.75rem;
    border-bottom: 1px solid var(--borde);
    color: var(--texto-secundario);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .tabla th:not(.text-right) {
    text-align: left;
  }
  .tabla td {
    height: 2.25rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
  }
  .tabla tbody tr:last-child td {
    border-bottom: none;
  }
  tr.caducado td {
    color: var(--peligro);
  }
  tr.obsoleto td {
    color: var(--estado-emitida);
  }
  .situacion {
    font-weight: 600;
    font-size: 12px;
  }
</style>
