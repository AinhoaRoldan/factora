<script lang="ts">
  import { formatearNumero } from "../numeros";
  import { tick } from "svelte";
  import * as api from "../api";
  import { elegirCarpetaFactuCont } from "../dialogos";
  import { mensajeError } from "../errores";
    import type { AnalisisFactuCont, EstadoImportacionEmpresa, InformeImportacion, InformeImportacionMasiva } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import BarraAvance from "../multiempresa/BarraAvance.svelte";
  import { seguirAvance } from "../multiempresa/avance.svelte";

  // Asistente «Importar desde FactuCont»: carpeta → análisis y empresa → informe.
  // Toda la lógica está en el caso de uso (ServicioImportacion); aquí solo se presenta.

  let {
    onabrir,
    oncancelar,
    oncambio,
  }: {
    /** Abrir la empresa recién importada. */
    onabrir: (codigo: string) => void | Promise<void>;
    oncancelar?: () => void;
    /** Se han creado empresas nuevas (para que la lista de empresas se vuelva a leer). */
    oncambio?: () => void;
  } = $props();

  type Paso = "carpeta" | "empresa" | "informe" | "todas";
  const PASOS: { id: Paso; nombre: string }[] = [
    { id: "carpeta", nombre: "Carpeta" },
    { id: "empresa", nombre: "Empresa" },
    { id: "informe", nombre: "Informe" },
  ];

  const avance = seguirAvance("factucont");
  const ESTADOS: Record<EstadoImportacionEmpresa, { texto: string; clase: string }> = {
    importada: { texto: "Importada", clase: "text-estado-cobrada" },
    saltada: { texto: "Se salta", clase: "text-texto-2" },
    fallida: { texto: "Error", clase: "text-peligro" },
  };

  let paso = $state<Paso>("carpeta");
  let informeTodas = $state<InformeImportacionMasiva | null>(null);
  let carpeta = $state("");
  let analisis = $state<AnalisisFactuCont | null>(null);
  let activa = $state(0);
  let codigoDestino = $state("");
  let informe = $state<InformeImportacion | null>(null);
  let ocupado = $state(false);
  let error = $state<string | null>(null);
  let entradaCarpeta = $state<HTMLInputElement>();
  let lista = $state<HTMLUListElement>();
  let botonAbrir = $state<HTMLButtonElement>();

  const elegida = $derived(analisis?.empresas[activa] ?? null);
  const avisos = $derived([...(analisis?.avisos ?? []), ...(elegida?.avisos ?? [])]);
  const indicePaso = $derived(paso === "todas" ? 2 : PASOS.findIndex((p) => p.id === paso));

  $effect(() => {
    if (paso === "carpeta") entradaCarpeta?.focus();
  });

  async function examinar() {
    const elegida = await elegirCarpetaFactuCont();
    if (elegida) {
      carpeta = elegida;
      await analizar();
    }
  }

  async function analizar() {
    if (ocupado || !carpeta.trim()) return;
    ocupado = true;
    error = null;
    try {
      analisis = await api.importacion.analizar(carpeta);
      carpeta = analisis.carpeta;
      activa = 0;
      paso = "empresa";
      await tick();
      lista?.focus();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }

  async function importar() {
    if (ocupado || !elegida) return;
    ocupado = true;
    error = null;
    try {
      informe = await api.importacion.importar(carpeta, elegida.codigo, codigoDestino.trim() || null);
      paso = "informe";
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
    // Con el botón ya habilitado: Intro abre la empresa.
    await tick();
    botonAbrir?.focus();
  }

  /** Importa todas las empresas de la carpeta; las que ya existen (mismo NIF) se saltan. */
  async function importarTodas() {
    if (ocupado || !analisis) return;
    ocupado = true;
    error = null;
    informeTodas = null;
    avance.reiniciar();
    paso = "todas";
    try {
      informeTodas = await api.multiempresa.importarTodasFactuCont({ carpeta, empresas: null, incluir_existentes: false });
      if (informeTodas.importadas > 0) oncambio?.();
    } catch (e) {
      error = mensajeError(e);
      paso = "empresa";
    } finally {
      ocupado = false;
    }
  }

  async function abrir() {
    if (!informe || ocupado) return;
    ocupado = true;
    try {
      await onabrir(informe.empresa.codigo);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }

  function otra() {
    informe = null;
    codigoDestino = "";
    paso = "empresa";
  }

  function atras() {
    error = null;
    if (paso === "empresa") paso = "carpeta";
    else oncancelar?.();
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    const enBoton = e.target instanceof HTMLElement && e.target.closest("button");
    if (e.key === "Escape") {
      e.preventDefault();
      if (paso === "todas") {
        if (!ocupado) paso = "empresa";
      } else if (paso === "informe") otra();
      else atras();
    } else if (e.key === "Enter" && !enBoton) {
      e.preventDefault();
      if (paso === "todas") return;
      if (paso === "carpeta") analizar();
      else if (paso === "empresa") importar();
      else abrir();
    } else if (paso === "empresa" && analisis && (e.key === "ArrowDown" || e.key === "ArrowUp") && e.target === lista) {
      e.preventDefault();
      activa = Math.max(0, Math.min(analisis.empresas.length - 1, activa + (e.key === "ArrowDown" ? 1 : -1)));
    }
  }

  const total = (n: number) => n.toLocaleString("es-ES");
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="flex flex-col gap-4" onkeydown={teclado}>
  <ol class="flex items-center gap-2 text-[12px] text-texto-2" aria-label="Pasos">
    {#each PASOS as p, i (p.id)}
      <li class="flex items-center gap-2" aria-current={p.id === paso ? "step" : undefined}>
        <span
          class={[
            "grid size-5 place-items-center rounded-full text-[11px] font-semibold tabular-nums",
            i < indicePaso ? "bg-acento text-white" : i === indicePaso ? "bg-acento-suave text-acento" : "bg-fondo",
          ]}>{i < indicePaso ? "✓" : i + 1}</span
        >
        <span class={p.id === paso ? "font-medium text-texto" : ""}>{p.nombre}</span>
        {#if i < PASOS.length - 1}<span class="mx-1 h-px w-6 bg-borde"></span>{/if}
      </li>
    {/each}
  </ol>

  {#if paso === "carpeta"}
    <p class="text-[13px] text-texto-2">
      Copia en una empresa nueva de Factora los clientes, proveedores, artículos, agentes, formas de pago y todos los
      documentos de una empresa de FactuCont 5. Los ficheros de FactuCont solo se leen; no se modifican.
    </p>
    <Campo id="importar-carpeta" etiqueta="Carpeta de datos de FactuCont" ayuda="La que contiene EMPRESA.dbf; normalmente C:\Binarema\FC5.">
      <div class="flex gap-2">
        <input
          id="importar-carpeta"
          bind:this={entradaCarpeta}
          class="entrada min-w-0 flex-1"
          autocomplete="off"
          spellcheck="false"
          placeholder="C:\Binarema\FC5"
          bind:value={carpeta}
          aria-describedby="importar-carpeta-mensaje"
        />
        <button type="button" class="boton boton-secundario shrink-0" onclick={examinar} disabled={ocupado}>
          <Icono nombre="carpeta" /> Examinar…
        </button>
      </div>
    </Campo>
  {:else if paso === "empresa" && analisis}
    <div class="grid min-h-0 grid-cols-[minmax(0,13rem)_minmax(0,1fr)] gap-4">
      <div class="flex min-w-0 flex-col gap-1">
        <span class="text-[12px] font-medium text-texto-2">Empresas en FactuCont</span>
        <ul
          bind:this={lista}
          role="listbox"
          tabindex="0"
          aria-label="Empresas en FactuCont"
          aria-activedescendant={elegida ? `fc-empresa-${elegida.codigo}` : undefined}
          class="max-h-72 overflow-y-auto rounded-lg border border-borde focus:border-acento focus:outline-none"
        >
          {#each analisis.empresas as e, i (e.codigo)}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <li
              id="fc-empresa-{e.codigo}"
              role="option"
              aria-selected={i === activa}
              class={["flex items-center gap-3 border-b border-borde/60 px-3 py-2 last:border-0", i === activa ? "bg-acento-suave" : "hover:bg-fondo"]}
              onclick={() => (activa = i)}
              ondblclick={importar}
            >
              <span class="min-w-0 flex-1">
                <span class="block truncate font-medium">{e.nombre || "(sin nombre)"}</span>
                <span class="text-[12px] text-texto-2 tabular-nums">{e.codigo} · {e.nif}</span>
              </span>
              {#if e.con_clave}<span title="Tenía clave de acceso"><Icono nombre="candado" tamano={14} clase="text-texto-2" /></span>{/if}
            </li>
          {/each}
        </ul>
        {#if analisis.empresas.length === 0}
          <p class="text-[13px] text-texto-2">La carpeta no tiene ninguna empresa.</p>
        {/if}
      </div>

      <div class="flex min-w-0 flex-col gap-3">
        {#if elegida}
          <table class="tabla-fc">
            <thead><tr><th>Contenido</th><th>Fichero</th><th class="num">Registros</th><th class="num">Borrados</th></tr></thead>
            <tbody>
              {#each elegida.tablas.filter((t) => t.registros || t.borrados) as t (t.tabla)}
                <tr><td>{t.descripcion}</td><td class="text-texto-2">{t.tabla}</td><td class="num">{total(t.registros)}</td><td class="num text-texto-2">{t.borrados ? total(t.borrados) : ""}</td></tr>
              {:else}
                <tr><td colspan="4" class="text-texto-2">No hay datos en la carpeta de esta empresa.</td></tr>
              {/each}
            </tbody>
          </table>
          <p class="text-[12px] text-texto-2">Los registros borrados en FactuCont no se importan.</p>
          <Campo id="importar-codigo" etiqueta="Código de la empresa en Factora" ayuda="Vacío: el mismo de FactuCont si está libre, o el siguiente.">
            <input id="importar-codigo" class="entrada w-32 tabular-nums" inputmode="numeric" maxlength="5" autocomplete="off" placeholder="Automático" bind:value={codigoDestino} aria-describedby="importar-codigo-mensaje" />
          </Campo>
        {/if}
      </div>
    </div>
    {#if avisos.length}
      <ul class="flex flex-col gap-1 rounded-md bg-fondo px-3 py-2 text-[12px] text-texto-2">
        {#each avisos as a, i (i)}<li class="flex items-start gap-1.5"><Icono nombre="alerta" tamano={13} clase="mt-px shrink-0" />{a}</li>{/each}
      </ul>
    {/if}
  {:else if paso === "todas"}
    {#if ocupado}
      <BarraAvance avance={avance.actual} texto="Importando" />
    {:else if informeTodas}
      <div class="flex items-center gap-3" aria-live="polite" data-tutorial="importar-todas-informe">
        <div class="grid size-9 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="hecho" /></div>
        <div class="min-w-0">
          <h3 class="text-[14px] font-semibold">
            {informeTodas.importadas} importadas, {informeTodas.saltadas} saltadas{informeTodas.fallidas ? `, ${informeTodas.fallidas} con error` : ""}
          </h3>
          <p class="text-[12px] text-texto-2">Las que ya existen en Factora con el mismo NIF no se vuelven a importar.</p>
        </div>
      </div>
      <div class="seleccionable max-h-72 overflow-y-auto rounded-md border border-borde">
        <table class="tabla-fc">
          <thead><tr><th>Empresa en FactuCont</th><th>Resultado</th><th class="num">Registros</th><th>Detalle</th></tr></thead>
          <tbody>
            {#each informeTodas.empresas as r (r.origen.codigo)}
              <tr>
                <td>{r.origen.codigo} · {r.origen.nombre || "(sin nombre)"}</td>
                <td class={ESTADOS[r.estado].clase}>{ESTADOS[r.estado].texto}{r.empresa ? ` → ${r.empresa.codigo}` : ""}</td>
                <td class="num">{r.cifras ? total(r.cifras.registros) : ""}</td>
                <td class="text-texto-2">
                  {#if r.cifras}
                    {[r.cifras.omitidos && `${r.cifras.omitidos} omitidos`, r.cifras.descuadres && `${r.cifras.descuadres} descuadres`, r.cifras.avisos && `${r.cifras.avisos} avisos`].filter(Boolean).join(" · ")}
                  {:else}{r.motivo}{/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <p class="text-[12px] text-texto-2">El detalle de omitidos, descuadres y avisos de una empresa se ve importándola sola desde «Otra carpeta».</p>
    {/if}
  {:else if paso === "informe" && informe}
    <div class="flex items-center gap-3">
      <div class="grid size-9 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="hecho" /></div>
      <div class="min-w-0">
        <h3 class="text-[14px] font-semibold">Importada en la empresa {informe.empresa.codigo} · {informe.empresa.nombre}</h3>
        <p class="text-[12px] text-texto-2">Las facturas entran emitidas y sin registros Veri*factu nuevos.</p>
      </div>
    </div>
    <dl class="grid grid-cols-[repeat(auto-fill,minmax(11rem,1fr))] gap-2">
      {#each informe.importados.filter((r) => r.elemento !== "empresa") as r (r.elemento)}
        <div class="rounded-md bg-fondo px-3 py-1.5">
          <dt class="truncate text-[11px] font-semibold tracking-wide text-texto-2 uppercase">{r.elemento}</dt>
          <dd class="text-base font-semibold tabular-nums">{total(r.importados)}</dd>
        </div>
      {/each}
    </dl>
    <section class="seleccionable flex max-h-64 flex-col gap-3 overflow-y-auto">
      {#if informe.descuadres.length}
        <div>
          <h4 class="mb-1 text-[13px] font-semibold">Descuadres ({informe.descuadres.length})</h4>
          <p class="mb-1 text-[12px] text-texto-2">Importes guardados por FactuCont que no coinciden con el cálculo de Factora. No se han corregido: revísalos.</p>
          <table class="tabla-fc">
            <thead><tr><th>Documento</th><th>Concepto</th><th class="num">FactuCont</th><th class="num">Factora</th></tr></thead>
            <tbody>
              {#each informe.descuadres as d, i (i)}
                <tr><td>{d.documento}</td><td>{d.concepto}</td><td class="num">{formatearNumero(d.factucont, 2)}</td><td class="num">{formatearNumero(d.factora, 2)}</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
      {#if informe.omitidos.length}
        <div>
          <h4 class="mb-1 text-[13px] font-semibold text-peligro">No importados ({informe.omitidos.length})</h4>
          <ul class="flex flex-col gap-0.5 text-[12px]">
            {#each informe.omitidos as o, i (i)}<li><span class="font-medium">{o.elemento}</span> — <span class="text-texto-2">{o.motivo}</span></li>{/each}
          </ul>
        </div>
      {/if}
      {#if informe.avisos.length}
        <div>
          <h4 class="mb-1 text-[13px] font-semibold">Avisos ({informe.avisos.length})</h4>
          <ul class="flex flex-col gap-0.5 text-[12px] text-texto-2">
            {#each informe.avisos as a, i (i)}<li>{a}</li>{/each}
          </ul>
        </div>
      {/if}
      {#if !informe.descuadres.length && !informe.omitidos.length && !informe.avisos.length}
        <p class="text-[13px] text-texto-2">Todo se ha importado y las bases cuadran con el cálculo de Factora.</p>
      {/if}
    </section>
  {/if}

  {#if error}
    <p role="alert" class="flex items-start gap-2 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px shrink-0" />{error}</p>
  {/if}

  <div class="flex items-center justify-end gap-2">
    {#if paso === "carpeta"}
      {#if oncancelar}<button type="button" class="boton boton-secundario" onclick={oncancelar}>Cancelar <kbd>Esc</kbd></button>{/if}
      <button type="button" class="boton boton-primario" disabled={ocupado || !carpeta.trim()} onclick={analizar}>
        {ocupado ? "Analizando…" : "Analizar"} <kbd>Intro</kbd>
      </button>
    {:else if paso === "empresa"}
      <button type="button" class="boton boton-secundario mr-auto" onclick={atras} disabled={ocupado}>
        <Icono nombre="izquierda" /> Otra carpeta
      </button>
      {#if (analisis?.empresas.length ?? 0) > 1}
        <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={importarTodas} data-tutorial="importar-todas">
          <Icono nombre="empresa" /> Importar todas ({analisis?.empresas.length})
        </button>
      {/if}
      <button type="button" class="boton boton-primario" disabled={ocupado || !elegida} onclick={importar}>
        <Icono nombre="importar" /> {ocupado ? "Importando…" : "Importar"} <kbd>Intro</kbd>
      </button>
    {:else if paso === "todas"}
      <button type="button" class="boton boton-secundario mr-auto" onclick={() => (paso = "empresa")} disabled={ocupado}>
        <Icono nombre="izquierda" /> Volver
      </button>
      {#if oncancelar}<button type="button" class="boton boton-primario" onclick={oncancelar} disabled={ocupado}>Terminar</button>{/if}
    {:else}
      <button type="button" class="boton boton-secundario mr-auto" onclick={otra} disabled={ocupado}>Importar otra</button>
      <button type="button" class="boton boton-primario" bind:this={botonAbrir} onclick={abrir} disabled={ocupado}>
        Abrir la empresa importada <kbd>Intro</kbd>
      </button>
    {/if}
  </div>
</div>

<style>
  .tabla-fc {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  .tabla-fc th {
    height: 1.75rem;
    padding: 0 0.5rem;
    border-bottom: 1px solid var(--borde);
    color: var(--texto-secundario);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-align: left;
    text-transform: uppercase;
  }
  .tabla-fc td {
    height: 1.75rem;
    white-space: nowrap;
    padding: 0 0.5rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
  }
  .tabla-fc .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
</style>
