
<script lang="ts">
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { sesion } from "../sesion.svelte";
  import type { ImpuestoTrimestre, ImpuestosEmpresa, InformeImpuestos, PeriodoFiscal } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import { contieneTodas } from "../empresas/busqueda";
  import BarraAvance from "../multiempresa/BarraAvance.svelte";
  import { seguirAvance } from "../multiempresa/avance.svelte";
  import { esCero, importe, NOMBRES_PERIODO } from "./formato";

  // Impuestos pendientes de todas las empresas en el trimestre elegido arriba. Solo consulta: se
  // calcula con los mismos servicios fiscales de cada empresa (abriéndola un momento) y no se
  // guarda nada. «Abrir» pasa a esa empresa para presentar o guardar sus modelos.

  let { periodo, onaviso }: { periodo: PeriodoFiscal; onaviso: (texto: string) => void } = $props();

  type Mostrar = "todas" | "con_importe" | "con_error";
  type Orden = "codigo" | "importe";
  const MOSTRAR: { valor: Mostrar; etiqueta: string }[] = [
    { valor: "todas", etiqueta: "Todas" },
    { valor: "con_importe", etiqueta: "Con algo que pagar" },
    { valor: "con_error", etiqueta: "Con problemas" },
  ];
  const ORDEN: { valor: Orden; etiqueta: string }[] = [
    { valor: "codigo", etiqueta: "Por código" },
    { valor: "importe", etiqueta: "Mayor importe" },
  ];
  const MODELOS = ["303", "130", "111", "115"] as const;
  const TITULOS: Record<(typeof MODELOS)[number], string> = {
    "303": "IVA (303)",
    "130": "IRPF (130)",
    "111": "Retenciones (111)",
    "115": "Alquileres (115)",
  };

  const avance = seguirAvance("impuestos");

  let informe = $state<InformeImpuestos | null>(null);
  let calculado = $state<PeriodoFiscal | null>(null);
  let texto = $state("");
  let mostrar = $state<Mostrar>("todas");
  let orden = $state<Orden>("codigo");
  let ocupado = $state(false);
  let error = $state<string | null>(null);

  const trimestral = $derived(periodo.periodo !== "0A");
  const desactualizado = $derived(calculado !== null && (calculado.ejercicio !== periodo.ejercicio || calculado.periodo !== periodo.periodo));

  const filas = $derived.by(() => {
    if (!informe) return [];
    const visibles = informe.empresas.filter(
      (e) =>
        contieneTodas(`${e.empresa.codigo} ${e.empresa.nombre} ${e.empresa.nif}`, texto) &&
        (mostrar === "todas" || (mostrar === "con_error" ? e.error !== null : e.impuestos.some((i) => i.aplica && i.con_importe))),
    );
    return orden === "importe" ? [...visibles].sort((a, b) => Number(b.total_a_ingresar) - Number(a.total_a_ingresar)) : visibles;
  });
  const totalVisible = $derived(filas.reduce((suma, e) => suma + Number(e.total_a_ingresar), 0));

  async function calcular() {
    if (ocupado || !trimestral) return;
    ocupado = true;
    error = null;
    avance.reiniciar();
    try {
      const pedido = { ejercicio: periodo.ejercicio, periodo: periodo.periodo as "1T" | "2T" | "3T" | "4T", empresas: null };
      informe = await api.multiempresa.impuestosPendientes(pedido);
      calculado = { ...periodo };
      onaviso(`Calculado el ${NOMBRES_PERIODO[periodo.periodo]} de ${periodo.ejercicio} en ${informe.empresas.length} empresas.`);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }

  async function abrir(e: ImpuestosEmpresa) {
    try {
      await sesion.abrir(e.empresa.codigo);
      onaviso(`Empresa abierta: ${e.empresa.nombre}.`);
    } catch (err) {
      error = mensajeError(err);
    }
  }

  const de = (e: ImpuestosEmpresa, modelo: string): ImpuestoTrimestre | undefined => e.impuestos.find((i) => i.modelo === modelo);

  /** Importe sin el «-0,00» que sale de un cero negativo. */
  const cifra = (valor: string) => importe(esCero(valor) ? "0" : valor);

  function celda(i: ImpuestoTrimestre | undefined): string {
    if (!i || !i.aplica) return "—";
    if (!esCero(i.a_ingresar)) return cifra(i.a_ingresar);
    if (!esCero(i.a_devolver)) return `devolver ${cifra(i.a_devolver)}`;
    if (!esCero(i.a_compensar)) return `compensar ${cifra(i.a_compensar)}`;
    return cifra("0");
  }
</script>

<div class="flex min-h-0 flex-col gap-3" data-tutorial="contabilidad-varias">
  <div class="flex flex-wrap items-center gap-3">
    <p class="min-w-60 flex-1 text-[13px] text-texto-2">
      Qué hay que ingresar en <strong class="text-texto">{NOMBRES_PERIODO[periodo.periodo]} de {periodo.ejercicio}</strong> en cada
      empresa. Solo consulta: no guarda nada.
    </p>
    <button type="button" class="boton boton-primario" disabled={ocupado || !trimestral} onclick={calcular} data-tutorial="contabilidad-varias-calcular">
      <Icono nombre="estadistica" /> {ocupado ? "Calculando…" : informe ? "Volver a calcular" : "Calcular en todas las empresas"}
    </button>
  </div>

  {#if !trimestral}
    <p class="u-aviso-varias" role="status">Elige un trimestre (1T a 4T) arriba: los impuestos pendientes son trimestrales.</p>
  {/if}
  {#if ocupado}<BarraAvance avance={avance.actual} texto="Calculando" />{/if}
  {#if error}
    <p role="alert" class="flex items-start gap-2 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px shrink-0" />{error}</p>
  {/if}

  {#if informe}
    <div class="flex flex-wrap items-end gap-x-4 gap-y-2">
      <div class="relative min-w-60 flex-1" data-tutorial="contabilidad-varias-buscar">
        <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-texto-2" />
        <input
          id="varias-buscar"
          type="text"
          class="entrada pl-9"
          placeholder="Buscar por nombre, código o NIF…"
          aria-label="Buscar empresa por nombre, código o NIF"
          autocomplete="off"
          spellcheck="false"
          bind:value={texto}
        />
      </div>
      <div data-tutorial="contabilidad-varias-filtro"><Segmentado etiqueta="Qué empresas mostrar" opciones={MOSTRAR} bind:valor={mostrar} /></div>
      <Segmentado etiqueta="Orden" opciones={ORDEN} bind:valor={orden} />
    </div>
    <p class="text-[12px] text-texto-2" aria-live="polite">
      {filas.length} de {informe.empresas.length} empresas · {informe.con_importe} con algo que ingresar{informe.con_error
        ? ` · ${informe.con_error} con problemas`
        : ""}{desactualizado ? " · el periodo de arriba ha cambiado: vuelve a calcular" : ""}
    </p>

    <div class="min-h-0 flex-1 overflow-auto rounded-lg border border-borde bg-superficie" data-tutorial="contabilidad-varias-tabla">
      <table class="tabla-fiscal" aria-label="Impuestos pendientes por empresa">
        <thead>
          <tr>
            <th>Empresa</th>
            {#each MODELOS as m (m)}<th class="text-right">{TITULOS[m]}</th>{/each}
            <th class="text-right">A ingresar</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each filas as e (e.empresa.codigo)}
            <tr>
              <td title={e.error ?? e.empresa.nombre}>
                <span class="text-texto-2 tabular-nums">{e.empresa.codigo}</span> · {e.empresa.nombre}
                {#if e.error}<span class="ml-1 text-peligro">— {e.error}</span>{/if}
              </td>
              {#each MODELOS as m (m)}
                {@const i = de(e, m)}
                <td class={["text-right tabular-nums", (!i || !i.aplica) && "text-texto-2"]} title={i?.nota || undefined}>
                  {celda(i)}{#if i?.guardado}<Icono nombre="hecho" tamano={12} clase="ml-1 inline text-estado-cobrada" />{/if}
                </td>
              {/each}
              <td class="text-right font-medium tabular-nums">{e.error ? "" : cifra(e.total_a_ingresar)}</td>
              <td class="text-right">
                <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" onclick={() => abrir(e)} aria-label="Abrir la empresa {e.empresa.nombre}">Abrir</button>
              </td>
            </tr>
          {:else}
            <tr><td colspan="7" class="text-texto-2">Ninguna empresa coincide.</td></tr>
          {/each}
        </tbody>
        {#if filas.length}
          <tfoot>
            <tr><td colspan="5" class="text-right text-texto-2">Total de las empresas que se ven</td><td class="text-right font-semibold tabular-nums">{cifra(totalVisible.toFixed(2))}</td><td></td></tr>
          </tfoot>
        {/if}
      </table>
    </div>
    <p class="text-[11px] text-texto-2">
      <Icono nombre="hecho" tamano={11} clase="inline text-estado-cobrada" /> = ya guardado como presentado en Factora. «—» = no se presenta en esa
      empresa (recargo de equivalencia, sociedad…).
    </p>
  {/if}
</div>

<style>
  .u-aviso-varias {
    border-radius: 0.375rem;
    background: var(--fondo);
    padding: 0.5rem 0.75rem;
    font-size: 13px;
    color: var(--texto-secundario);
  }
</style>
