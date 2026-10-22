
<script lang="ts">
  import * as api from "../api";
  import { elegirCsv } from "../dialogos";
  import { mensajeError } from "../errores";
  import type { AccionEmpresaCsv, CodificacionCsv, FilaEmpresaCsv, InformeEmpresasCsv, OpcionesEmpresasCsv, VistaPreviaEmpresasCsv } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";
  import BarraAvance from "../multiempresa/BarraAvance.svelte";
  import { seguirAvance } from "../multiempresa/avance.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialCsvEmpresas } from "../empresas/tutorial";

  // Dar de alta muchas empresas de golpe desde un CSV (nombre y NIF obligatorios): fichero →
  // vista previa con lo que se hará con cada fila → informe. Una empresa cuyo NIF ya existe, o se
  // repite en el fichero, no se duplica. Toda la lógica está en el backend; aquí solo se presenta.

  let { oncancelar, oncambio }: { oncancelar?: () => void; oncambio?: () => void } = $props();

  usarTutorial(tutorialCsvEmpresas);

  const SEPARADORES = [
    { valor: ";", etiqueta: "Punto y coma" },
    { valor: ",", etiqueta: "Coma" },
    { valor: "\t", etiqueta: "Tabulador" },
  ];
  const CODIFICACIONES: { valor: CodificacionCsv; etiqueta: string }[] = [
    { valor: "utf8", etiqueta: "UTF-8" },
    { valor: "windows1252", etiqueta: "Windows (ANSI)" },
  ];
  const ACCIONES: Record<AccionEmpresaCsv, { texto: string; clase: string }> = {
    nueva: { texto: "Nueva", clase: "text-estado-cobrada" },
    duplicada: { texto: "Duplicada", clase: "text-estado-pendiente" },
    rechazada: { texto: "Rechazada", clase: "text-peligro" },
  };

  const avance = seguirAvance("csv-empresas");

  let ruta = $state("");
  let ejercicio = $state(new Date().getFullYear());
  let separador = $state<string | null>(null);
  let codificacion = $state<CodificacionCsv | null>(null);
  let columnas = $state<string[] | null>(null);
  let vista = $state<VistaPreviaEmpresasCsv | null>(null);
  let informe = $state<InformeEmpresasCsv | null>(null);
  let error = $state<string | null>(null);
  let ocupado = $state(false);
  let importando = $state(false);
  let confirmar = $state(false);

  const anios = $derived(Array.from({ length: 8 }, (_, i) => new Date().getFullYear() + 1 - i).map((a) => ({ valor: a, etiqueta: String(a) })));
  const opcionesCampo = $derived([
    { valor: "", etiqueta: "(no importar)" },
    ...(vista?.campos ?? []).map((c) => ({ valor: c.campo, etiqueta: c.obligatorio ? `${c.nombre} *` : c.nombre })),
  ]);

  function opciones(): OpcionesEmpresasCsv {
    return { separador, codificacion, columnas, ejercicio };
  }

  async function analizar() {
    if (ocupado || !ruta.trim()) return;
    ocupado = true;
    error = null;
    informe = null;
    try {
      vista = await api.multiempresa.analizarCsvEmpresas(ruta, opciones());
      separador = vista.separador;
      codificacion = vista.codificacion;
      columnas = [...vista.columnas];
    } catch (e) {
      error = mensajeError(e);
      vista = null;
    } finally {
      ocupado = false;
    }
  }

  async function examinar() {
    const elegido = await elegirCsv();
    if (!elegido) return;
    ruta = elegido;
    separador = codificacion = columnas = null;
    await analizar();
  }

  function cambiarLectura() {
    columnas = null;
    analizar();
  }

  function cambiarColumna(i: number, campo: string) {
    if (!columnas) return;
    columnas = columnas.map((c, j) => (j === i ? campo : c === campo && campo !== "" ? "" : c));
    analizar();
  }

  async function importar() {
    if (ocupado || !vista) return;
    ocupado = importando = true;
    error = null;
    avance.reiniciar();
    try {
      informe = await api.multiempresa.importarCsvEmpresas(ruta, opciones());
      vista = null;
      if (informe.creadas.length) oncambio?.();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = importando = confirmar = false;
    }
  }

  function otro() {
    informe = null;
    vista = null;
    ruta = "";
    columnas = null;
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.defaultPrevented && (e.target as HTMLElement).tagName === "INPUT") {
      e.preventDefault();
      cambiarLectura();
    } else if (e.key === "Escape" && !e.defaultPrevented && !confirmar && !ocupado) {
      e.preventDefault();
      if (vista) vista = null;
      else if (informe) otro();
      else oncancelar?.();
    }
  }

  const total = (n: number) => n.toLocaleString("es-ES");
  const ejemplo = (i: number) => vista?.cabeceras[i] ?? "";
</script>

{#snippet problemas(filas: FilaEmpresaCsv[], titulo: string)}
  <div data-tutorial="csv-empresas-problemas">
    <h3 class="mb-1 text-[13px] font-semibold">{titulo} ({total(filas.length)})</h3>
    <ul class="seleccionable flex max-h-44 flex-col gap-0.5 overflow-y-auto text-[12px]">
      {#each filas as f (f.linea)}
        <li>
          <span class="font-medium tabular-nums">Línea {f.linea}</span>{f.nombre ? ` · ${f.nombre}` : ""}{f.nif ? ` (${f.nif})` : ""} —
          <span class={ACCIONES[f.accion].clase}>{f.motivo}</span>
        </li>
      {/each}
    </ul>
  </div>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="flex flex-col gap-4" onkeydown={teclado}>
  {#if !vista && !informe}
    <p class="text-[13px] text-texto-2">
      Da de alta de una vez todas las empresas de una hoja de cálculo guardada como CSV. Hacen falta el <strong>nombre</strong> y el
      <strong>NIF</strong>; el resto de columnas (dirección, código postal, población, provincia, teléfono, correo, IBAN, ejercicio…) son
      opcionales. Antes de crear nada verás qué pasará con cada fila.
    </p>
    <div class="flex flex-wrap items-end gap-4">
      <Campo id="csv-empresas-ruta" etiqueta="Fichero CSV" ayuda="La primera fila debe tener los nombres de las columnas (Nombre, NIF…)." clase="min-w-72 flex-1">
        <div class="flex gap-2">
          <input id="csv-empresas-ruta" class="entrada min-w-0 flex-1" autocomplete="off" spellcheck="false" placeholder="Elige un fichero con «Examinar…»"
            bind:value={ruta} aria-describedby="csv-empresas-ruta-mensaje" />
          <button type="button" class="boton boton-secundario shrink-0" onclick={examinar} disabled={ocupado} data-tutorial="csv-empresas-examinar">
            <Icono nombre="carpeta" /> Examinar…
          </button>
        </div>
      </Campo>
      <Campo id="csv-empresas-ejercicio" etiqueta="Ejercicio en curso" ayuda="Para las filas sin columna de ejercicio." clase="w-36">
        <Selector id="csv-empresas-ejercicio" opciones={anios} bind:valor={ejercicio} />
      </Campo>
    </div>
  {/if}

  {#if vista}
    <div class="flex flex-wrap items-end gap-4" data-tutorial="csv-empresas-lectura">
      <div class="flex flex-col gap-1">
        <span class="text-[12px] font-medium text-texto-2">Separador</span>
        <Segmentado etiqueta="Separador" opciones={SEPARADORES} valor={separador ?? ";"} oncambio={(v) => ((separador = v), cambiarLectura())} />
      </div>
      <div class="flex flex-col gap-1">
        <span class="text-[12px] font-medium text-texto-2">Codificación</span>
        <Segmentado etiqueta="Codificación" opciones={CODIFICACIONES} valor={codificacion ?? "utf8"} oncambio={(v) => ((codificacion = v), cambiarLectura())} />
      </div>
    </div>

    <div data-tutorial="csv-empresas-columnas">
      <h3 class="mb-1 text-[13px] font-semibold">Columnas del fichero</h3>
      <div class="rounded-md border border-borde">
        <table class="tabla-fc" aria-label="Columnas del fichero">
          <thead><tr><th>Columna</th><th>Va a</th></tr></thead>
          <tbody>
            {#each vista.cabeceras as _, i (i)}
              <tr>
                <td title={ejemplo(i)}>{ejemplo(i) || `(columna ${i + 1})`}</td>
                <td class="w-72">
                  <Selector id="csv-empresas-columna-{i}" opciones={opcionesCampo} valor={columnas?.[i] ?? ""} oncambio={(campo) => cambiarColumna(i, campo)} />
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <p class="mt-1 text-[12px] text-texto-2">* Obligatorio. Las columnas «(no importar)» se ignoran.</p>
    </div>

    <dl class="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-2" data-tutorial="csv-empresas-resumen">
      {#each [["Filas", vista.resumen.filas], ["Nuevas", vista.resumen.nuevas], ["Duplicadas", vista.resumen.duplicadas], ["Rechazadas", vista.resumen.rechazadas]] as [nombre, n] (nombre)}
        <div class="rounded-md bg-fondo px-3 py-1.5">
          <dt class="truncate text-[11px] font-semibold tracking-wide text-texto-2 uppercase">{nombre}</dt>
          <dd class={["text-base font-semibold tabular-nums", nombre === "Rechazadas" && n ? "text-peligro" : ""]}>{total(Number(n))}</dd>
        </div>
      {/each}
    </dl>

    <div data-tutorial="csv-empresas-filas">
      <h3 class="mb-1 text-[13px] font-semibold">Vista previa {vista.filas.length < vista.resumen.filas ? `(primeras ${vista.filas.length} filas)` : ""}</h3>
      <div class="seleccionable max-h-56 overflow-auto rounded-md border border-borde">
        <table class="tabla-fc" aria-label="Vista previa">
          <thead><tr><th>Línea</th><th>Qué pasa</th><th>Código</th><th>Empresa</th><th>NIF</th></tr></thead>
          <tbody>
            {#each vista.filas as f (f.linea)}
              <tr>
                <td class="tabular-nums">{f.linea}</td>
                <td class={ACCIONES[f.accion].clase}>{ACCIONES[f.accion].texto}</td>
                <td class="tabular-nums">{f.codigo}</td>
                <td>{f.nombre}</td>
                <td class="tabular-nums">{f.nif}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
    {#if vista.problemas.length}{@render problemas(vista.problemas, "No se importarán")}{/if}
  {:else if informe}
    <div class="flex items-center gap-3" aria-live="polite" data-tutorial="csv-empresas-informe">
      <div class="grid size-9 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="hecho" /></div>
      <h3 class="text-[14px] font-semibold">
        {total(informe.creadas.length)} {informe.creadas.length === 1 ? "empresa creada" : "empresas creadas"} · {total(informe.resumen.duplicadas)} duplicadas ·
        {total(informe.resumen.rechazadas)} rechazadas
      </h3>
    </div>
    {#if informe.problemas.length}{@render problemas(informe.problemas, "No importadas")}{/if}
  {/if}

  {#if importando}<BarraAvance avance={avance.actual} texto="Creando" />{/if}
  {#if error}
    <p role="alert" class="flex items-start gap-2 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px shrink-0" />{error}</p>
  {/if}

  <div class="flex items-center justify-end gap-2">
    {#if vista}
      <button type="button" class="boton boton-secundario mr-auto" onclick={() => (vista = null)} disabled={ocupado}><Icono nombre="izquierda" /> Otro fichero</button>
      <button type="button" class="boton boton-primario" disabled={ocupado || vista.resumen.nuevas === 0} onclick={() => (confirmar = true)} data-tutorial="csv-empresas-importar">
        <Icono nombre="importar" /> {ocupado ? "Creando…" : `Crear ${vista.resumen.nuevas ? total(vista.resumen.nuevas) : ""} empresas`}
      </button>
    {:else if informe}
      <button type="button" class="boton boton-secundario mr-auto" onclick={otro}>Importar otro fichero</button>
      {#if oncancelar}<button type="button" class="boton boton-primario" onclick={oncancelar}>Terminar</button>{/if}
    {:else}
      {#if oncancelar}<button type="button" class="boton boton-secundario" onclick={oncancelar}>Cancelar <kbd>Esc</kbd></button>{/if}
      <button type="button" class="boton boton-primario" disabled={ocupado || !ruta.trim()} onclick={cambiarLectura} data-tutorial="csv-empresas-analizar">
        <Icono nombre="buscar" /> {ocupado ? "Analizando…" : "Analizar"} <kbd>Intro</kbd>
      </button>
    {/if}
  </div>
</div>

{#if confirmar && vista}
  <Confirmacion
    titulo="¿Crear {total(vista.resumen.nuevas)} empresas?"
    mensaje="Se crearán las filas marcadas como nuevas, con código automático. Las duplicadas y rechazadas no se crean. Cada empresa tendrá la configuración por omisión."
    textoConfirmar={ocupado ? "Creando…" : "Crear"}
    {ocupado}
    onconfirmar={importar}
    oncancelar={() => (confirmar = false)}
  />
{/if}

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
</style>
