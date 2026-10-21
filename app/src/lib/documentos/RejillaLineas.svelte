<script lang="ts" module>
  const OPCIONALES = ["talla", "color", "lote", "caducidad"] as const;
  /** Columnas de tallas y colores y de trazabilidad, visibles solo si la empresa las usa. */
  export type ColumnasVariantes = Partial<Record<(typeof OPCIONALES)[number], boolean>>;
</script>

<script lang="ts">
  import { tick } from "svelte";
  import { formatearFecha, formatearImporte, formatearPorcentaje, leerFecha } from "../numeros";
  import { lineaVacia, type ExistenciaLote, type Linea } from "../tipos";
  import { resumirLinea } from "./lineaArticulo";
  import CampoNumero from "../componentes/CampoNumero.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import CeldaLote from "./CeldaLote.svelte";

  // Rejilla de líneas editable con el teclado de FactuCont: Ins (o ↓ en la última línea) añade
  // una línea, Alt+Ins un comentario, Ctrl+Supr borra la línea, ↑↓ cambian de línea en la misma
  // columna e Intro pasa a la celda siguiente. Los importes los calcula el backend.

  const BASICAS = ["codigo", "descripcion", "cantidad", "precio", "descuento", "iva"] as const;
  type Columna = (typeof BASICAS)[number] | (typeof OPCIONALES)[number];

  let {
    lineas = $bindable(),
    importes,
    tiposIva,
    exento = false,
    soloLectura = false,
    invalida = false,
    oncambio,
    variantes = {},
    resolverCodigo,
    lotesDe,
    resumir = false,
  }: {
    lineas: Linea[];
    /** Importe de cada línea (de `calcular_totales`), en el mismo orden. */
    importes: string[];
    tiposIva: string[];
    exento?: boolean;
    soloLectura?: boolean;
    invalida?: boolean;
    oncambio?: () => void;
    variantes?: ColumnasVariantes;
    /** Reconoce el código tecleado o leído con el lector y devuelve los datos de la línea con ese
     * artículo (descripción, precio, talla y color…); `null` si no es de ningún artículo. */
    resolverCodigo?: (codigo: string, linea: Linea) => Promise<Partial<Linea> | null>;
    /** Configuración «resumir artículos»: un artículo que ya está en otra línea suma su cantidad. */
    resumir?: boolean;
    /** Ventas con trazabilidad: lotes con existencias del artículo de la línea (FEFO) para elegir
     * en la celda «Lote». Sin ella, el lote solo se escribe. */
    lotesDe?: (linea: Linea) => Promise<ExistenciaLote[]>;
  } = $props();

  async function resolver(linea: Linea) {
    if (!resolverCodigo || soloLectura) return;
    const leido = linea.codigo.trim();
    const datos = leido ? await resolverCodigo(leido, linea).catch(() => null) : null;
    if (linea.codigo.trim() !== leido) return;
    if (datos) Object.assign(linea, datos);
    else linea.articulo_id = null;
    const fila = lineas.indexOf(linea);
    const resumida = datos && resumir ? resumirLinea(lineas, fila) : null;
    cambiado();
    if (resumida !== null) enfocar(resumida, "cantidad");
  }

  const extra = $derived(OPCIONALES.filter((c) => variantes[c]));
  const COLUMNAS: Columna[] = $derived([BASICAS[0], BASICAS[1], ...extra, ...BASICAS.slice(2)]);
  const ANCHOS: Record<(typeof OPCIONALES)[number], string> = { talla: "w-16", color: "w-28", lote: "w-24", caducidad: "w-28" };
  const TITULOS: Record<(typeof OPCIONALES)[number], string> = { talla: "Talla", color: "Color", lote: "Lote", caducidad: "Caducidad" };

  let contenedor: HTMLDivElement;
  let filaActiva = $state(0);

  const opcionesIva = $derived.by(() => {
    const tipos = [...tiposIva];
    for (const l of lineas) if (!l.comentario && !tipos.includes(l.iva)) tipos.push(l.iva);
    return tipos.map((t) => ({ valor: t, etiqueta: formatearPorcentaje(t) }));
  });

  function cambiado() {
    oncambio?.();
  }

  async function enfocar(fila: number, columna: Columna | "texto" = "codigo") {
    await tick();
    const linea = lineas[fila];
    const col = linea?.comentario && columna !== "texto" ? "texto" : columna;
    const celda = contenedor.querySelector<HTMLElement>(`[data-fila="${fila}"][data-col="${col}"]`);
    const destino = celda?.matches("input, button") ? celda : celda?.querySelector<HTMLElement>("input, button");
    destino?.focus();
    filaActiva = fila;
  }

  export function anadir(comentario = false, despues = filaActiva) {
    if (soloLectura) return;
    const nueva = comentario
      ? { ...lineaVacia(tiposIva[0] ?? "0"), comentario: true, cantidad: "0", mueve_stock: false }
      : lineaVacia(tiposIva[0] ?? "0");
    const posicion = lineas.length === 0 ? 0 : Math.min(despues + 1, lineas.length);
    lineas.splice(posicion, 0, nueva);
    cambiado();
    enfocar(posicion, comentario ? "texto" : "codigo");
  }

  function borrar(fila: number) {
    if (soloLectura || fila < 0 || fila >= lineas.length) return;
    lineas.splice(fila, 1);
    cambiado();
    if (lineas.length > 0) enfocar(Math.min(fila, lineas.length - 1));
  }

  function vacia(l: Linea): boolean {
    return !l.codigo.trim() && !l.descripcion.trim() && (l.comentario || l.precio === "0" || l.precio === "");
  }

  /** En la celda de IVA, Intro y ↑↓ siguen moviendo por la rejilla; la lista se abre con Alt+↓ o Espacio. */
  function alPulsarIva(e: KeyboardEvent) {
    if (e.altKey || (e.target as HTMLElement).getAttribute("aria-expanded") === "true") return;
    if (!["Enter", "ArrowDown", "ArrowUp"].includes(e.key)) return;
    e.stopPropagation();
    teclado(e);
  }

  function posicion(e: KeyboardEvent): { fila: number; columna: Columna | "texto" } | null {
    const celda = (e.target as HTMLElement).closest<HTMLElement>("[data-fila]");
    if (!celda) return null;
    return { fila: Number(celda.dataset.fila), columna: celda.dataset.col as Columna | "texto" };
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented || soloLectura) return;
    const pos = posicion(e);
    if (!pos) return;
    const { fila, columna } = pos;
    if (e.key === "Insert" && !e.ctrlKey && !e.shiftKey) {
      e.preventDefault();
      anadir(e.altKey, fila);
    } else if (e.key === "Delete" && e.ctrlKey) {
      e.preventDefault();
      borrar(fila);
    } else if (e.key === "ArrowDown" && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      if (fila < lineas.length - 1) enfocar(fila + 1, columna);
      else if (!vacia(lineas[fila])) anadir(false, fila);
    } else if (e.key === "ArrowUp" && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      if (fila > 0) enfocar(fila - 1, columna);
    } else if (e.key === "Enter" && !e.ctrlKey && !e.altKey && !e.shiftKey) {
      e.preventDefault();
      e.stopPropagation();
      const i = columna === "texto" ? COLUMNAS.length - 1 : COLUMNAS.indexOf(columna);
      if (i < COLUMNAS.length - 1) enfocar(fila, COLUMNAS[i + 1]);
      else if (fila < lineas.length - 1) enfocar(fila + 1, "codigo");
      else anadir(false, fila);
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={contenedor}
  class={["rejilla overflow-hidden rounded-lg border bg-superficie", invalida ? "border-peligro" : "border-borde"]}
  onkeydown={teclado}
  data-tutorial="documento-lineas"
  onfocusin={(e) => {
    const celda = (e.target as HTMLElement).closest<HTMLElement>("[data-fila]");
    if (celda) filaActiva = Number(celda.dataset.fila);
  }}
>
  <table class="w-full table-fixed border-separate border-spacing-0 text-[13px]" aria-label="Líneas del documento">
    <colgroup>
      <col class="w-9" />
      <col class="w-28" />
      <col />
      {#each extra as c (c)}<col class={ANCHOS[c]} />{/each}
      <col class="w-24" />
      <col class="w-28" />
      <col class="w-20" />
      <col class="w-24" />
      <col class="w-28" />
      <col class="w-9" />
    </colgroup>
    <thead>
      <tr>
        <th scope="col" class="text-right">#</th>
        <th scope="col">Código</th>
        <th scope="col">Descripción</th>
        {#each extra as c (c)}<th scope="col">{TITULOS[c]}</th>{/each}
        <th scope="col" class="text-right">Cantidad</th>
        <th scope="col" class="text-right">Precio</th>
        <th scope="col" class="text-right">Dto. %</th>
        <th scope="col">IVA</th>
        <th scope="col" class="text-right">Importe</th>
        <th scope="col"><span class="sr-only">Acciones</span></th>
      </tr>
    </thead>
    <tbody>
      {#each lineas as linea, i (linea)}
        <tr class:activa={i === filaActiva} class:comentario={linea.comentario}>
          <td class="text-right text-[12px] tabular-nums text-texto-2">{i + 1}</td>
          {#if linea.comentario}
            <td colspan={6 + extra.length} data-fila={i} data-col="texto">
              <div class="flex items-center gap-2">
                <Icono nombre="comentario" tamano={14} clase="text-texto-2" />
                <input
                  class="celda italic"
                  aria-label="Comentario de la línea {i + 1}"
                  maxlength="100"
                  bind:value={linea.descripcion}
                  readonly={soloLectura}
                  oninput={cambiado}
                />
              </div>
            </td>
          {:else}
            <td data-fila={i} data-col="codigo">
              <input
                class="celda"
                aria-label="Código de la línea {i + 1}"
                maxlength="14"
                bind:value={linea.codigo}
                readonly={soloLectura}
                oninput={cambiado}
                onchange={() => resolver(linea)}
              />
            </td>
            <td data-fila={i} data-col="descripcion">
              <input
                class="celda"
                aria-label="Descripción de la línea {i + 1}"
                maxlength="100"
                bind:value={linea.descripcion}
                readonly={soloLectura}
                oninput={cambiado}
              />
            </td>
            {#each extra as c (c)}
              <td data-fila={i} data-col={c}>
                {#if c === "caducidad"}
                  <input
                    class="celda tabular-nums"
                    aria-label="Caducidad del lote de la línea {i + 1}"
                    placeholder="dd/mm/aaaa"
                    value={formatearFecha(linea.caducidad ?? null)}
                    readonly={soloLectura}
                    onchange={(e) => {
                      const texto = e.currentTarget.value.trim();
                      linea.caducidad = texto ? leerFecha(texto) : null;
                      e.currentTarget.value = formatearFecha(linea.caducidad ?? null);
                      cambiado();
                    }}
                  />
                {:else if c === "lote" && lotesDe && !soloLectura}
                  <CeldaLote
                    id="linea-{i}-lote"
                    etiqueta="Lote de la línea {i + 1}"
                    bind:valor={() => linea.lote ?? "", (v) => (linea.lote = v)}
                    cargar={linea.articulo_id != null ? () => lotesDe(linea) : undefined}
                    oncambio={cambiado}
                  />
                {:else}
                  <input
                    class={["celda", c !== "color" && "uppercase"]}
                    aria-label="{TITULOS[c]} de la línea {i + 1}"
                    maxlength={c === "talla" ? 4 : c === "lote" ? 10 : 20}
                    bind:value={() => linea[c] ?? "", (v) => (linea[c] = v)}
                    readonly={soloLectura}
                    oninput={cambiado}
                  />
                {/if}
              </td>
            {/each}
            <td data-fila={i} data-col="cantidad">
              <CampoNumero clase="celda" etiqueta="Cantidad de la línea {i + 1}" bind:valor={linea.cantidad} soloLectura={soloLectura} oncambio={cambiado} />
            </td>
            <td data-fila={i} data-col="precio">
              <CampoNumero clase="celda" etiqueta="Precio de la línea {i + 1}" decimales={2} bind:valor={linea.precio} soloLectura={soloLectura} oncambio={cambiado} />
            </td>
            <td data-fila={i} data-col="descuento">
              <CampoNumero clase="celda" etiqueta="Descuento de la línea {i + 1}" bind:valor={linea.descuento} soloLectura={soloLectura} oncambio={cambiado} />
            </td>
            <td data-fila={i} data-col="iva" class="celda-iva" class:exento onkeydowncapture={alPulsarIva}>
              {#if soloLectura}
                <span class="px-2 tabular-nums">{formatearPorcentaje(linea.iva)}</span>
              {:else}
                <Selector id="linea-{i}-iva" opciones={opcionesIva} bind:valor={linea.iva} oncambio={cambiado} />
              {/if}
            </td>
          {/if}
          <td class="text-right font-medium tabular-nums">
            {#if !linea.comentario}{formatearImporte(importes[i] ?? "0")}{/if}
          </td>
          <td>
            {#if !soloLectura}
              <button
                type="button"
                tabindex="-1"
                class="grid size-7 place-items-center rounded text-texto-2 hover:bg-peligro-suave hover:text-peligro"
                title="Borrar la línea (Ctrl+Supr)"
                aria-label="Borrar la línea {i + 1}"
                onclick={() => borrar(i)}
              >
                <Icono nombre="borrar" tamano={14} />
              </button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>

  {#if lineas.length === 0}
    <p class="px-4 py-6 text-center text-[13px] text-texto-2">
      {soloLectura ? "El documento no tiene líneas." : "Sin líneas todavía."}
    </p>
  {/if}

  {#if !soloLectura}
    <div class="flex items-center gap-2 border-t border-borde px-2 py-1.5">
      <button type="button" class="boton boton-secundario h-7" onclick={() => anadir(false, lineas.length - 1)} data-tutorial="documento-anadir-linea">
        <Icono nombre="mas" tamano={14} /> Añadir línea <kbd>Ins</kbd>
      </button>
      <button type="button" class="boton boton-secundario h-7" onclick={() => anadir(true, lineas.length - 1)} data-tutorial="documento-comentario">
        <Icono nombre="comentario" tamano={14} /> Comentario <kbd>Alt+Ins</kbd>
      </button>
      {#if exento}
        <span class="ml-auto text-[12px] text-texto-2">Documento exento: todas las líneas tributan al 0 %.</span>
      {/if}
    </div>
  {/if}
</div>

<style>
  th {
    height: 2rem;
    padding: 0 0.5rem;
    border-bottom: 1px solid var(--borde);
    background: var(--superficie);
    color: var(--texto-secundario);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-align: left;
    text-transform: uppercase;
  }
  td {
    height: 2.25rem;
    padding: 0 0.25rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
  }
  tr.activa td {
    background: color-mix(in srgb, var(--acento-suave) 45%, var(--superficie));
  }
  tr.activa td:first-child {
    box-shadow: inset 3px 0 0 var(--acento);
  }
  tr.comentario td {
    color: var(--texto-secundario);
  }
  /* Celdas sin marco hasta que tienen el foco: aspecto de rejilla, no de formulario. */
  :global(.rejilla .celda) {
    width: 100%;
    height: 1.75rem;
    padding: 0 0.375rem;
    border: 1px solid transparent;
    border-radius: 0.25rem;
    background: transparent;
    color: inherit;
    font-size: 13px;
  }
  :global(.rejilla .celda:hover:not([readonly])) {
    border-color: var(--borde);
  }
  :global(.rejilla .celda:focus) {
    outline: none;
    border-color: var(--acento);
    background: var(--superficie);
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--acento) 20%, transparent);
  }
  .celda-iva :global(.entrada) {
    height: 1.75rem;
    border-color: transparent;
    background: transparent;
  }
  .celda-iva :global(.entrada:hover) {
    border-color: var(--borde);
  }
  .celda-iva.exento {
    opacity: 0.55;
  }
</style>
