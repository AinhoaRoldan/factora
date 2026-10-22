<script lang="ts">
  import * as api from "../api";
  import type { Liquidacion, Modelo130, OpcionesIrpf, PeriodoFiscal } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import BotonGuardar from "./BotonGuardar.svelte";
  import { destinoAeat, destinoPdf } from "./exportaciones";
  import LineaModelo from "./LineaModelo.svelte";
  import Resultado from "./Resultado.svelte";
  import Tarjeta from "./Tarjeta.svelte";
  import { esCero, fecha, importe, nombrePeriodo, porcentaje, textoError } from "./formato";

  let { periodo, onaviso }: { periodo: PeriodoFiscal; onaviso: (texto: string) => void } = $props();

  let opciones = $state<OpcionesIrpf>({ incluir_tiques: true, pagos_anteriores: null });
  let modelo = $state<Modelo130 | null>(null);
  let guardada = $state<Liquidacion | null>(null);
  let error = $state<string | null>(null);
  let ocupado = $state(false);
  let peticion = 0;

  $effect(() => {
    cargar(periodo, $state.snapshot(opciones));
  });

  async function cargar(p: PeriodoFiscal, o: OpcionesIrpf) {
    const numero = ++peticion;
    if (p.periodo === "0A") {
      modelo = null;
      error = null;
      return;
    }
    try {
      const [m, liquidaciones] = await Promise.all([api.fiscal.modelo130(p, o), api.fiscal.liquidaciones(p.ejercicio)]);
      if (numero !== peticion) return;
      modelo = m;
      guardada = liquidaciones.find((l) => l.modelo === "130" && l.periodo.periodo === p.periodo) ?? null;
      error = null;
    } catch (e) {
      if (numero === peticion) error = textoError(e);
    }
  }

  async function guardar() {
    ocupado = true;
    try {
      const l = await api.fiscal.guardar130(periodo, $state.snapshot(opciones));
      onaviso(`Guardado el 130 de ${nombrePeriodo(periodo)}: ${importe(l.resultado)} €`);
      await cargar(periodo, $state.snapshot(opciones));
    } catch (e) {
      error = textoError(e);
    } finally {
      ocupado = false;
    }
  }

  async function olvidar() {
    ocupado = true;
    try {
      await api.fiscal.borrarLiquidacion("130", periodo);
      onaviso(`Borrado el 130 guardado de ${nombrePeriodo(periodo)}`);
      await cargar(periodo, $state.snapshot(opciones));
    } catch (e) {
      error = textoError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="flex flex-col gap-4">
  {#if periodo.periodo === "0A"}
    <p class="rounded-md border border-borde bg-superficie px-4 py-6 text-center text-[13px] text-texto-2">
      El modelo 130 es trimestral: elige un trimestre arriba.
    </p>
  {:else}
    <div class="flex flex-wrap items-center gap-x-6 gap-y-2">
      <Casilla id="irpf-tiques" etiqueta="Incluir ventas en mostrador en los ingresos" bind:checked={opciones.incluir_tiques} />
      <div class="ml-auto flex items-center gap-2">
        <BotonGuardar
          etiqueta="Imprimir (PDF)"
          icono="imprimir"
          deshabilitado={!modelo}
          data-tutorial="contabilidad-130-pdf"
          titulo="Resumen del 130 con las opciones por defecto"
          destino={() => destinoPdf("modelo_130", periodo)}
          {onaviso}
        />
        <BotonGuardar
          etiqueta="Fichero para la AEAT"
          icono="guardar"
          deshabilitado={!modelo}
          data-tutorial="contabilidad-130-aeat"
          titulo="Fichero para importar en el formulario del 130 de la Sede, con las opciones marcadas"
          destino={() => destinoAeat("modelo_130", periodo, { irpf: $state.snapshot(opciones) })}
          {onaviso}
        />
        {#if guardada}
          <span class="text-[12px] text-texto-2">Guardado el {fecha(guardada.fecha)}</span>
          <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={olvidar} data-tutorial="contabilidad-130-olvidar">Olvidar</button>
        {/if}
        <button type="button" class="boton boton-primario" disabled={ocupado || !modelo} onclick={guardar} data-tutorial="contabilidad-130-guardar">
          <Icono nombre="hecho" />
          {guardada ? "Volver a guardar" : "Guardar pago fraccionado"}
        </button>
      </div>
    </div>
  {/if}

  {#if error}
    <p role="alert" class="flex items-center gap-2 rounded-md bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />{error}
    </p>
  {/if}

  {#if modelo}
    {#each modelo.avisos as aviso (aviso)}
      <p class="flex items-center gap-2 rounded-md border border-estado-pendiente/40 bg-estado-pendiente/10 px-3 py-2 text-[13px]">
        <Icono nombre="alerta" clase="text-estado-pendiente" />{aviso}
      </p>
    {/each}

    <div data-tutorial="contabilidad-130-tarjeta">
      <Tarjeta titulo="Actividades económicas en estimación directa · acumulado desde el 1 de enero" columnas={["", "Importe"]}>
        <div data-tutorial="contabilidad-130-c01">
          <LineaModelo
            etiqueta="Ingresos computables"
            casilla="01"
            nota={esCero(modelo.ingresos_tiques) ? undefined : `De ellos, ventas en mostrador: ${importe(modelo.ingresos_tiques)} €`}
            valor={modelo.ingresos}
          />
        </div>
        <div data-tutorial="contabilidad-130-c02">
          <LineaModelo
            etiqueta="Gastos fiscalmente deducibles"
            casilla="02"
            nota="Facturas recibidas {importe(modelo.gastos_facturas)} € + amortizaciones {importe(modelo.amortizaciones)} €"
            valor={modelo.gastos}
          />
        </div>
        <div data-tutorial="contabilidad-130-c03">
          <LineaModelo etiqueta="Rendimiento neto" casilla="03" valor={modelo.rendimiento} nivel="subtotal" />
        </div>
        <div data-tutorial="contabilidad-130-c04">
          <LineaModelo etiqueta="{porcentaje(modelo.porcentaje)} del rendimiento positivo" casilla="04" valor={modelo.cuota} />
        </div>
        <div data-tutorial="contabilidad-130-c05">
          <LineaModelo
            etiqueta="Pagos fraccionados de trimestres anteriores"
            casilla="05"
            nota="Resultados positivos de los trimestres anteriores del año (guardados o recalculados)"
            valor={modelo.pagos_anteriores}
          />
        </div>
        <div data-tutorial="contabilidad-130-c06">
          <LineaModelo etiqueta="Retenciones e ingresos a cuenta" casilla="06" nota="Retenciones de las facturas emitidas" valor={modelo.retenciones} />
        </div>
        <div data-tutorial="contabilidad-130-c07">
          <LineaModelo etiqueta="Resultado" casilla="07" valor={modelo.resultado} nivel="total" />
        </div>
      </Tarjeta>
    </div>

    <div data-tutorial="contabilidad-130-resultado">
      {#if Number(modelo.resultado) > 0}
        <Resultado etiqueta="A ingresar" tono="ingresar" valor={modelo.a_ingresar} detalle={nombrePeriodo(modelo.periodo)} />
      {:else}
        <Resultado etiqueta="Resultado negativo o cero" valor="0" detalle="No hay nada que ingresar este trimestre" />
      {/if}
    </div>
  {/if}
</div>
