<script lang="ts">
  import * as api from "../api";
  import { elegirCsv } from "../dialogos";
  import { mensajeError } from "../errores";
  import type { AccionFilaCsv, CodificacionCsv, DestinoCsv, ExistentesCsv, FilaCsv, InformeCsv, OpcionesCsv, VistaPreviaCsv } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";

  // Ficheros › Importar un CSV en la empresa abierta: fichero y destino → vista previa con las
  // columnas (editables), qué pasará con cada fila y las rechazadas → informe. Toda la lógica
  // está en el caso de uso (ServicioImportacionCsv); aquí solo se presenta.

  const DESTINOS: { valor: DestinoCsv; etiqueta: string }[] = [
    { valor: "clientes", etiqueta: "Clientes" },
    { valor: "proveedores", etiqueta: "Proveedores" },
    { valor: "articulos", etiqueta: "Artículos" },
    { valor: "formas_pago", etiqueta: "Formas de pago" },
  ];
  const SEPARADORES = [
    { valor: ";", etiqueta: "Punto y coma" },
    { valor: ",", etiqueta: "Coma" },
    { valor: "\t", etiqueta: "Tabulador" },
  ];
  const CODIFICACIONES: { valor: CodificacionCsv; etiqueta: string }[] = [
    { valor: "utf8", etiqueta: "UTF-8" },
    { valor: "windows1252", etiqueta: "Windows (ANSI)" },
  ];
  const EXISTENTES: { valor: ExistentesCsv; etiqueta: string }[] = [
    { valor: "saltar", etiqueta: "Dejarlos como están" },
    { valor: "actualizar", etiqueta: "Actualizarlos" },
  ];
  const ACCIONES: Record<AccionFilaCsv, { texto: string; clase: string }> = {
    nueva: { texto: "Nueva", clase: "text-estado-cobrada" },
    actualiza: { texto: "Actualiza", clase: "text-estado-emitida" },
    salta: { texto: "Se salta", clase: "text-texto-2" },
    rechazada: { texto: "Rechazada", clase: "text-peligro" },
  };

  let destino = $state<DestinoCsv>("clientes");
  let ruta = $state("");
  let separador = $state<string | null>(null);
  let codificacion = $state<CodificacionCsv | null>(null);
  let columnas = $state<string[] | null>(null);
  let existentes = $state<ExistentesCsv>("saltar");
  let vista = $state<VistaPreviaCsv | null>(null);
  let informe = $state<InformeCsv | null>(null);
  let error = $state<string | null>(null);
  let ocupado = $state(false);
  let confirmar = $state(false);

  const opcionesCampo = $derived([
    { valor: "", etiqueta: "(no importar)" },
    ...(vista?.campos ?? []).map((c) => ({ valor: c.campo, etiqueta: c.obligatorio ? `${c.nombre} *` : c.nombre })),
  ]);
  const aImportar = $derived(vista ? vista.resumen.nuevas + vista.resumen.actualizadas : 0);
  const nombreDestino = $derived(DESTINOS.find((d) => d.valor === destino)!.etiqueta.toLowerCase());

  function opciones(): OpcionesCsv {
    return { destino, separador, codificacion, columnas, existentes };
  }

  async function analizar() {
    if (ocupado || !ruta.trim()) return;
    ocupado = true;
    error = null;
    informe = null;
    try {
      vista = await api.importacion.analizarCsv(ruta, opciones());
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
    // Fichero nuevo: se vuelve a detectar todo.
    separador = null;
    codificacion = null;
    columnas = null;
    await analizar();
  }

  /** Otro destino: las columnas se vuelven a reconocer por su nombre. */
  function cambiarDestino() {
    columnas = null;
    if (vista || informe) analizar();
  }

  /** Separador o codificación distintos: cambian las columnas que se leen. */
  function cambiarLectura() {
    columnas = null;
    analizar();
  }

  function cambiarColumna(i: number, campo: string) {
    if (!columnas) return;
    // Un campo solo puede ir a una columna: se quita de la que lo tuviera.
    columnas = columnas.map((c, j) => (j === i ? campo : c === campo && campo !== "" ? "" : c));
    analizar();
  }

  async function importar() {
    if (ocupado || !vista) return;
    ocupado = true;
    error = null;
    try {
      informe = await api.importacion.importarCsv(ruta, opciones());
      vista = null;
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
      confirmar = false;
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
    }
  }

  const total = (n: number) => n.toLocaleString("es-ES");
  const ejemplo = (i: number) => vista?.filas.find((f) => f.valores[i]?.trim())?.valores[i] ?? "";
</script>

{#snippet listaFilas(filas: FilaCsv[], titulo: string, clase: string)}
  <div>
    <h3 class={["mb-1 text-[13px] font-semibold", clase]}>{titulo} ({total(filas.length)})</h3>
    <ul class="flex max-h-48 flex-col gap-0.5 overflow-y-auto text-[12px]">
      {#each filas as f (f.linea)}
        <li><span class="font-medium tabular-nums">Línea {f.linea}{f.clave ? ` · ${f.clave}` : ""}</span> — <span class="text-texto-2">{f.motivo}</span></li>
      {/each}
    </ul>
  </div>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="flex max-w-5xl flex-col gap-4" onkeydown={teclado}>
  <section class="u-tarjeta flex items-center gap-4">
    <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="lista" tamano={20} /></div>
    <div class="min-w-0">
      <h2 class="u-titulo">Importar desde un CSV</h2>
      <p class="u-texto">
        Da de alta o actualiza clientes, proveedores, artículos o formas de pago de la empresa abierta a partir de una
        hoja de cálculo guardada como CSV. Antes de importar verás qué pasará con cada fila.
      </p>
    </div>
  </section>

  <section class="u-tarjeta flex flex-col gap-4" data-tutorial="utilidades-csv">
    <div class="flex flex-wrap items-end gap-4">
      <div class="flex flex-col gap-1" data-tutorial="utilidades-csv-destino">
        <span class="text-[12px] font-medium text-texto-2">Qué importas</span>
        <Segmentado etiqueta="Qué importas" opciones={DESTINOS} bind:valor={destino} oncambio={cambiarDestino} />
      </div>
      <div class="flex flex-col gap-1" data-tutorial="utilidades-csv-existentes">
        <span class="text-[12px] font-medium text-texto-2">Si ya existen (mismo código)</span>
        <Segmentado etiqueta="Si ya existen" opciones={EXISTENTES} bind:valor={existentes} oncambio={() => vista && analizar()} />
      </div>
    </div>

    <Campo id="csv-fichero" etiqueta="Fichero CSV" ayuda="La primera fila debe tener los nombres de las columnas (Código, Nombre, NIF…).">
      <div class="flex gap-2">
        <input
          id="csv-fichero"
          class="entrada min-w-0 flex-1"
          autocomplete="off"
          spellcheck="false"
          placeholder="Elige un fichero con «Examinar…»"
          bind:value={ruta}
          aria-describedby="csv-fichero-mensaje"
        />
        <button type="button" class="boton boton-secundario shrink-0" onclick={examinar} disabled={ocupado} data-tutorial="utilidades-csv-examinar">
          <Icono nombre="carpeta" /> Examinar…
        </button>
        <button type="button" class="boton boton-secundario shrink-0" onclick={cambiarLectura} disabled={ocupado || !ruta.trim()} data-tutorial="utilidades-csv-analizar">
          <Icono nombre="buscar" /> Analizar <kbd>Intro</kbd>
        </button>
      </div>
    </Campo>

    {#if vista}
      <div class="flex flex-wrap items-end gap-4" data-tutorial="utilidades-csv-lectura">
        <div class="flex flex-col gap-1">
          <span class="text-[12px] font-medium text-texto-2">Separador</span>
          <Segmentado etiqueta="Separador" opciones={SEPARADORES} valor={separador ?? ";"} oncambio={(v) => ((separador = v), cambiarLectura())} />
        </div>
        <div class="flex flex-col gap-1">
          <span class="text-[12px] font-medium text-texto-2">Codificación</span>
          <Segmentado etiqueta="Codificación" opciones={CODIFICACIONES} valor={codificacion ?? "utf8"} oncambio={(v) => ((codificacion = v), cambiarLectura())} />
        </div>
      </div>

      <div data-tutorial="utilidades-csv-columnas">
        <h3 class="mb-1 text-[13px] font-semibold">Columnas del fichero</h3>
        <table class="u-listado" aria-label="Columnas del fichero">
          <colgroup><col class="w-[30%]" /><col class="w-[35%]" /><col /></colgroup>
          <thead><tr><th>Columna</th><th>Va a</th><th>Ejemplo</th></tr></thead>
          <tbody>
            {#each vista.cabeceras as cabecera, i (i)}
              <tr>
                <td class="truncate" title={cabecera}>{cabecera || `(columna ${i + 1})`}</td>
                <td class="overflow-visible!">
                  <Selector id="csv-columna-{i}" opciones={opcionesCampo} valor={columnas?.[i] ?? ""} oncambio={(campo) => cambiarColumna(i, campo)} />
                </td>
                <td class="truncate text-texto-2" title={ejemplo(i)}>{ejemplo(i)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="mt-1 text-[12px] text-texto-2">* Obligatorio para dar de alta. Las columnas «(no importar)» se ignoran.</p>
      </div>

      {#if vista.avisos.length}
        <ul class="flex flex-col gap-1 rounded-md bg-fondo px-3 py-2 text-[12px] text-texto-2">
          {#each vista.avisos as a, i (i)}<li class="flex items-start gap-1.5"><Icono nombre="alerta" tamano={13} clase="mt-px shrink-0" />{a}</li>{/each}
        </ul>
      {/if}

      <dl class="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-2" data-tutorial="utilidades-csv-resumen">
        {#each [["Filas", vista.resumen.filas], ["Nuevas", vista.resumen.nuevas], ["Se actualizan", vista.resumen.actualizadas], ["Se saltan", vista.resumen.saltadas], ["Rechazadas", vista.resumen.rechazadas]] as [nombre, n] (nombre)}
          <div class="rounded-md bg-fondo px-3 py-1.5">
            <dt class="truncate text-[11px] font-semibold tracking-wide text-texto-2 uppercase">{nombre}</dt>
            <dd class={["text-base font-semibold tabular-nums", nombre === "Rechazadas" && n ? "text-peligro" : ""]}>{total(Number(n))}</dd>
          </div>
        {/each}
      </dl>

      <div data-tutorial="utilidades-csv-filas">
        <h3 class="mb-1 text-[13px] font-semibold">
          Vista previa {vista.filas.length < vista.resumen.filas ? `(primeras ${vista.filas.length} filas)` : ""}
        </h3>
        <div class="max-h-72 overflow-auto rounded-md border border-borde">
          <table class="u-listado" aria-label="Vista previa">
            <colgroup><col class="w-16" /><col class="w-28" /><col class="w-32" /><col /></colgroup>
            <thead><tr><th>Línea</th><th>Qué pasa</th><th>{destino === "formas_pago" ? "Nombre" : "Código"}</th><th>Detalle</th></tr></thead>
            <tbody>
              {#each vista.filas as f (f.linea)}
                <tr>
                  <td class="tabular-nums">{f.linea}</td>
                  <td class={ACCIONES[f.accion].clase}>{ACCIONES[f.accion].texto}</td>
                  <td class="truncate tabular-nums">{f.clave || (f.accion === "nueva" ? "Automático" : "")}</td>
                  <td class="truncate text-texto-2" title={f.motivo || f.valores.join(" · ")}>{f.motivo || f.valores.filter((v) => v.trim()).join(" · ")}</td>
                </tr>
              {:else}
                <tr><td colspan="4" class="text-texto-2">El fichero solo tiene la cabecera.</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      </div>

      {#if vista.rechazadas.length}
        {@render listaFilas(vista.rechazadas, "Filas rechazadas", "text-peligro")}
      {/if}

      <div class="flex items-center justify-end gap-2">
        <button type="button" class="boton boton-primario" disabled={ocupado || aImportar === 0} onclick={() => (confirmar = true)} data-tutorial="utilidades-csv-importar">
          <Icono nombre="importar" /> {ocupado ? "Importando…" : `Importar ${aImportar ? total(aImportar) : ""}`}
        </button>
      </div>
    {:else if informe}
      <div class="flex items-center gap-3" aria-live="polite">
        <div class="grid size-9 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="hecho" /></div>
        <h3 class="text-[14px] font-semibold">
          {total(informe.resumen.nuevas)} nuevos y {total(informe.resumen.actualizadas)} actualizados · {total(informe.resumen.saltadas)} saltados ·
          {total(informe.resumen.rechazadas)} rechazados
        </h3>
      </div>
      {#if informe.rechazadas.length}{@render listaFilas(informe.rechazadas, "No importadas", "text-peligro")}{/if}
      {#if informe.avisos.length}{@render listaFilas(informe.avisos, "Importadas con avisos", "")}{/if}
      <div class="flex justify-end">
        <button type="button" class="boton boton-secundario" onclick={otro}>Importar otro fichero</button>
      </div>
    {/if}

    {#if error}
      <p role="alert" class="flex items-start gap-2 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px shrink-0" />{error}</p>
    {/if}
  </section>
</div>

{#if confirmar && vista}
  <Confirmacion
    titulo="¿Importar {total(aImportar)} {nombreDestino}?"
    mensaje="Se darán de alta {total(vista.resumen.nuevas)} y se actualizarán {total(vista.resumen.actualizadas)}. Las filas rechazadas no se importan. Si tienes dudas, haz antes una copia de seguridad."
    textoConfirmar={ocupado ? "Importando…" : "Importar"}
    {ocupado}
    onconfirmar={importar}
    oncancelar={() => (confirmar = false)}
  />
{/if}
