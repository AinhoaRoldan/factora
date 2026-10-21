<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { avisos } from "../avisos.svelte";
  import { mensajeError } from "../errores";
  import { esCero, esNegativo, formatearFecha, formatearImporte, formatearNumero, formatearPorcentaje, hoyIso, restarImportes, sumarImportes } from "../numeros";
  import { navegacion } from "../navegacion.svelte";
  import { sesion } from "../sesion.svelte";
  import { datosDocumentoVacios, lineaVacia, type Configuracion, type Documento, type Linea, type ResumenDocumento, type Totales } from "../tipos";
  import BarraAtajos from "../componentes/BarraAtajos.svelte";
  import CampoNumero from "../componentes/CampoNumero.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";
  import DialogoFacturar from "./DialogoFacturar.svelte";
  import SalidaDocumento from "../salida/SalidaDocumento.svelte";
  import { MEDIOS_MOSTRADOR, numeroVisible } from "./configuracion";
  import { avisosExistencias, datosDeArticulo, resumirLinea } from "./lineaArticulo";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialMostrador } from "./tutorial";

  // Ventas en mostrador como un TPV: líneas rápidas (precios con IVA incluido), total en grande,
  // cobro al contado con cálculo del cambio y los tiques del día. Cada venta es un tique emitido.

  usarTutorial(tutorialMostrador);

  let lineas = $state<Linea[]>([]);
  let nueva = $state<Linea>(lineaVacia("21"));
  let lineaActiva = $state<number | null>(null);
  let totales = $state<Totales | null>(null);
  let medio = $state("Efectivo");
  let entregado = $state("");
  let cobrando = $state(false);
  let error = $state<string | null>(null);
  let tiquesHoy = $state<ResumenDocumento[]>([]);
  let facturando = $state(false);
  let entradaDescripcion: HTMLInputElement;
  let salidaAbierta = $state(false);
  let configuracion = $state<Configuracion | null>(null);
  let existencias = $state(new Map<number, string>());
  const faltan = $derived(configuracion?.aviso_existencias ? avisosExistencias(lineas, existencias) : []);
  /** Último tique cobrado hoy: el que se imprime o envía desde la cabecera. */
  const ultimoTique = $derived(tiquesHoy.reduce<ResumenDocumento | null>((a, t) => (a === null || t.id > a.id ? t : a), null));

  const total = $derived(totales?.total ?? "0");
  const cambio = $derived(entregado && !esCero(entregado) ? restarImportes(entregado, total) : null);
  const totalDia = $derived(sumarImportes(tiquesHoy.filter((t) => t.estado !== "anulado").map((t) => t.total)));
  const opcionesIva = $derived(sesion.tiposIva.map((t) => ({ valor: t, etiqueta: formatearPorcentaje(t) })));

  // Configuración → «Ajustar el IVA de los tiques»: sin ajuste, cuota = base × tipo.
  const ajustarIva = $derived(configuracion?.ajustar_iva_tiques ?? true);

  onMount(() => {
    nueva = lineaVacia(sesion.tiposIva[0] ?? "21");
    api.configuracion.obtener().then((c) => (configuracion = c)).catch(() => {});
    cargarTiques();
    document.getElementById("tpv-codigo")?.focus();
  });

  async function cargarTiques() {
    try {
      tiquesHoy = await api.documentos.listar({ tipo: "tique", desde: hoyIso(), hasta: hoyIso() });
    } catch {
      tiquesHoy = [];
    }
  }

  // Total en vivo con IVA incluido (calculado en el backend).
  let peticion = 0;
  $effect(() => {
    const instantanea = $state.snapshot(lineas);
    const condiciones = { descuento_general: "0", iva_incluido: true, recargo_equivalencia: false, retencion: "0", exento: false, cuota_sobre_base: !ajustarIva };
    const numero = ++peticion;
    api.documentos
      .calcularTotales(instantanea, condiciones)
      .then((t) => {
        if (numero === peticion) totales = t;
      })
      .catch(() => {});
  });

  /**
   * Busca el artículo del código tecleado o leído con el lector y rellena la fila con su
   * descripción y su precio de la tarifa 1 (con IVA incluido). Devuelve si lo ha encontrado.
   */
  async function buscarArticulo(): Promise<boolean> {
    const codigo = nueva.codigo.trim();
    if (!codigo) return false;
    try {
      const lectura = await api.variantes.leerCodigo(codigo);
      if (!lectura) return false;
      const [propuesta, articulo] = await Promise.all([api.documentos.propuestaLinea(lectura.articulo_id, 1, true), api.articulos.obtener(lectura.articulo_id)]);
      if (nueva.codigo.trim() !== codigo) return false;
      existencias = new Map(existencias).set(articulo.id, articulo.existencias);
      Object.assign(nueva, datosDeArticulo(nueva, lectura, propuesta, articulo, { venta: true, descuentoCliente: "0", descuentoEnLineas: false }));
      return true;
    } catch {
      return false;
    }
  }

  function anadirLinea() {
    if (!nueva.descripcion.trim() && !nueva.codigo.trim()) {
      entradaDescripcion.focus();
      return;
    }
    lineas.push({ ...nueva });
    lineaActiva = (configuracion?.resumir_articulos ? resumirLinea(lineas, lineas.length - 1) : null) ?? lineas.length - 1;
    const iva = nueva.iva;
    nueva = { ...lineaVacia(iva) };
    error = null;
    tick().then(() => {
      document.getElementById(`tpv-linea-${lineas.length - 1}`)?.scrollIntoView({ block: "nearest" });
      document.getElementById("tpv-codigo")?.focus();
    });
  }

  function quitarLinea(i: number | null = lineaActiva ?? lineas.length - 1) {
    if (i === null || i < 0 || i >= lineas.length) return;
    lineas.splice(i, 1);
    lineaActiva = lineas.length ? Math.min(i, lineas.length - 1) : null;
  }

  function nuevaVenta() {
    lineas = [];
    entregado = "";
    lineaActiva = null;
    error = null;
    nueva = lineaVacia(nueva.iva);
    document.getElementById("tpv-codigo")?.focus();
  }

  async function cobrar() {
    if (cobrando) return;
    if (lineas.length === 0) {
      error = "Añade alguna línea a la venta.";
      return;
    }
    if (cambio !== null && esNegativo(cambio)) {
      error = "El importe entregado no cubre el total.";
      return;
    }
    cobrando = true;
    error = null;
    try {
      const datos = datosDocumentoVacios("tique", hoyIso());
      datos.lineas = $state.snapshot(lineas);
      datos.condiciones.iva_incluido = true;
      datos.forma_pago = MEDIOS_MOSTRADOR.find((m) => m.nombre === medio) ?? null;
      const tique: Documento = await api.documentos.crear(datos, true);
      avisos.avisar(
        `Tique ${numeroVisible(tique.serie, tique.ejercicio, tique.numero)} cobrado: ${formatearImporte(tique.totales.total)}${cambio ? ` · cambio ${formatearImporte(cambio)}` : ""}`,
        5000,
      );
      nuevaVenta();
      await cargarTiques();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cobrando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (facturando || salidaAbierta) return;
    if (e.key === "F12") {
      e.preventDefault();
      cobrar();
    } else if (e.key === "F9") {
      e.preventDefault();
      facturando = true;
    } else if (e.key === "Delete" && e.ctrlKey) {
      e.preventDefault();
      quitarLinea();
    } else if (e.key === "F2") {
      e.preventDefault();
      document.getElementById("tpv-entregado")?.focus();
    }
  }

  async function alPulsarEntrada(e: KeyboardEvent) {
    if (e.key !== "Enter" || e.ctrlKey || (e.target as HTMLElement).getAttribute("aria-expanded") === "true") return;
    e.preventDefault();
    // Intro en el código (o el lector, que acaba en Intro): si es un artículo, se añade sin más.
    if ((e.target as HTMLElement).id === "tpv-codigo" && nueva.articulo_id === null && nueva.codigo.trim()) {
      if (await buscarArticulo()) anadirLinea();
      else {
        error = `No hay ningún artículo con el código «${nueva.codigo.trim()}»: escribe la descripción y el precio.`;
        entradaDescripcion.focus();
      }
      return;
    }
    anadirLinea();
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 gap-4 px-6 pt-5 pb-4">
  <section class="flex min-w-0 flex-1 flex-col gap-3" aria-label="Venta en curso">
    <header class="flex items-center gap-3">
      <h1 class="text-xl font-semibold tracking-tight">Mostrador</h1>
      <div class="ml-auto flex items-center gap-2">
        <div data-tutorial="mostrador-imprimir">
          <SalidaDocumento
            id={ultimoTique?.id ?? null}
            descripcion="el tique {ultimoTique?.numero_visible ?? ''}"
            fiscal
            desactivado={facturando}
            idBase="tpv-salida"
            etiqueta="Imprimir último"
            bind:abierto={salidaAbierta}
          />
        </div>
        <button type="button" class="boton boton-secundario" onclick={() => navegacion.ir("tiques")} data-tutorial="mostrador-ver-tiques">
          <Icono nombre="lista" /> Tiques
        </button>
        <button type="button" class="boton boton-secundario" onclick={() => (facturando = true)} data-tutorial="mostrador-facturar">
          <Icono nombre="convertir" /> Facturar tiques <kbd>F9</kbd>
        </button>
      </div>
    </header>

    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="grid grid-cols-12 items-end gap-2 rounded-lg border border-borde bg-superficie p-3" onkeydown={alPulsarEntrada} data-tutorial="mostrador-entrada">
      <label class="col-span-2 flex flex-col gap-1 text-[12px] font-medium text-texto-2" data-campo="tpv-codigo">
        Código
        <input
          id="tpv-codigo"
          class="entrada"
          autocomplete="off"
          bind:value={nueva.codigo}
          oninput={() => (nueva.articulo_id = null)}
          onchange={() => nueva.articulo_id === null && buscarArticulo()}
        />
      </label>
      <label class="col-span-3 flex flex-col gap-1 text-[12px] font-medium text-texto-2" data-campo="tpv-descripcion">
        Descripción
        <input bind:this={entradaDescripcion} id="tpv-descripcion" class="entrada" autocomplete="off" bind:value={nueva.descripcion} />
      </label>
      <label class="col-span-2 flex flex-col gap-1 text-[12px] font-medium text-texto-2" data-campo="tpv-cantidad">
        Cantidad
        <CampoNumero id="tpv-cantidad" bind:valor={nueva.cantidad} />
      </label>
      <label class="col-span-2 flex flex-col gap-1 text-[12px] font-medium text-texto-2" data-campo="tpv-precio">
        Precio (IVA incl.)
        <CampoNumero id="tpv-precio" decimales={2} bind:valor={nueva.precio} />
      </label>
      <div class="col-span-2 flex flex-col gap-1 text-[12px] font-medium text-texto-2" data-campo="tpv-iva">
        <span id="tpv-iva-etiqueta">IVA</span>
        <Selector id="tpv-iva" opciones={opcionesIva} bind:valor={nueva.iva} describedby="tpv-iva-etiqueta" />
      </div>
      <button type="button" class="boton boton-primario col-span-1 justify-center" aria-label="Añadir línea (Intro)" title="Añadir línea (Intro)" onclick={anadirLinea} data-tutorial="mostrador-anadir">
        <Icono nombre="mas" />
      </button>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto rounded-lg border border-borde bg-superficie" data-tutorial="mostrador-lineas">
      {#if lineas.length === 0}
        <div class="flex h-full flex-col items-center justify-center p-8 text-center text-texto-2">
          <Icono nombre="mostrador" tamano={28} />
          <p class="mt-2 font-medium text-texto">Venta vacía</p>
          <p class="mt-1 text-[13px]">Escribe el código del artículo (o pásale el lector) y pulsa Intro. Si no es de ningún artículo, escribe la descripción y el precio.</p>
        </div>
      {:else}
        <ul class="divide-y divide-borde/70" aria-label="Líneas de la venta">
          {#each lineas as linea, i (linea)}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
            <li
              id="tpv-linea-{i}"
              class={["flex items-center gap-4 px-4 py-2.5 text-[15px]", i === lineaActiva && "bg-acento-suave"]}
              onclick={() => (lineaActiva = i)}
            >
              <span class="w-16 shrink-0 text-right tabular-nums text-texto-2">{formatearNumero(linea.cantidad)} ×</span>
              <span class="min-w-0 flex-1 truncate">
                {linea.descripcion || linea.codigo}
                {#if linea.codigo && linea.descripcion}<span class="ml-1 text-[12px] text-texto-2">{linea.codigo}</span>{/if}
              </span>
              <span class="w-24 shrink-0 text-right tabular-nums text-texto-2">{formatearImporte(linea.precio)}</span>
              <span class="w-28 shrink-0 text-right font-semibold tabular-nums">{formatearImporte(totales?.importes_linea[i] ?? "0")}</span>
              <button
                type="button"
                class="grid size-7 place-items-center rounded text-texto-2 hover:bg-peligro-suave hover:text-peligro"
                aria-label="Quitar {linea.descripcion}"
                title="Quitar (Ctrl+Supr)"
                onclick={(e) => {
                  e.stopPropagation();
                  quitarLinea(i);
                }}
              >
                <Icono nombre="cerrar" tamano={14} />
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </section>

  <aside class="flex w-96 shrink-0 flex-col gap-3" aria-label="Cobro">
    <div class="rounded-lg border border-borde bg-superficie p-5">
      <div data-tutorial="mostrador-total">
        <p class="text-[12px] font-semibold tracking-wide text-texto-2 uppercase">Total</p>
        <p class="mt-1 text-right text-5xl font-semibold tracking-tight tabular-nums" aria-live="polite">{formatearImporte(total)}</p>
        {#if totales && totales.grupos.length > 0}
          <p class="mt-2 text-right text-[12px] text-texto-2">
            {#each totales.grupos as g, i (g.iva)}{i > 0 ? " · " : ""}Base {formatearPorcentaje(g.iva)} {formatearImporte(g.base)} + IVA {formatearImporte(g.cuota_iva)}{/each}
          </p>
        {/if}
      </div>
      <div class="mt-4 flex flex-col gap-3 border-t border-borde pt-4">
        <div data-tutorial="mostrador-medio">
          <Segmentado etiqueta="Medio de pago" opciones={MEDIOS_MOSTRADOR.slice(0, 3).map((m) => ({ valor: m.nombre, etiqueta: m.nombre }))} bind:valor={medio} />
        </div>
        {#if medio === "Efectivo"}
          <div class="grid grid-cols-2 items-end gap-3">
            <label class="flex flex-col gap-1 text-[12px] font-medium text-texto-2" data-campo="tpv-entregado">
              <span>Entregado <kbd>F2</kbd></span>
              <CampoNumero id="tpv-entregado" decimales={2} sufijo="€" vacio bind:valor={entregado} clase="h-10 text-lg" />
            </label>
            <div class="text-right" data-tutorial="mostrador-cambio">
              <p class="text-[12px] font-medium text-texto-2">Cambio</p>
              <p class={["text-2xl font-semibold tabular-nums", cambio && esNegativo(cambio) ? "text-peligro" : "text-estado-cobrada"]}>
                {cambio ? formatearImporte(cambio) : "—"}
              </p>
            </div>
          </div>
        {/if}
        {#if error}
          <p role="alert" class="flex items-start gap-1.5 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px" />{error}</p>
        {/if}
        {#if faltan.length}
          <p role="status" class="flex items-start gap-1.5 text-[13px] text-estado-pendiente" data-tutorial="mostrador-aviso-existencias">
            <Icono nombre="alerta" clase="mt-px" />
            No hay existencias suficientes: {faltan.map((a) => `${a.codigo} (vendes ${formatearNumero(a.pedidas)}, hay ${formatearNumero(a.disponibles)})`).join(", ")}.
          </p>
        {/if}
        <button type="button" class="boton boton-primario h-12 justify-center text-[15px]" disabled={cobrando || lineas.length === 0} onclick={cobrar} data-tutorial="mostrador-cobrar">
          <Icono nombre="cobrar" tamano={18} /> {cobrando ? "Cobrando…" : "Cobrar"} <kbd>F12</kbd>
        </button>
        <button type="button" class="boton boton-secundario justify-center" disabled={lineas.length === 0} onclick={nuevaVenta} data-tutorial="mostrador-vaciar">
          Vaciar la venta
        </button>
      </div>
    </div>

    <div class="flex min-h-0 flex-1 flex-col rounded-lg border border-borde bg-superficie" data-tutorial="mostrador-tiques-hoy">
      <div class="flex items-center justify-between border-b border-borde px-4 py-2.5">
        <h2 class="text-[12px] font-semibold tracking-wide text-texto-2 uppercase">Tiques de hoy</h2>
        <span class="text-[13px] font-semibold tabular-nums">{formatearImporte(totalDia)}</span>
      </div>
      <ul class="min-h-0 flex-1 divide-y divide-borde/60 overflow-y-auto text-[13px]">
        {#each tiquesHoy as t (t.id)}
          <li class="flex items-center gap-3 px-4 py-1.5">
            <span class="font-medium tabular-nums">{t.numero_visible}</span>
            <span class="text-texto-2">{formatearFecha(t.fecha)}</span>
            {#if t.convertido}<span class="text-[11px] text-texto-2">facturado</span>{/if}
            <span class="ml-auto tabular-nums">{formatearImporte(t.total)}</span>
          </li>
        {:else}
          <li class="px-4 py-6 text-center text-texto-2">Ningún tique hoy.</li>
        {/each}
      </ul>
    </div>
  </aside>
</div>

<BarraAtajos
  atajos={[
    { teclas: ["Intro"], accion: "Añadir línea" },
    { teclas: ["Ctrl+Supr"], accion: "Quitar línea" },
    { teclas: ["F2"], accion: "Entregado" },
    { teclas: ["F12"], accion: "Cobrar" },
    { teclas: ["F9"], accion: "Facturar tiques" },
    { teclas: ["Ctrl+P"], accion: "Imprimir el último tique" },
  ]}
/>

{#if facturando}
  <DialogoFacturar
    tipo="tique"
    oncerrar={() => (facturando = false)}
    onhecho={(generados) => {
      facturando = false;
      const f = generados[0];
      if (f) avisos.avisar(`Generada la factura ${numeroVisible(f.serie, f.ejercicio, f.numero)} a ${f.tercero.nombre}`);
      cargarTiques();
    }}
  />
{/if}
