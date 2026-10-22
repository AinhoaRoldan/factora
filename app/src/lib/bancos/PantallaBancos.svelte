<script lang="ts">
  import { formatearFecha, formatearImporte, formatearNumero, hoyIso } from "../numeros";
  import { onMount, tick } from "svelte";
  import { fly } from "svelte/transition";
  import * as api from "../api";
  import { esEditable } from "../acciones";
  import { mensajeError } from "../errores";
    import type { Apunte, CuentaConSaldo, Extracto, LineaExtracto } from "../tipos";
  import BarraAtajos, { type Atajo } from "../componentes/BarraAtajos.svelte";
  import Campo from "../componentes/Campo.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import EditorApunte from "./EditorApunte.svelte";
  import EditorCuenta from "./EditorCuenta.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialBancos } from "./tutorial";

  usarTutorial(tutorialBancos);

  let cuentas = $state<CuentaConSaldo[]>([]);
  let cuentaId = $state<number | null>(null);
  let extracto = $state<Extracto | null>(null);
  let desde = $state<string | null>(null);
  let hasta = $state<string | null>(null);
  let seleccionado = $state<number | null>(null);
  let cargando = $state(true);
  let errorLista = $state<string | null>(null);
  let aviso = $state<string | null>(null);
  /** Buscadores: de la lista de cuentas y del extracto de la cuenta elegida (los resuelve el backend). */
  let textoCuentas = $state("");
  let idsCuentas = $state<Set<number> | null>(null);
  let textoExtracto = $state("");
  let temporizadorCuentas: ReturnType<typeof setTimeout> | undefined;
  let temporizadorExtracto: ReturnType<typeof setTimeout> | undefined;

  /** `undefined` = cerrado; `null` = alta. */
  let editandoCuenta = $state<CuentaConSaldo | null | undefined>(undefined);
  let editandoApunte = $state<Apunte | null | undefined>(undefined);
  let aBorrar = $state<{ tipo: "apunte"; apunte: Apunte } | { tipo: "cuenta"; cuenta: CuentaConSaldo } | null>(null);
  let errorBorrado = $state<string | null>(null);
  let borrando = $state(false);
  let saldoAbierto = $state(false);
  let fechaSaldo = $state<string | null>(hoyIso());
  let saldoCalculado = $state<string | null>(null);
  let errorSaldo = $state<string | null>(null);

  let tabla = $state<HTMLTableElement>();
  let temporizadorAviso: ReturnType<typeof setTimeout> | undefined;

  const cuenta = $derived(cuentas.find((c) => c.id === cuentaId) ?? null);
  /** Cuentas que se ven: todas, o las que cumplen la búsqueda. */
  const cuentasVisibles = $derived(idsCuentas ? cuentas.filter((c) => idsCuentas!.has(c.id)) : cuentas);
  const lineas = $derived(extracto?.lineas ?? []);
  const indice = $derived(lineas.findIndex((l) => l.id === seleccionado));
  const actual = $derived<LineaExtracto | null>(indice >= 0 ? lineas[indice] : null);
  const modal = $derived(editandoCuenta !== undefined || editandoApunte !== undefined || aBorrar !== null || saldoAbierto);

  const atajos: Atajo[] = [
    { teclas: ["Ins"], accion: "Nuevo apunte" },
    { teclas: ["Intro"], accion: "Editar" },
    { teclas: ["Supr"], accion: "Borrar" },
    { teclas: ["↑", "↓"], accion: "Moverse" },
    { teclas: ["Ctrl+↑", "Ctrl+↓"], accion: "Cambiar de cuenta" },
    { teclas: ["F5"], accion: "Saldo a una fecha" },
    { teclas: ["F9"], accion: "Calculadora" },
  ];

  onMount(() => {
    cargarCuentas();
  });

  async function cargarCuentas(elegir: number | null = cuentaId) {
    try {
      cuentas = await api.bancos.listarCuentas();
      idsCuentas = textoCuentas.trim() ? new Set((await api.bancos.listarCuentas(textoCuentas)).map((c) => c.id)) : null;
      errorLista = null;
      cuentaId = cuentas.some((c) => c.id === elegir) ? elegir : (cuentas[0]?.id ?? null);
      await cargarExtracto();
    } catch (e) {
      errorLista = mensajeError(e);
    } finally {
      cargando = false;
    }
  }

  async function cargarExtracto(elegir: number | null = seleccionado) {
    if (cuentaId === null) {
      extracto = null;
      return;
    }
    try {
      extracto = await api.bancos.extracto(cuentaId, desde, hasta, textoExtracto.trim() || null);
      errorLista = null;
      const ids = extracto.lineas.map((l) => l.id);
      seleccionado = elegir !== null && ids.includes(elegir) ? elegir : (ids[ids.length - 1] ?? null);
      await tick();
      if (seleccionado !== null) document.getElementById(`apunte-fila-${seleccionado}`)?.scrollIntoView({ block: "nearest" });
    } catch (e) {
      errorLista = mensajeError(e);
    }
  }

  /** Tras teclear en un buscador, espera un instante antes de consultar (cada buscador, el suyo). */
  function buscarCuentasPronto() {
    clearTimeout(temporizadorCuentas);
    temporizadorCuentas = setTimeout(buscarCuentas, 250);
  }

  function buscarApuntesPronto() {
    clearTimeout(temporizadorExtracto);
    temporizadorExtracto = setTimeout(() => cargarExtracto(), 250);
  }

  async function buscarCuentas() {
    try {
      idsCuentas = textoCuentas.trim() ? new Set((await api.bancos.listarCuentas(textoCuentas)).map((c) => c.id)) : null;
      errorLista = null;
    } catch (e) {
      errorLista = mensajeError(e);
    }
  }

  async function cambiarCuenta(id: number) {
    cuentaId = id;
    seleccionado = null;
    await cargarExtracto(null);
  }

  function avisar(texto: string) {
    aviso = texto;
    clearTimeout(temporizadorAviso);
    temporizadorAviso = setTimeout(() => (aviso = null), 2500);
  }

  async function cuentaGuardada(c: { id: number; nombre: string }) {
    const alta = editandoCuenta === null;
    editandoCuenta = undefined;
    avisar(`${alta ? "Creada" : "Guardada"} la cuenta ${c.nombre}`);
    await cargarCuentas(c.id);
  }

  async function apunteGuardado(a: Apunte) {
    const alta = editandoApunte === null;
    editandoApunte = undefined;
    avisar(`${alta ? "Apunte añadido" : "Apunte guardado"}: ${a.concepto} ${formatearImporte(a.importe)}`);
    await cargarCuentas();
    await cargarExtracto(a.id);
    tabla?.focus();
  }

  async function borrar() {
    if (!aBorrar || borrando) return;
    borrando = true;
    try {
      if (aBorrar.tipo === "apunte") {
        await api.bancos.borrarApunte(aBorrar.apunte.id);
        avisar(`Borrado el apunte ${aBorrar.apunte.concepto}`);
      } else {
        await api.bancos.borrarCuenta(aBorrar.cuenta.id);
        avisar(`Borrada la cuenta ${aBorrar.cuenta.nombre}`);
      }
      aBorrar = null;
      await cargarCuentas();
      tabla?.focus();
    } catch (e) {
      errorBorrado = mensajeError(e);
    } finally {
      borrando = false;
    }
  }

  async function calcularSaldo() {
    if (cuentaId === null) return;
    try {
      saldoCalculado = (await api.bancos.saldo(cuentaId, fechaSaldo)).saldo;
      errorSaldo = null;
    } catch (e) {
      errorSaldo = mensajeError(e);
    }
  }

  function abrirSaldo() {
    if (!cuenta) return;
    saldoCalculado = null;
    errorSaldo = null;
    saldoAbierto = true;
    calcularSaldo();
  }

  function seleccionar(posicion: number) {
    if (!lineas.length) return;
    seleccionado = lineas[Math.max(0, Math.min(lineas.length - 1, posicion))].id;
    tick().then(() => document.getElementById(`apunte-fila-${seleccionado}`)?.scrollIntoView({ block: "nearest" }));
  }

  function teclado(e: KeyboardEvent) {
    if (modal || e.defaultPrevented) return;
    if (e.key === "F5") {
      e.preventDefault();
      abrirSaldo();
      return;
    }
    if (e.ctrlKey && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      e.preventDefault();
      const i = cuentasVisibles.findIndex((c) => c.id === cuentaId) + (e.key === "ArrowUp" ? -1 : 1);
      if (cuentasVisibles[i]) cambiarCuenta(cuentasVisibles[i].id);
      return;
    }
    if (e.ctrlKey || e.altKey || e.metaKey || esEditable(e.target)) return;
    if (e.target instanceof HTMLElement && e.target.closest("button, a, [role=grid][aria-label=Calendario]")) return;
    switch (e.key) {
      case "Insert":
        if (cuenta) editandoApunte = null;
        break;
      case "Enter":
        if (actual) editandoApunte = actual;
        break;
      case "Delete":
        if (actual) {
          errorBorrado = null;
          aBorrar = { tipo: "apunte", apunte: actual };
        }
        break;
      case "ArrowDown":
        seleccionar(indice + 1);
        break;
      case "ArrowUp":
        seleccionar(indice - 1);
        break;
      case "Home":
        seleccionar(0);
        break;
      case "End":
        seleccionar(lineas.length - 1);
        break;
      default:
        return;
    }
    e.preventDefault();
  }

  function ibanAgrupado(iban: string): string {
    return iban.replace(/(.{4})(?=.)/g, "$1 ");
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1">
  <aside class="flex w-72 shrink-0 flex-col border-r border-borde bg-superficie" aria-label="Cuentas bancarias" data-tutorial="bancos-cuentas">
    <div class="flex h-14 items-center gap-2 px-4">
      <h1 class="text-[15px] font-semibold">Bancos</h1>
      <button type="button" class="boton boton-secundario ml-auto h-7 px-2 text-[12px]" onclick={() => (editandoCuenta = null)} data-tutorial="bancos-nueva-cuenta">
        <Icono nombre="mas" tamano={14} /> Cuenta
      </button>
    </div>
      <div class="relative mx-2 mb-2" data-tutorial="bancos-buscar-cuentas">
        <label for="bancos-buscar-cuentas" class="sr-only">Buscar una cuenta</label>
        <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-texto-2" />
        <input
          id="bancos-buscar-cuentas"
          bind:value={textoCuentas}
          oninput={buscarCuentasPronto}
          type="search"
          autocomplete="off"
          spellcheck="false"
          placeholder="Buscar cuenta o IBAN"
          class="entrada pl-8"
        />
      </div>
    <ul class="flex-1 overflow-y-auto px-2 pb-2">
      {#each cuentasVisibles as c (c.id)}
        <li>
          <button
            type="button"
            aria-current={c.id === cuentaId ? "true" : undefined}
            onclick={() => cambiarCuenta(c.id)}
            ondblclick={() => (editandoCuenta = c)}
            class={[
              "mb-0.5 flex w-full flex-col gap-0.5 rounded-md px-3 py-2 text-left",
              c.id === cuentaId ? "bg-acento-suave" : "hover:bg-fondo",
              !c.activa && "opacity-60",
            ]}
          >
            <span class="flex w-full items-center gap-2">
              <span class="truncate text-[13px] font-medium">{c.nombre}</span>
              {#if !c.activa}<span class="text-[10px] tracking-wide text-texto-2 uppercase">Inactiva</span>{/if}
              <span class={["ml-auto text-[13px] font-semibold tabular-nums", c.saldo.startsWith("-") && "text-peligro"]}>
                {formatearNumero(c.saldo, 2)}
              </span>
            </span>
            <span class="truncate text-[11px] text-texto-2 tabular-nums">
              {c.iban ? ibanAgrupado(c.iban) : "Sin IBAN"} · {c.apuntes} {c.apuntes === 1 ? "apunte" : "apuntes"}
            </span>
          </button>
        </li>
      {/each}
      {#if cuentasVisibles.length === 0 && textoCuentas.trim()}
        <li class="px-3 py-4 text-center text-[12px] text-texto-2">Ninguna cuenta coincide</li>
      {/if}
    </ul>
  </aside>

  <section class="flex min-w-0 flex-1 flex-col gap-3 px-6 pt-5 pb-4">
    {#if errorLista}
      <div role="alert" class="flex items-center gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" />
        {errorLista}
      </div>
    {/if}

    {#if cuenta && extracto}
      <header class="flex items-start gap-4" data-tutorial="bancos-cabecera">
        <div class="min-w-0">
          <h2 class="truncate text-xl font-semibold tracking-tight">{cuenta.nombre}</h2>
          <p class="mt-0.5 text-[12px] text-texto-2 tabular-nums">
            {cuenta.iban ? ibanAgrupado(cuenta.iban) : "Cuenta sin IBAN"}{cuenta.bic ? ` · ${cuenta.bic}` : ""}
            {#if cuenta.fecha_saldo_inicial}
              · saldo inicial {formatearImporte(cuenta.saldo_inicial)} el {formatearFecha(cuenta.fecha_saldo_inicial)}
            {/if}
          </p>
        </div>
        <div class="ml-auto text-right">
          <p class="text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Saldo actual</p>
          <p class={["text-2xl font-semibold tabular-nums", cuenta.saldo.startsWith("-") && "text-peligro"]}>{formatearImporte(cuenta.saldo)}</p>
        </div>
      </header>

      <div class="flex flex-wrap items-end gap-3">
        <Campo id="extracto-desde" etiqueta="Desde" clase="w-36">
          <CampoFecha id="extracto-desde" opcional placeholder="Principio" bind:valor={desde} oncambio={() => cargarExtracto()} />
        </Campo>
        <Campo id="extracto-hasta" etiqueta="Hasta" clase="w-36">
          <CampoFecha id="extracto-hasta" opcional placeholder="Sin límite" bind:valor={hasta} oncambio={() => cargarExtracto()} />
        </Campo>
        <div class="relative w-60" data-tutorial="bancos-buscar-apuntes">
          <label for="bancos-buscar-apuntes" class="sr-only">Buscar un apunte por concepto o importe</label>
          <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-texto-2" />
          <input
            id="bancos-buscar-apuntes"
            bind:value={textoExtracto}
            oninput={buscarApuntesPronto}
            type="search"
            autocomplete="off"
            spellcheck="false"
            placeholder="Concepto o importe"
            class="entrada pl-8"
          />
        </div>
        <div class="ml-auto flex items-center gap-2">
          <button type="button" class="boton boton-secundario" onclick={abrirSaldo} title="Saldo a una fecha (F5)" data-tutorial="bancos-saldo-fecha">Saldo a fecha…</button>
          <button type="button" class="boton boton-secundario" onclick={() => (editandoCuenta = cuenta)} data-tutorial="bancos-editar-cuenta">
            <Icono nombre="editar" /> Cuenta
          </button>
          <button type="button" class="boton boton-secundario" title="Borrar la cuenta" data-tutorial="bancos-borrar-cuenta"
            onclick={() => { errorBorrado = null; if (cuenta) aBorrar = { tipo: "cuenta", cuenta }; }}>
            <Icono nombre="borrar" />
          </button>
          <button type="button" class="boton boton-primario" onclick={() => (editandoApunte = null)} title="Nuevo apunte (Ins)" data-tutorial="bancos-nuevo-apunte">
            <Icono nombre="mas" /> Nuevo apunte
          </button>
        </div>
      </div>

      <div class="flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg border border-borde bg-superficie" data-tutorial="bancos-extracto">
        <div class="min-h-0 flex-1 overflow-auto">
          <table
            bind:this={tabla}
            role="grid"
            aria-label="Extracto de {cuenta.nombre}"
            aria-activedescendant={seleccionado !== null ? `apunte-fila-${seleccionado}` : undefined}
            tabindex="0"
            class="tabla w-full table-fixed border-separate border-spacing-0 text-[13px]"
          >
            <colgroup>
              <col class="w-28" /><col /><col class="w-32" /><col class="w-32" /><col class="w-36" />
            </colgroup>
            <thead>
              <tr>
                <th scope="col">Fecha</th>
                <th scope="col">Concepto</th>
                <th scope="col" class="text-right">Ingreso</th>
                <th scope="col" class="text-right">Cargo</th>
                <th scope="col" class="text-right">Saldo</th>
              </tr>
            </thead>
            <tbody>
              <tr class="fila-saldo">
                <td class="text-texto-2 tabular-nums">{desde ? formatearFecha(desde) : ""}</td>
                <td class="text-texto-2 italic">{desde ? "Saldo anterior" : "Saldo inicial"}</td>
                <td></td>
                <td></td>
                <td class="text-right font-medium tabular-nums">{formatearNumero(extracto.saldo_anterior, 2)}</td>
              </tr>
              {#each lineas as l (l.id)}
                <tr
                  id="apunte-fila-{l.id}"
                  aria-selected={l.id === seleccionado}
                  onclick={() => (seleccionado = l.id)}
                  ondblclick={() => (editandoApunte = l)}
                >
                  <td class="tabular-nums">{formatearFecha(l.fecha)}</td>
                  <td>
                    <span>{l.concepto}</span>
                    {#if l.notas}<span class="ml-1.5 text-texto-2">{l.notas}</span>{/if}
                  </td>
                  <td class="text-right tabular-nums text-estado-cobrada">{l.importe.startsWith("-") ? "" : formatearNumero(l.importe, 2)}</td>
                  <td class="text-right tabular-nums text-peligro">{l.importe.startsWith("-") ? formatearNumero(l.importe.slice(1), 2) : ""}</td>
                  <td class={["text-right font-medium tabular-nums", l.saldo.startsWith("-") && "text-peligro"]}>{formatearNumero(l.saldo, 2)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          {#if lineas.length === 0}
            <div class="flex flex-col items-center px-6 py-12 text-center">
              {#if textoExtracto.trim() && extracto.apuntes_periodo > 0}
                <p class="font-medium">Ningún apunte coincide con «{textoExtracto.trim()}»</p>
                <p class="mt-1 text-[13px] text-texto-2">Se busca en el concepto, las notas y el importe.</p>
              {:else}
                <p class="font-medium">{desde || hasta ? "No hay apuntes entre esas fechas" : "Todavía no hay apuntes"}</p>
                <p class="mt-1 text-[13px] text-texto-2">Registra ingresos y cargos con <kbd>Ins</kbd>.</p>
              {/if}
            </div>
          {/if}
        </div>
        <footer class="flex h-10 shrink-0 items-center gap-6 border-t border-borde px-4 text-[12px]" data-tutorial="bancos-totales">
          <span class="text-texto-2">
            {#if textoExtracto.trim()}{lineas.length} de {extracto.apuntes_periodo} {extracto.apuntes_periodo === 1 ? "apunte" : "apuntes"}{:else}{lineas.length} {lineas.length === 1 ? "apunte" : "apuntes"}{/if}
          </span>
          <span class="ml-auto">Ingresos <strong class="tabular-nums text-estado-cobrada">{formatearNumero(extracto.ingresos, 2)}</strong></span>
          <span>Cargos <strong class="tabular-nums text-peligro">{formatearNumero(extracto.cargos, 2)}</strong></span>
          <span>Saldo final <strong class="tabular-nums">{formatearImporte(extracto.saldo_final)}</strong></span>
        </footer>
      </div>
    {:else if !cargando}
      <div class="flex flex-1 flex-col items-center justify-center text-center">
        <div class="mb-3 grid size-12 place-items-center rounded-full bg-superficie text-texto-2"><Icono nombre="bancos" tamano={22} /></div>
        <p class="font-medium">Todavía no hay cuentas bancarias</p>
        <p class="mt-1 text-[13px] text-texto-2">Crea una cuenta (o la caja) para llevar sus movimientos y su saldo.</p>
        <button type="button" class="boton boton-primario mt-4" onclick={() => (editandoCuenta = null)}>
          <Icono nombre="mas" /> Nueva cuenta
        </button>
      </div>
    {/if}
  </section>
</div>

<BarraAtajos {atajos} />

{#if editandoCuenta !== undefined}
  <EditorCuenta cuenta={editandoCuenta} onguardada={cuentaGuardada} oncerrar={() => (editandoCuenta = undefined)} />
{/if}

{#if editandoApunte !== undefined && cuenta}
  <EditorApunte
    {cuenta}
    apunte={editandoApunte}
    fechaPropuesta={actual?.fecha}
    onguardado={apunteGuardado}
    oncerrar={() => {
      editandoApunte = undefined;
      tabla?.focus();
    }}
  />
{/if}

{#if aBorrar}
  <Confirmacion
    titulo={aBorrar.tipo === "apunte" ? "¿Borrar este apunte?" : "¿Borrar esta cuenta?"}
    mensaje={aBorrar.tipo === "apunte"
      ? `${formatearFecha(aBorrar.apunte.fecha)} · ${aBorrar.apunte.concepto} · ${formatearImporte(aBorrar.apunte.importe)}. El saldo se recalcula.`
      : `Se borrará la cuenta ${aBorrar.cuenta.nombre}. Solo se pueden borrar cuentas sin apuntes.`}
    textoConfirmar={borrando ? "Borrando…" : "Borrar"}
    ocupado={borrando}
    error={errorBorrado}
    onconfirmar={borrar}
    oncancelar={() => (aBorrar = null)}
  />
{/if}

{#if saldoAbierto && cuenta}
  <Dialogo id="saldo" titulo="Saldo a una fecha" subtitulo={cuenta.nombre} ancho="max-w-sm" oncerrar={() => (saldoAbierto = false)}
    onteclado={(e) => { if (e.key === "Enter") { e.preventDefault(); calcularSaldo(); } }}>
    <div class="flex items-end gap-3">
      <Campo id="saldo-fecha" etiqueta="Fecha" clase="flex-1">
        <CampoFecha id="saldo-fecha" bind:valor={fechaSaldo} oncambio={calcularSaldo} />
      </Campo>
    </div>
    <div class="mt-4 rounded-md bg-fondo px-4 py-3 text-center">
      {#if errorSaldo}
        <p class="text-[13px] text-peligro">{errorSaldo}</p>
      {:else}
        <p class="text-[12px] text-texto-2">Saldo al final del {formatearFecha(fechaSaldo)}</p>
        <p class={["text-2xl font-semibold tabular-nums", saldoCalculado?.startsWith("-") && "text-peligro"]}>
          {saldoCalculado === null ? "…" : formatearImporte(saldoCalculado)}
        </p>
      {/if}
    </div>
    {#snippet pie()}
      <button type="button" class="boton boton-secundario" onclick={() => (saldoAbierto = false)} data-tutorial="bancos-saldo-cerrar">Cerrar <kbd>Esc</kbd></button>
    {/snippet}
  </Dialogo>
{/if}

{#if aviso}
  <div
    role="status"
    transition:fly={{ y: 8, duration: 150 }}
    class="fixed right-6 bottom-12 z-20 flex items-center gap-2 rounded-md border border-borde bg-superficie px-3 py-2 text-[13px] shadow-panel"
  >
    <Icono nombre="hecho" clase="text-acento" />
    {aviso}
  </div>
{/if}

<style>
  .tabla th {
    position: sticky;
    top: 0;
    z-index: 1;
    height: 2.25rem;
    padding: 0 0.75rem;
    background: var(--superficie);
    border-bottom: 1px solid var(--borde);
    color: var(--texto-secundario);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-align: left;
    text-transform: uppercase;
  }
  .tabla th.text-right {
    text-align: right;
  }
  .tabla td {
    height: 2.125rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tabla .fila-saldo td {
    background: color-mix(in srgb, var(--fondo) 60%, var(--superficie));
  }
  .tabla tbody tr:not(.fila-saldo):hover td {
    background: color-mix(in srgb, var(--fondo) 70%, var(--superficie));
  }
  .tabla tbody tr[aria-selected="true"] td {
    background: var(--acento-suave);
  }
  .tabla:focus tbody tr[aria-selected="true"] td:first-child {
    box-shadow: inset 3px 0 0 var(--acento);
  }
  .tabla:focus {
    outline: none;
  }
</style>
