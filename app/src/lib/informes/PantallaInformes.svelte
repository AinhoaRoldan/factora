<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import * as api from "../api";
  import { avisos } from "../avisos.svelte";
  import { elegirDestinoInforme } from "../dialogos";
  import { mensajeError } from "../errores";
  import type { DescripcionInforme, Informe, MenuInforme, ParametroInforme, SolicitudInforme, TipoDocumento } from "../tipos";
  import BarraAtajos from "../componentes/BarraAtajos.svelte";
  import CampoFecha from "../componentes/CampoFechaCalendario.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";
  import BuscadorCliente from "../documentos/BuscadorCliente.svelte";
  import { TIPOS } from "../documentos/configuracion";
  import BuscadorArticulo from "./BuscadorArticulo.svelte";
  import TablaInforme from "./TablaInforme.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEstadistica, tutorialListados } from "./tutorial";

  // Menús Listados y Estadística: la lista de informes y el formulario de cada uno se construyen
  // con el catálogo del backend; el resultado es una tabla genérica que se exporta a PDF o CSV.

  const ESPERA_MS = 250;

  let { menu }: { menu: MenuInforme } = $props();

  // App vuelve a montar la pantalla al cambiar de menú, así que basta con el menú inicial.
  usarTutorial(untrack(() => menu) === "listados" ? tutorialListados : tutorialEstadistica);

  const titulo = $derived(menu === "listados" ? "Listados" : "Estadística");

  let catalogo = $state<DescripcionInforme[]>([]);
  let elegido = $state<string | null>(null);
  /** Valores de los parámetros por nombre (fechas ISO, id de cliente, código de artículo…). */
  let valores = $state<Record<string, string | number | boolean | null>>({});
  /** Texto visible de los parámetros de cliente (el valor es su id). */
  let textosCliente = $state<Record<string, string>>({});
  let informe = $state<Informe | null>(null);
  let error = $state<string | null>(null);
  let generando = $state(false);
  let exportando = $state(false);
  let lista = $state<HTMLUListElement>();
  let peticion = 0;
  let temporizador: ReturnType<typeof setTimeout> | undefined;

  const disponibles = $derived(catalogo.filter((d) => d.menu === menu));
  const actual = $derived(disponibles.find((d) => d.informe === elegido) ?? null);
  const faltan = $derived(actual?.parametros.filter((p) => p.obligatorio && (valores[p.nombre] ?? "") === "") ?? []);

  const opcionesTipo = (Object.values(TIPOS) as { tipo: TipoDocumento; titulo: string }[]).map((t) => ({ valor: t.tipo, etiqueta: t.titulo }));
  const opcionesBooleano = [
    { valor: "", etiqueta: "Todos" },
    { valor: "si", etiqueta: "Sí" },
    { valor: "no", etiqueta: "No" },
  ];

  type Opcion = { valor: string; etiqueta: string };
  const TODOS: Opcion = { valor: "", etiqueta: "Todos" };
  const opcionesTarifa: Opcion[] = [
    { valor: "", etiqueta: "Venta 1" },
    { valor: "2", etiqueta: "Venta 2" },
    { valor: "3", etiqueta: "Venta 3" },
    { valor: "0", etiqueta: "Compra" },
  ];
  /** Opciones de los parámetros que se eligen de una lista (proveedor, agente, familia, ruta). */
  let opcionesListas = $state<Record<string, Opcion[]>>({});

  async function cargarOpciones() {
    const tipos = new Set(catalogo.flatMap((d) => d.parametros.map((p) => p.tipo)));
    const cargas: Record<string, () => Promise<Opcion[]>> = {
      proveedor: async () => (await api.proveedores.listar("")).map((p) => ({ valor: String(p.id), etiqueta: `${p.codigo} · ${p.nombre}` })),
      agente: async () => (await api.agentes.listar("")).map((a) => ({ valor: String(a.id), etiqueta: `${a.codigo} · ${a.nombre}` })),
      familia: async () => (await api.listas.obtener("familias")).map((f) => ({ valor: f, etiqueta: f })),
      ruta: async () => (await api.listas.obtener("rutas")).map((r) => ({ valor: r, etiqueta: r })),
    };
    for (const [tipo, cargar] of Object.entries(cargas)) {
      if (tipos.has(tipo as ParametroInforme["tipo"])) opcionesListas[tipo] = [TODOS, ...(await cargar())];
    }
  }

  /** Valor de un parámetro elegido de una lista: "" es «todos»; los ids y la tarifa son números. */
  function valorDeLista(p: ParametroInforme, v: string): string | number | null {
    if (v === "") return null;
    return p.tipo === "familia" || p.tipo === "ruta" ? v : Number(v);
  }

  onMount(async () => {
    try {
      catalogo = await api.informes.catalogo();
      await cargarOpciones();
      const primero = catalogo.find((d) => d.menu === menu);
      if (primero) elegir(primero.informe);
      await tick();
      lista?.focus();
    } catch (e) {
      error = mensajeError(e);
    }
  });

  function valorInicial(p: ParametroInforme): string | number | boolean | null {
    if (p.tipo === "tipo_documento") return "factura";
    if (p.tipo === "texto" || p.tipo === "articulo") return "";
    return null;
  }

  function elegir(id: string) {
    if (id === elegido) return;
    elegido = id;
    const descripcion = catalogo.find((d) => d.informe === id);
    valores = Object.fromEntries((descripcion?.parametros ?? []).map((p) => [p.nombre, valorInicial(p)]));
    textosCliente = {};
    informe = null;
    error = null;
    generar();
  }

  function solicitud(): SolicitudInforme | null {
    if (!actual) return null;
    const s: SolicitudInforme = { informe: actual.informe };
    for (const p of actual.parametros) {
      const v = valores[p.nombre];
      if (v !== null && v !== "") s[p.nombre] = v;
    }
    return s;
  }

  async function generar() {
    clearTimeout(temporizador);
    const s = solicitud();
    if (!s || faltan.length > 0) {
      informe = null;
      return;
    }
    const numero = ++peticion;
    generando = true;
    try {
      const resultado = await api.informes.generar(s);
      if (numero !== peticion) return;
      informe = resultado;
      error = null;
    } catch (e) {
      if (numero === peticion) error = mensajeError(e);
    } finally {
      if (numero === peticion) generando = false;
    }
  }

  function generarPronto() {
    clearTimeout(temporizador);
    temporizador = setTimeout(generar, ESPERA_MS);
  }

  function cambiar(nombre: string, valor: string | number | boolean | null) {
    valores[nombre] = valor;
    generarPronto();
  }

  function nombreFichero(): string {
    const base = (informe?.titulo ?? actual?.nombre ?? "informe").toLowerCase();
    return base.normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
  }

  async function exportar(formato: "pdf" | "csv") {
    const s = solicitud();
    if (!s || faltan.length > 0 || exportando) return;
    const ruta = await elegirDestinoInforme(nombreFichero(), formato);
    if (!ruta) return;
    exportando = true;
    try {
      await api.informes.exportar(s, ruta);
      if (formato === "pdf") await api.impresion.abrirFichero(ruta);
      avisos.avisar(`Exportado a ${ruta}`, 4000);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      exportando = false;
    }
  }

  function tecladoLista(e: KeyboardEvent) {
    const i = disponibles.findIndex((d) => d.informe === elegido);
    let j = i;
    if (e.key === "ArrowDown") j = Math.min(disponibles.length - 1, i + 1);
    else if (e.key === "ArrowUp") j = Math.max(0, i - 1);
    else if (e.key === "Home") j = 0;
    else if (e.key === "End") j = disponibles.length - 1;
    else if (e.key === "Enter") {
      e.preventDefault();
      document.getElementById(`informe-param-${actual?.parametros[0]?.nombre}`)?.focus();
      return;
    } else return;
    e.preventDefault();
    if (disponibles[j]) elegir(disponibles[j].informe);
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if (e.key === "F5") {
      e.preventDefault();
      generar();
    } else if (e.ctrlKey && e.key.toLowerCase() === "p") {
      e.preventDefault();
      exportar("pdf");
    } else if (e.ctrlKey && e.key.toLowerCase() === "e") {
      e.preventDefault();
      exportar("csv");
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col gap-3 px-6 pt-5 pb-4">
  <header class="flex items-center gap-3">
    <h1 class="text-xl font-semibold tracking-tight">{titulo}</h1>
    <div class="ml-auto flex items-center gap-2">
      <button type="button" class="boton boton-secundario" disabled={!actual || faltan.length > 0 || exportando} title="Exportar a CSV (Ctrl+E)" data-tutorial="informes-csv" onclick={() => exportar("csv")}>
        <Icono nombre="exportar" /> CSV
      </button>
      <button type="button" class="boton boton-primario" disabled={!actual || faltan.length > 0 || exportando} title="Exportar a PDF y abrirlo (Ctrl+P)" data-tutorial="informes-pdf" onclick={() => exportar("pdf")}>
        <Icono nombre="imprimir" /> PDF
      </button>
    </div>
  </header>

  <div class="flex min-h-0 flex-1 gap-4">
    <nav class="flex w-60 shrink-0 flex-col rounded-lg border border-borde bg-superficie" aria-label="Informes de {titulo}" data-tutorial="informes-lista">
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <ul
        bind:this={lista}
        role="listbox"
        tabindex="0"
        aria-label="Informes"
        aria-activedescendant={elegido ? `informe-${elegido}` : undefined}
        class="lista-informes flex flex-col gap-0.5 p-1.5"
        onkeydown={tecladoLista}
      >
        {#each disponibles as d (d.informe)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <li
            id="informe-{d.informe}"
            data-tutorial="informes-informe"
            data-informe={d.informe}
            role="option"
            aria-selected={d.informe === elegido}
            class={["rounded-md px-2.5 py-2 text-[13px]", d.informe === elegido ? "bg-acento-suave font-medium text-texto" : "text-texto-2 hover:bg-fondo hover:text-texto"]}
            onclick={() => elegir(d.informe)}
          >
            {d.nombre}
          </li>
        {/each}
      </ul>
    </nav>

    <section class="flex min-w-0 flex-1 flex-col gap-3" aria-label={actual?.nombre ?? "Informe"}>
      {#if actual}
        <div class="flex flex-wrap items-end gap-3 rounded-lg border border-borde bg-superficie p-3" data-tutorial="informes-parametros">
          {#each actual.parametros as p (p.nombre)}
            {@const id = `informe-param-${p.nombre}`}
            <div class={["flex flex-col items-start gap-1", p.tipo === "cliente" || p.tipo === "articulo" ? "w-56" : p.tipo === "fecha" ? "w-36" : p.tipo === "booleano" ? "" : p.tipo === "texto" ? "w-28" : "w-44"]} data-tutorial="informes-parametro" data-parametro={p.nombre}>
              <span id="{id}-etiqueta" class="text-[12px] font-medium text-texto-2">{p.etiqueta}{p.obligatorio ? " *" : ""}</span>
              <div class="w-full">
              {#if p.tipo === "fecha"}
                <CampoFecha {id} etiqueta={p.etiqueta} opcional={!p.obligatorio} valor={(valores[p.nombre] as string | null) ?? null} oncambio={(v) => cambiar(p.nombre, v)} />
              {:else}
                {#if p.tipo === "booleano"}
                  <Segmentado
                    etiqueta={p.etiqueta}
                    opciones={opcionesBooleano}
                    valor={valores[p.nombre] === null ? "" : valores[p.nombre] ? "si" : "no"}
                    oncambio={(v) => cambiar(p.nombre, v === "" ? null : v === "si")}
                  />
                {:else if p.tipo === "tipo_documento"}
                  <Selector {id} opciones={opcionesTipo} valor={valores[p.nombre] as TipoDocumento} describedby="{id}-etiqueta" oncambio={(v) => cambiar(p.nombre, v)} />
                {:else if p.tipo === "cliente"}
                  <div class="flex gap-1">
                    <div class="min-w-0 flex-1">
                      <BuscadorCliente
                        {id}
                        bind:texto={() => textosCliente[p.nombre] ?? "", (t) => (textosCliente[p.nombre] = t)}
                        describedby="{id}-etiqueta"
                        placeholder="Todos los clientes"
                        onelegir={(c) => {
                          textosCliente[p.nombre] = c.nombre;
                          cambiar(p.nombre, c.id);
                        }}
                        onescribir={() => {
                          if (valores[p.nombre] !== null) cambiar(p.nombre, null);
                        }}
                      />
                    </div>
                  </div>
                {:else if p.tipo === "tarifa" || opcionesListas[p.tipo]}
                  <Selector
                    {id}
                    opciones={p.tipo === "tarifa" ? opcionesTarifa : opcionesListas[p.tipo]}
                    valor={valores[p.nombre] === null ? "" : String(valores[p.nombre])}
                    describedby="{id}-etiqueta"
                    oncambio={(v) => cambiar(p.nombre, valorDeLista(p, v))}
                  />
                {:else if p.tipo === "articulo"}
                  <BuscadorArticulo
                    {id}
                    bind:codigo={() => String(valores[p.nombre] ?? ""), (c) => cambiar(p.nombre, c.trim())}
                    describedby="{id}-etiqueta"
                    invalido={faltan.includes(p)}
                  />
                {:else}
                  <input
                    {id}
                    class="entrada"
                    autocomplete="off"
                    spellcheck="false"
                    aria-describedby="{id}-etiqueta"
                    value={String(valores[p.nombre] ?? "")}
                    oninput={(e) => cambiar(p.nombre, e.currentTarget.value.trim())}
                  />
                {/if}
              {/if}
              </div>
            </div>
          {/each}
          <p class="ml-auto self-center text-[12px] text-texto-2" role="status" aria-live="polite" data-tutorial="informes-estado">
            {#if faltan.length > 0}
              Indica {faltan.map((p) => p.etiqueta.toLowerCase()).join(", ")} para ver el informe.
            {:else if generando}
              Generando…
            {:else if informe}
              {informe.filas.length} {informe.filas.length === 1 ? "fila" : "filas"}
            {/if}
          </p>
        </div>
      {/if}

      <div class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-borde bg-superficie" data-tutorial="informes-resultado">
        {#if error}
          <div role="alert" class="flex items-center gap-2 border-b border-borde bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
            <Icono nombre="alerta" />
            {error}
          </div>
        {/if}
        {#if informe}
          <div class="flex items-baseline gap-3 border-b border-borde px-4 py-2.5">
            <h2 class="text-[14px] font-semibold">{informe.titulo}</h2>
            {#if informe.subtitulo}<span class="text-[12px] text-texto-2">{informe.subtitulo}</span>{/if}
          </div>
          <div class="min-h-0 flex-1 overflow-auto">
            {#if informe.filas.length > 0}
              <TablaInforme {informe} />
            {:else}
              <div class="flex flex-col items-center px-6 py-16 text-center text-texto-2">
                <Icono nombre="informes" tamano={22} />
                <p class="mt-2 font-medium text-texto">No hay datos con estos parámetros</p>
                <p class="mt-1 text-[13px]">Amplía el periodo o cambia los filtros.</p>
              </div>
            {/if}
          </div>
        {:else if !error}
          <div class="flex flex-1 flex-col items-center justify-center px-6 py-16 text-center text-texto-2">
            <Icono nombre={menu === "listados" ? "informes" : "estadistica"} tamano={22} />
            <p class="mt-2 text-[13px]">{faltan.length ? "Completa los parámetros del informe." : "Elige un informe de la lista."}</p>
          </div>
        {/if}
      </div>
    </section>
  </div>
</div>

<BarraAtajos
  atajos={[
    { teclas: ["↑", "↓"], accion: "Elegir informe" },
    { teclas: ["F5"], accion: "Actualizar" },
    { teclas: ["Ctrl+P"], accion: "PDF" },
    { teclas: ["Ctrl+E"], accion: "CSV" },
  ]}
/>

<style>
  .lista-informes:focus {
    outline: none;
  }
  .lista-informes:focus li[aria-selected="true"] {
    box-shadow: inset 3px 0 0 var(--acento);
  }
</style>
