<script lang="ts">
  import { onMount } from "svelte";
  import "../utilidades/utilidades.css";
  import * as api from "../api";
  import { avisos } from "../avisos.svelte";
  import { elegirDestinoRemesa } from "../dialogos";
  import { mensajeError } from "../errores";
  import { euros, fecha } from "../formato";
  import type { Cliente, ReciboPendiente, RefPlazo, ResumenRemesa } from "../tipos";
  import BarraAtajos from "../componentes/BarraAtajos.svelte";
  import Campo from "../componentes/Campo.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import TablaRecibos from "./TablaRecibos.svelte";
  import DialogoRemesa from "./DialogoRemesa.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialRecibos } from "./tutorial";

  usarTutorial(tutorialRecibos);

  // Listados → Impresión de recibos: búsquedas sucesivas (por cliente o por vencimiento) llenan
  // «Disponibles»; los marcados pasan a «Seleccionados», que se imprimen o se remesan en SEPA.

  let clientes = $state<Cliente[]>([]);
  let clienteId = $state<number | null>(null);
  let desde = $state<string | null>(null);
  let hasta = $state<string | null>(null);
  let disponibles = $state<ReciboPendiente[]>([]);
  let seleccionados = $state<ReciboPendiente[]>([]);
  let remesas = $state<ResumenRemesa[]>([]);
  let buscando = $state(false);
  let ocupado = $state(false);
  let resultado = $state<{ ok: boolean; texto: string } | null>(null);
  let generando = $state(false);
  let aDeshacer = $state<ResumenRemesa | null>(null);

  const clave = (p: RefPlazo) => `${p.documento_id}-${p.numero}`;
  const elegidos = $derived(new Set(seleccionados.map((r) => clave(r.plazo))));
  const visibles = $derived(disponibles.filter((r) => !elegidos.has(clave(r.plazo))));
  const total = $derived(seleccionados.reduce((suma, r) => suma + Number(r.importe), 0));
  const opcionesCliente = $derived([
    { valor: null as number | null, etiqueta: "(todos los clientes)" },
    ...clientes.map((c) => ({ valor: c.id as number | null, etiqueta: `${c.codigo} · ${c.nombre}` })),
  ]);

  onMount(async () => {
    try {
      clientes = await api.clientes.listar("");
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
    await Promise.all([buscar(), cargarRemesas()]);
  });

  async function buscar() {
    buscando = true;
    try {
      disponibles = await api.remesas.recibosPendientes({ cliente_id: clienteId, desde, hasta });
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    } finally {
      buscando = false;
    }
  }

  async function cargarRemesas() {
    try {
      remesas = await api.remesas.listar();
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
  }

  function anadir(recibos: ReciboPendiente[]) {
    seleccionados = [...seleccionados, ...recibos.filter((r) => !elegidos.has(clave(r.plazo)))].sort((a, b) =>
      a.vencimiento === b.vencimiento ? a.numero.localeCompare(b.numero) : a.vencimiento.localeCompare(b.vencimiento),
    );
  }

  function quitar(recibos: ReciboPendiente[]) {
    const fuera = new Set(recibos.map((r) => clave(r.plazo)));
    seleccionados = seleccionados.filter((r) => !fuera.has(clave(r.plazo)));
  }

  async function imprimir() {
    if (ocupado || seleccionados.length === 0) return;
    ocupado = true;
    try {
      await api.remesas.imprimirRecibos(seleccionados.map((r) => r.plazo), true);
      resultado = { ok: true, texto: `Abiertos ${seleccionados.length} recibos en PDF. Imprimirlos no los marca como cobrados.` };
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    } finally {
      ocupado = false;
    }
  }

  async function generada(texto: string, incluidos: Set<string>) {
    generando = false;
    seleccionados = seleccionados.filter((r) => !incluidos.has(r.numero));
    resultado = { ok: true, texto };
    await Promise.all([buscar(), cargarRemesas()]);
  }

  async function guardarXml(remesa: ResumenRemesa) {
    const ruta = await elegirDestinoRemesa(`${remesa.identificador}.xml`);
    if (!ruta) return;
    try {
      await api.remesas.guardarXml(remesa.id, ruta);
      avisos.avisar(`Remesa guardada en ${ruta}`);
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
  }

  async function deshacer() {
    if (!aDeshacer || ocupado) return;
    ocupado = true;
    try {
      const r = await api.remesas.deshacer(aDeshacer.id);
      resultado = { ok: true, texto: `Deshecha la remesa ${r.identificador}: sus ${r.recibos} recibos vuelven a estar pendientes.` };
      aDeshacer = null;
      await Promise.all([buscar(), cargarRemesas()]);
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
      aDeshacer = null;
    } finally {
      ocupado = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (generando || aDeshacer || e.defaultPrevented) return;
    if (e.key === "F5") {
      e.preventDefault();
      buscar();
    } else if (e.ctrlKey && e.key.toLowerCase() === "p") {
      e.preventDefault();
      imprimir();
    } else if (e.ctrlKey && e.key.toLowerCase() === "r") {
      e.preventDefault();
      if (seleccionados.length > 0) generando = true;
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col">
  <header class="flex items-end gap-4 px-6 pt-5">
    <div>
      <h1 class="text-xl font-semibold tracking-tight">Recibos y remesas</h1>
      <p class="mt-0.5 text-[13px] text-texto-2">Plazos pendientes de facturas y de albaranes sin facturar. Busca, añade los recibos y imprímelos o genera la remesa SEPA.</p>
    </div>
  </header>

  <div class="min-h-0 flex-1 overflow-y-auto px-6 py-4">
    <div class="flex flex-col gap-4">
      <section class="u-tarjeta">
        <form class="grid grid-cols-12 items-end gap-3" onsubmit={(e) => { e.preventDefault(); buscar(); }}>
          <Campo id="recibos-cliente" etiqueta="Cliente" clase="col-span-5">
            <Selector id="recibos-cliente" opciones={opcionesCliente} bind:valor={clienteId} />
          </Campo>
          <Campo id="recibos-desde" etiqueta="Vencen desde" clase="col-span-2">
            <CampoFecha id="recibos-desde" bind:valor={desde} />
          </Campo>
          <Campo id="recibos-hasta" etiqueta="Hasta" clase="col-span-2">
            <CampoFecha id="recibos-hasta" bind:valor={hasta} />
          </Campo>
          <div class="col-span-3 flex justify-end gap-2">
            <button type="button" class="boton boton-secundario" onclick={() => { clienteId = null; desde = null; hasta = null; buscar(); }} data-tutorial="recibos-todos">Todos</button>
            <button type="submit" class="boton boton-primario" disabled={buscando} data-tutorial="recibos-buscar"><Icono nombre="buscar" /> Buscar <kbd>F5</kbd></button>
          </div>
        </form>
      </section>

      {#if resultado}
        <p role="status" class={["u-resultado", resultado.ok ? "u-ok" : "u-error"]}>
          <Icono nombre={resultado.ok ? "hecho" : "alerta"} clase={["mt-px", resultado.ok && "text-estado-cobrada"].filter(Boolean).join(" ")} />
          <span class="seleccionable min-w-0 whitespace-pre-line">{resultado.texto}</span>
        </p>
      {/if}

      <div class="grid grid-cols-2 gap-4">
        <div class="min-w-0" data-tutorial="recibos-disponibles">
          <TablaRecibos
            id="disponibles"
            titulo="Disponibles"
            vacio={buscando ? "Buscando…" : "No hay recibos pendientes con estos criterios."}
            recibos={visibles}
            accion="Añadir"
            iconoAccion="derecha"
            tecla="Intro"
            onaccion={anadir}
          />
        </div>
        <div class="min-w-0" data-tutorial="recibos-seleccionados">
          <TablaRecibos
            id="seleccionados"
            titulo="Seleccionados"
            vacio="Añade recibos desde la lista de disponibles."
            recibos={seleccionados}
            accion="Quitar"
            iconoAccion="izquierda"
            tecla="Supr"
            onaccion={quitar}
          />
        </div>
      </div>

      <section class="u-tarjeta flex items-center gap-3" data-tutorial="recibos-resumen">
        <div class="text-[13px]">
          <span class="font-semibold tabular-nums">{seleccionados.length}</span> recibos seleccionados ·
          <span class="font-semibold tabular-nums">{euros(total)}</span>
          {#if seleccionados.some((r) => !r.domiciliable)}
            <span class="ml-2 text-texto-2">({seleccionados.filter((r) => !r.domiciliable).length} sin IBAN o mandato)</span>
          {/if}
        </div>
        <div class="ml-auto flex gap-2">
          <button type="button" class="boton boton-secundario" disabled={ocupado || seleccionados.length === 0} onclick={imprimir} data-tutorial="recibos-imprimir">
            <Icono nombre="facturas" /> Imprimir recibos <kbd>Ctrl+P</kbd>
          </button>
          <button type="button" class="boton boton-primario" disabled={ocupado || seleccionados.length === 0} onclick={() => (generando = true)} data-tutorial="recibos-remesa">
            <Icono nombre="bancos" /> Generar remesa SEPA… <kbd>Ctrl+R</kbd>
          </button>
        </div>
      </section>

      <section class="u-tarjeta p-0!" data-tutorial="recibos-remesas">
        <header class="px-4 py-3">
          <h2 class="u-titulo">Remesas generadas</h2>
          <p class="text-[12px] text-texto-2">Ficheros de adeudos directos SEPA CORE (pain.008). Deshacer devuelve sus recibos a pendientes.</p>
        </header>
        <div class="border-t border-borde">
          <table class="u-listado" aria-label="Remesas generadas">
            <colgroup><col class="w-28" /><col /><col class="w-24" /><col class="w-32" /><col class="w-28" /><col class="w-72" /></colgroup>
            <thead>
              <tr><th>Fecha</th><th>Identificador</th><th class="text-right!">Recibos</th><th class="text-right!">Total</th><th>Estado</th><th></th></tr>
            </thead>
            <tbody>
              {#each remesas as r (r.id)}
                <tr>
                  <td class="tabular-nums">{fecha(r.fecha)}</td>
                  <td class="seleccionable font-mono text-[12px]">{r.identificador}</td>
                  <td class="text-right tabular-nums">{r.recibos}</td>
                  <td class="text-right tabular-nums">{euros(r.total)}</td>
                  <td>
                    {#if r.deshecha}
                      <span class="text-texto-2">Deshecha</span>
                    {:else}
                      <span class="text-estado-cobrada">Cobrada</span>
                    {/if}
                  </td>
                  <td>
                    <div class="flex justify-end gap-1.5">
                    <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" onclick={() => guardarXml(r)}>
                      <Icono nombre="guardar" tamano={14} /> Guardar XML…
                    </button>
                    <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" disabled={r.deshecha || ocupado} onclick={() => (aDeshacer = r)}>
                      <Icono nombre="restaurar" tamano={14} /> Deshacer
                    </button>
                    </div>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
          {#if remesas.length === 0}
            <p class="px-4 py-6 text-center text-[13px] text-texto-2">Todavía no se ha generado ninguna remesa.</p>
          {/if}
        </div>
      </section>
    </div>
  </div>
</div>

<BarraAtajos
  atajos={[
    { teclas: ["F5"], accion: "Buscar" },
    { teclas: ["Espacio"], accion: "Marcar" },
    { teclas: ["Intro"], accion: "Añadir" },
    { teclas: ["Supr"], accion: "Quitar" },
    { teclas: ["Ctrl+P"], accion: "Imprimir recibos" },
    { teclas: ["Ctrl+R"], accion: "Remesa SEPA" },
  ]}
/>

{#if generando}
  <DialogoRemesa recibos={seleccionados} ongenerada={generada} oncerrar={() => (generando = false)} />
{/if}

{#if aDeshacer}
  <Confirmacion
    titulo="Deshacer la remesa"
    mensaje={`Los ${aDeshacer.recibos} recibos de la remesa ${aDeshacer.identificador} (${euros(aDeshacer.total)}) volverán a quedar pendientes de cobro. Hazlo solo si el banco no la ha cargado.`}
    textoConfirmar="Deshacer remesa"
    {ocupado}
    onconfirmar={deshacer}
    oncancelar={() => (aDeshacer = null)}
  />
{/if}
