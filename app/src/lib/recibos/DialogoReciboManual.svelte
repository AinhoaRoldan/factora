<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { hoy } from "../formato";
  import { erroresFormulario } from "../formularios";
  import type { Cliente, DatosReciboManual, ReciboManual, ReciboManualDetallado } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoImporte from "../componentes/CampoImporte.svelte";
  import Dialogo from "../componentes/DialogoModal.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import SelectorFecha from "../componentes/SelectorFecha.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialReciboManual } from "./tutorial";

  // Recibo manual: un cobro a un cliente que no sale de ningún documento (la pestaña «Nuevos» de
  // FactuCont). Se imprime y se remesa como los demás; la cuenta y el mandato, vacíos, son los
  // de la ficha del cliente.

  usarTutorial(tutorialReciboManual);

  const CAMPOS = ["cliente_id", "fecha", "vencimiento", "importe", "concepto", "iban", "bic", "mandato_referencia", "mandato_fecha"] as const;

  /** `recibo` nulo = alta. */
  let {
    clientes,
    recibo,
    onguardado,
    oncerrar,
  }: {
    clientes: Cliente[];
    recibo: ReciboManualDetallado | null;
    onguardado: (r: ReciboManual) => void;
    oncerrar: () => void;
  } = $props();

  let clienteId = $state<number | null>(null);
  let fecha = $state<string | null>(null);
  let vencimiento = $state<string | null>(null);
  let importe = $state("0");
  let concepto = $state("");
  let iban = $state("");
  let bic = $state("");
  let mandato = $state("");
  let mandatoFecha = $state<string | null>(null);
  let propia = $state(false);
  let errores = $state<Record<string, string>>({});
  let general = $state<string | null>(null);
  let guardando = $state(false);

  const opcionesCliente = $derived([
    { valor: null as number | null, etiqueta: "(elige un cliente)" },
    ...clientes.map((c) => ({ valor: c.id as number | null, etiqueta: `${c.codigo} · ${c.nombre}` })),
  ]);
  const cliente = $derived(clientes.find((c) => c.id === clienteId));

  onMount(() => {
    fecha = recibo?.fecha ?? hoy();
    if (recibo) {
      clienteId = recibo.cliente_id;
      vencimiento = recibo.vencimiento;
      importe = recibo.importe;
      concepto = recibo.concepto;
      iban = recibo.iban;
      bic = recibo.bic;
      mandato = recibo.mandato_referencia;
      mandatoFecha = recibo.mandato_fecha;
      propia = Boolean(iban || mandato);
    }
  });

  async function guardar() {
    if (guardando) return;
    guardando = true;
    general = null;
    errores = {};
    try {
      const datos: DatosReciboManual = {
        cliente_id: clienteId ?? 0,
        fecha,
        vencimiento,
        importe,
        concepto,
        iban: propia ? iban : "",
        bic: propia ? bic : "",
        mandato_referencia: propia ? mandato : "",
        mandato_fecha: propia ? mandatoFecha : null,
      };
      onguardado(recibo ? await api.remesas.actualizarReciboManual(recibo.id, datos) : await api.remesas.crearReciboManual(datos));
    } catch (e) {
      const r = erroresFormulario(e, CAMPOS);
      errores = r.campos;
      general = r.general;
    } finally {
      guardando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      guardar();
    }
  }

  const describir = (campo: string) => (errores[campo] ? `manual-${campo}-mensaje` : undefined);
</script>

<Dialogo id="recibo-manual" titulo={recibo ? `Recibo ${recibo.numero}` : "Nuevo recibo"} subtitulo="Cobro sin documento" ancho="max-w-xl" {oncerrar} onteclado={teclado}>
  {#if general}
    <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" clase="mt-px" />
      <span>{general}</span>
    </div>
  {/if}
  <div class="grid grid-cols-6 gap-x-3 gap-y-3">
    <Campo id="manual-cliente" etiqueta="Cliente" error={errores.cliente_id} clase="col-span-6">
      <Selector id="manual-cliente" opciones={opcionesCliente} bind:valor={clienteId} invalido={Boolean(errores.cliente_id)}
        describedby={describir("cliente_id")} />
    </Campo>
    <Campo id="manual-fecha" etiqueta="Fecha" error={errores.fecha} clase="col-span-2">
      <SelectorFecha id="manual-fecha" bind:valor={fecha} invalido={Boolean(errores.fecha)} describedby={describir("fecha")} />
    </Campo>
    <Campo id="manual-vencimiento" etiqueta="Vencimiento" error={errores.vencimiento} clase="col-span-2">
      <SelectorFecha id="manual-vencimiento" bind:valor={vencimiento} invalido={Boolean(errores.vencimiento)} describedby={describir("vencimiento")} />
    </Campo>
    <Campo id="manual-importe" etiqueta="Importe" error={errores.importe} clase="col-span-2">
      <CampoImporte id="manual-importe" etiqueta="Importe" negativos={false} bind:valor={importe} invalido={Boolean(errores.importe)}
        describedby={describir("importe")} />
    </Campo>
    <Campo id="manual-concepto" etiqueta="Concepto" error={errores.concepto} ayuda="Lo que verá el cliente en el recibo y en su banco (hasta 140 caracteres)." clase="col-span-6">
      <input id="manual-concepto" class="entrada" autocomplete="off" maxlength={140} bind:value={concepto} aria-describedby="manual-concepto-mensaje" />
    </Campo>

    <div class="col-span-6 flex flex-col gap-1" data-tutorial="recibos-manual-cuenta">
      <span id="manual-cuenta-tipo" class="text-[12px] font-medium text-texto-2">Cuenta y mandato</span>
      <div role="radiogroup" aria-labelledby="manual-cuenta-tipo" class="flex h-8 rounded-md border border-borde bg-fondo p-0.5">
        {#each [{ v: false, t: "Los de la ficha del cliente" }, { v: true, t: "Propios de este recibo" }] as opcion (opcion.t)}
          <button
            type="button"
            role="radio"
            aria-checked={propia === opcion.v}
            onclick={() => (propia = opcion.v)}
            class={["flex-1 rounded text-[13px] font-medium", propia === opcion.v ? "bg-superficie shadow-sm ring-1 ring-borde" : "text-texto-2 hover:text-texto"]}
          >
            {opcion.t}
          </button>
        {/each}
      </div>
      {#if !propia}
        <p class="text-[12px] leading-4 text-texto-2">
          {#if !cliente}
            Elige el cliente.
          {:else if cliente.iban && cliente.mandato_referencia}
            Se cobrará en {cliente.iban} con el mandato {cliente.mandato_referencia}.
          {:else}
            Este cliente no tiene IBAN o mandato en su ficha: el recibo se podrá imprimir, pero no remesar.
          {/if}
        </p>
      {/if}
    </div>
    {#if propia}
      <Campo id="manual-iban" etiqueta="IBAN" error={errores.iban} clase="col-span-4">
        <input id="manual-iban" class="entrada font-mono" autocomplete="off" bind:value={iban} aria-describedby={describir("iban")} />
      </Campo>
      <Campo id="manual-bic" etiqueta="BIC (opcional)" error={errores.bic} clase="col-span-2">
        <input id="manual-bic" class="entrada font-mono" autocomplete="off" bind:value={bic} aria-describedby={describir("bic")} />
      </Campo>
      <Campo id="manual-mandato" etiqueta="Referencia del mandato" error={errores.mandato_referencia} clase="col-span-4">
        <input id="manual-mandato" class="entrada" autocomplete="off" maxlength={35} bind:value={mandato} aria-describedby={describir("mandato_referencia")} />
      </Campo>
      <Campo id="manual-mandato-fecha" etiqueta="Firmado el" error={errores.mandato_fecha} clase="col-span-2">
        <SelectorFecha id="manual-mandato-fecha" bind:valor={mandatoFecha} invalido={Boolean(errores.mandato_fecha)} describedby={describir("mandato_fecha")} />
      </Campo>
    {/if}
  </div>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar} data-tutorial="recibos-manual-cancelar">Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={guardando} onclick={guardar} data-tutorial="recibos-manual-guardar">
      {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
