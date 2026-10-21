<script lang="ts">
  import * as api from "../api";
  import type { Bien, CuadroAmortizacion, LibroBienes } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import BotonGuardar from "./BotonGuardar.svelte";
  import { destinoCsv, destinoPdf } from "./exportaciones";
  import EditorBien from "./EditorBien.svelte";
  import { fecha, importe, porcentaje, textoError } from "./formato";

  let { ejercicio, onaviso }: { ejercicio: number; onaviso: (texto: string) => void } = $props();

  let bienes = $state<Bien[]>([]);
  let libro = $state<LibroBienes | null>(null);
  let cuadro = $state<CuadroAmortizacion | null>(null);
  let seleccionado = $state<number | null>(null);
  let soloAmortizaciones = $state(false);
  let error = $state<string | null>(null);
  /** `undefined` = editor cerrado; `null` = alta. */
  let editando = $state<Bien | null | undefined>(undefined);
  let aBorrar = $state<Bien | null>(null);

  const actual = $derived(bienes.find((b) => b.id === seleccionado) ?? null);

  $effect(() => {
    cargar(ejercicio, soloAmortizaciones);
  });

  $effect(() => {
    cargarCuadro(seleccionado);
  });

  async function cargar(e: number, solo: boolean, seleccionar: number | null = seleccionado) {
    try {
      const [lista, l] = await Promise.all([api.bienes.listar(), api.bienes.libro(e, solo)]);
      bienes = lista;
      libro = l;
      seleccionado = lista.some((b) => b.id === seleccionar) ? seleccionar : (lista[0]?.id ?? null);
      error = null;
    } catch (err) {
      error = textoError(err);
    }
  }

  async function cargarCuadro(id: number | null) {
    if (id === null) {
      cuadro = null;
      return;
    }
    try {
      cuadro = await api.bienes.cuadro(id);
    } catch (err) {
      error = textoError(err);
    }
  }

  function filaLibro(id: number) {
    return libro?.filas.find((f) => f.id === id);
  }

  async function guardado(bien: Bien) {
    const alta = editando === null;
    editando = undefined;
    onaviso(`${alta ? "Dado de alta" : "Guardado"} el bien «${bien.descripcion}»`);
    await cargar(ejercicio, soloAmortizaciones, bien.id);
    await cargarCuadro(bien.id);
  }

  async function borrar() {
    if (!aBorrar) return;
    const bien = aBorrar;
    try {
      await api.bienes.borrar(bien.id);
      aBorrar = null;
      onaviso(`Borrado el bien «${bien.descripcion}»`);
      await cargar(ejercicio, soloAmortizaciones, null);
    } catch (err) {
      error = textoError(err);
      aBorrar = null;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (editando !== undefined || aBorrar) return;
    // Con el diálogo de guardar abierto, las teclas son suyas.
    if (e.target instanceof HTMLElement && e.target.closest("[role=dialog]")) return;
    if (e.target instanceof HTMLElement && e.target.closest("input, textarea, [role=combobox], [role=radiogroup]")) return;
    const i = bienes.findIndex((b) => b.id === seleccionado);
    if (e.key === "Insert") editando = null;
    else if (e.key === "Enter" && actual && !(e.target instanceof HTMLElement && e.target.closest("button"))) editando = actual;
    else if (e.key === "Delete" && actual) aBorrar = actual;
    else if (e.key === "ArrowDown" && i < bienes.length - 1) seleccionado = bienes[i + 1].id;
    else if (e.key === "ArrowUp" && i > 0) seleccionado = bienes[i - 1].id;
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col gap-3">
  <div class="flex flex-wrap items-center gap-2">
    <Casilla id="bienes-solo" etiqueta="Solo bienes con amortización en {ejercicio}" bind:checked={soloAmortizaciones} />
    <div class="ml-auto flex gap-2">
      <BotonGuardar
        etiqueta="Imprimir (PDF)"
        icono="imprimir"
        data-tutorial="contabilidad-bienes-pdf"
        destino={() => destinoPdf("libro_bienes", { ejercicio, periodo: "0A" })}
        {onaviso}
      />
      <BotonGuardar
        etiqueta="Exportar libro {ejercicio}"
        data-tutorial="contabilidad-bienes-exportar"
        destino={() => destinoCsv("libro_bienes", { ejercicio, periodo: "0A" }, "Libro de bienes de inversión")}
        {onaviso}
      />
      <button type="button" class="boton boton-secundario" disabled={!actual} onclick={() => (editando = actual)} data-tutorial="contabilidad-bienes-editar">
        <Icono nombre="editar" /> Editar
      </button>
      <button type="button" class="boton boton-secundario" disabled={!actual} onclick={() => (aBorrar = actual)} data-tutorial="contabilidad-bienes-borrar">
        <Icono nombre="borrar" /> Borrar
      </button>
      <button type="button" class="boton boton-primario" onclick={() => (editando = null)} data-tutorial="contabilidad-bienes-nuevo">
        <Icono nombre="mas" /> Nuevo bien
      </button>
    </div>
  </div>

  {#if error}
    <p role="alert" class="flex items-center gap-2 rounded-md bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />{error}
    </p>
  {/if}

  <div class="grid min-h-0 flex-1 grid-cols-1 gap-4 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
    <div class="min-h-0 overflow-auto rounded-lg border border-borde bg-superficie" data-tutorial="contabilidad-bienes-lista">
      <table class="tabla-fiscal" aria-label="Bienes de inversión">
        <thead>
          <tr>
            <th>Descripción</th>
            <th class="w-24">Inicio uso</th>
            <th class="w-28 text-right">Valor</th>
            <th class="w-16 text-right">%</th>
            <th class="w-28 text-right">Amort. {ejercicio}</th>
            <th class="w-28 text-right">Pendiente</th>
          </tr>
        </thead>
        <tbody>
          {#each bienes.filter((b) => !soloAmortizaciones || filaLibro(b.id)) as b (b.id)}
            {@const fila = filaLibro(b.id)}
            <tr
              aria-selected={b.id === seleccionado}
              onclick={() => (seleccionado = b.id)}
              ondblclick={() => (editando = b)}
            >
              <td>
                {b.descripcion}
                {#if b.fecha_baja}<span class="etiqueta">baja {fecha(b.fecha_baja)}</span>{/if}
              </td>
              <td class="tabular-nums">{fecha(b.fecha_inicio_uso ?? b.fecha_adquisicion)}</td>
              <td class="text-right tabular-nums">{importe(b.valor_adquisicion)}</td>
              <td class="text-right tabular-nums">{porcentaje(b.porcentaje_anual)}</td>
              <td class="text-right tabular-nums">{fila ? importe(fila.amortizacion_ejercicio) : "—"}</td>
              <td class="text-right tabular-nums">{fila ? importe(fila.pendiente) : "—"}</td>
            </tr>
          {:else}
            <tr>
              <td colspan="6" class="py-10 text-center text-texto-2">
                No hay bienes de inversión. Pulsa <kbd>Ins</kbd> o «Nuevo bien» para dar de alta el primero.
              </td>
            </tr>
          {/each}
        </tbody>
        {#if libro && libro.filas.length > 0}
          <tfoot>
            <tr>
              <td colspan="2">Libro {ejercicio} · {libro.filas.length} bienes</td>
              <td class="text-right tabular-nums">{importe(libro.sumas.valor_adquisicion)}</td>
              <td></td>
              <td class="text-right tabular-nums">{importe(libro.sumas.amortizacion_ejercicio)}</td>
              <td class="text-right tabular-nums">{importe(libro.sumas.pendiente)}</td>
            </tr>
          </tfoot>
        {/if}
      </table>
    </div>

    <section class="min-h-0 overflow-auto rounded-lg border border-borde bg-superficie" aria-label="Cuadro de amortización" data-tutorial="contabilidad-bienes-cuadro">
      {#if cuadro}
        <header class="border-b border-borde px-4 py-3">
          <h3 class="text-[14px] font-semibold">{cuadro.bien.descripcion}</h3>
          <p class="mt-0.5 text-[12px] text-texto-2">
            {importe(cuadro.bien.valor_adquisicion)} € al {porcentaje(cuadro.porcentaje_anual)} anual · cuota anual
            {importe(cuadro.cuota_anual)} €
            {#if cuadro.bien.proveedor}· {cuadro.bien.proveedor}{/if}
            {#if cuadro.bien.referencia_factura}· fra. {cuadro.bien.referencia_factura}{/if}
          </p>
        </header>
        <table class="tabla-fiscal">
          <thead>
            <tr>
              <th class="w-20">Año</th>
              <th class="w-16 text-right">Días</th>
              <th class="text-right">Cuota</th>
              <th class="text-right">Acumulada</th>
              <th class="text-right">Pendiente</th>
            </tr>
          </thead>
          <tbody>
            {#each cuadro.filas as f (f.ejercicio)}
              <tr aria-selected={f.ejercicio === ejercicio}>
                <td class="tabular-nums">{f.ejercicio}</td>
                <td class="text-right tabular-nums">{f.dias}</td>
                <td class="text-right tabular-nums">{importe(f.cuota)}</td>
                <td class="text-right tabular-nums">{importe(f.acumulada)}</td>
                <td class="text-right tabular-nums">{importe(f.pendiente)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if cuadro.variacion_patrimonial !== null}
          <p class="border-t border-borde px-4 py-2 text-[13px]">
            Variación patrimonial por la baja:
            <span class={["font-semibold tabular-nums", Number(cuadro.variacion_patrimonial) < 0 && "text-peligro"]}>
              {importe(cuadro.variacion_patrimonial)} €
            </span>
            <span class="block text-[11px] text-texto-2">No se contabiliza sola: registra la factura de venta o el gasto.</span>
          </p>
        {/if}
      {:else}
        <p class="px-4 py-10 text-center text-[13px] text-texto-2">Elige un bien para ver su cuadro de amortización.</p>
      {/if}
    </section>
  </div>
</div>

{#if editando !== undefined}
  <EditorBien bien={editando} {ejercicio} onguardado={guardado} oncerrar={() => (editando = undefined)} />
{/if}

{#if aBorrar}
  <Confirmacion
    titulo="¿Borrar este bien de inversión?"
    mensaje="Se borrará «{aBorrar.descripcion}» y su cuadro de amortización. Para registrar una venta o retirada, mejor dale de baja."
    textoConfirmar="Borrar"
    onconfirmar={borrar}
    oncancelar={() => (aBorrar = null)}
  />
{/if}
