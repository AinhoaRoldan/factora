<script lang="ts">
  import * as api from "../api";
  import type { Liquidacion, Modelo303, OpcionesIva, PeriodoFiscal } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import BotonGuardar from "./BotonGuardar.svelte";
  import { destinoAeat, destinoPdf } from "./exportaciones";
  import LineaModelo from "./LineaModelo.svelte";
  import Resultado from "./Resultado.svelte";
  import Tarjeta from "./Tarjeta.svelte";
  import { esCero, fecha, importe, nombrePeriodo, porcentaje, textoError } from "./formato";

  let { periodo, onaviso }: { periodo: PeriodoFiscal; onaviso: (texto: string) => void } = $props();

  let opciones = $state<OpcionesIva>({
    computar_tiques: true,
    computar_bienes: true,
    cuotas_a_compensar: null,
    solicitar_devolucion: false,
  });
  let modelo = $state<Modelo303 | null>(null);
  let guardada = $state<Liquidacion | null>(null);
  let error = $state<string | null>(null);
  let ocupado = $state(false);
  let peticion = 0;

  const trimestral = $derived(periodo.periodo !== "0A");

  $effect(() => {
    cargar(periodo, $state.snapshot(opciones));
  });

  async function cargar(p: PeriodoFiscal, o: OpcionesIva) {
    const numero = ++peticion;
    try {
      const [m, liquidaciones] = await Promise.all([api.fiscal.modelo303(p, o), api.fiscal.liquidaciones(p.ejercicio)]);
      if (numero !== peticion) return;
      modelo = m;
      guardada = liquidaciones.find((l) => l.modelo === "303" && l.periodo.periodo === p.periodo) ?? null;
      error = null;
    } catch (e) {
      if (numero === peticion) error = textoError(e);
    }
  }

  async function guardar() {
    ocupado = true;
    try {
      const l = await api.fiscal.guardar303(periodo, $state.snapshot(opciones));
      guardada = l;
      onaviso(`Guardado el 303 de ${nombrePeriodo(periodo)}: ${importe(l.resultado)} €`);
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
      await api.fiscal.borrarLiquidacion("303", periodo);
      onaviso(`Ya no se arrastra el 303 guardado de ${nombrePeriodo(periodo)}`);
      await cargar(periodo, $state.snapshot(opciones));
    } catch (e) {
      error = textoError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="flex flex-col gap-4">
  <div class="flex flex-wrap items-center gap-x-6 gap-y-2">
    <Casilla id="iva-tiques" etiqueta="Computar ventas en mostrador" bind:checked={opciones.computar_tiques} />
    <Casilla id="iva-bienes" etiqueta="Computar bienes de inversión" bind:checked={opciones.computar_bienes} />
    {#if periodo.periodo === "4T"}
      <Casilla id="iva-devolucion" etiqueta="Solicitar devolución si sale a devolver" bind:checked={opciones.solicitar_devolucion} />
    {/if}
    <div class="ml-auto flex items-center gap-2">
      <BotonGuardar
        etiqueta="Imprimir (PDF)"
        icono="imprimir"
        deshabilitado={!modelo}
        data-tutorial="contabilidad-303-pdf"
        titulo="Resumen del 303 con las opciones por defecto"
        destino={() => destinoPdf("modelo_303", periodo)}
        {onaviso}
      />
        <BotonGuardar
          etiqueta="Fichero para la AEAT"
          icono="guardar"
          deshabilitado={!modelo}
          data-tutorial="contabilidad-303-aeat"
          titulo="Fichero para importar en el formulario del 303 de la Sede, con las opciones marcadas"
          destino={() => destinoAeat("modelo_303", periodo, { iva: $state.snapshot(opciones) })}
          {onaviso}
        />
      {#if guardada}
        <span class="text-[12px] text-texto-2">Guardado el {fecha(guardada.fecha)}</span>
        <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={olvidar} data-tutorial="contabilidad-303-olvidar">Olvidar</button>
      {/if}
      <button
        type="button"
        class="boton boton-primario"
        disabled={!trimestral || ocupado || !modelo}
        data-tutorial="contabilidad-303-guardar"
        title={trimestral ? "Guarda el resultado para arrastrar las cuotas a compensar" : "Elige un trimestre"}
        onclick={guardar}
      >
        <Icono nombre="hecho" />
        {guardada ? "Volver a guardar" : "Guardar liquidación"}
      </button>
    </div>
  </div>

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

    <div class="grid grid-cols-1 gap-4 xl:grid-cols-2">
      <div data-tutorial="contabilidad-303-devengado">
        <Tarjeta titulo="IVA devengado" columnas={["Base imponible", "Cuota"]}>
          {#each modelo.devengado as l (l.tipo)}
            <LineaModelo etiqueta="Régimen general al {porcentaje(l.tipo)}" base={l.base} valor={l.cuota} />
          {:else}
            <p class="px-4 py-1.5 text-[13px] text-texto-2">Sin ventas en el periodo.</p>
          {/each}
          {#each modelo.recargo_equivalencia as l (l.tipo)}
            <LineaModelo etiqueta="Recargo de equivalencia al {porcentaje(l.tipo)}" base={l.base} valor={l.cuota} />
          {/each}
          {#if !esCero(modelo.base_exenta)}
            <LineaModelo etiqueta="Operaciones exentas o al 0 %" nota="Informativo: no generan cuota" base={modelo.base_exenta} valor="0" />
          {/if}
          <div data-tutorial="contabilidad-303-c27">
            <LineaModelo etiqueta="Total cuota devengada" casilla="27" valor={modelo.total_devengado} nivel="total" />
          </div>
        </Tarjeta>
      </div>

      <div data-tutorial="contabilidad-303-deducible">
        <Tarjeta titulo="IVA deducible" columnas={["Base imponible", "Cuota"]}>
          <div data-tutorial="contabilidad-303-c28">
            <LineaModelo
              etiqueta="Operaciones interiores corrientes"
              casilla="28-29"
              base={modelo.deducible_corrientes.base}
              valor={modelo.deducible_corrientes.cuota}
            />
          </div>
          <div data-tutorial="contabilidad-303-c30">
            <LineaModelo
              etiqueta="Operaciones interiores con bienes de inversión"
              casilla="30-31"
              base={modelo.deducible_bienes_inversion.base}
              valor={modelo.deducible_bienes_inversion.cuota}
            />
          </div>
          <div data-tutorial="contabilidad-303-c45">
            <LineaModelo etiqueta="Total a deducir" casilla="45" valor={modelo.total_deducir} nivel="total" />
          </div>
        </Tarjeta>
      </div>
    </div>

    <div data-tutorial="contabilidad-303-liquidacion">
      <Tarjeta titulo="Liquidación">
        <div data-tutorial="contabilidad-303-c46">
          <LineaModelo etiqueta="Resultado del régimen general (devengado − deducible)" casilla="46" valor={modelo.diferencia} />
        </div>
        <div data-tutorial="contabilidad-303-compensar">
          <LineaModelo
            etiqueta="Cuotas a compensar de periodos anteriores"
            nota="Pendientes al empezar el periodo (guardadas o recalculadas en el mismo ejercicio)"
            valor={modelo.compensar_pendiente}
          />
          <LineaModelo etiqueta="Cuotas a compensar aplicadas en este periodo" valor={modelo.compensar_aplicado} />
        </div>
        <div data-tutorial="contabilidad-303-final">
          <LineaModelo etiqueta="Resultado de la liquidación" valor={modelo.resultado} nivel="total" />
        </div>
        <div data-tutorial="contabilidad-303-quedan">
          <LineaModelo etiqueta="Quedan para compensar en periodos posteriores" valor={modelo.a_compensar} />
        </div>
      </Tarjeta>
    </div>

    <div data-tutorial="contabilidad-303-resultado">
      {#if !esCero(modelo.a_ingresar)}
        <Resultado etiqueta="A ingresar" tono="ingresar" valor={modelo.a_ingresar} detalle={nombrePeriodo(modelo.periodo)} />
      {:else if !esCero(modelo.a_devolver)}
        <Resultado etiqueta="A devolver" tono="favor" valor={modelo.a_devolver} detalle="Solicitud de devolución en el último periodo" />
      {:else if Number(modelo.resultado) < 0}
        <Resultado etiqueta="A compensar" tono="favor" valor={modelo.a_compensar} detalle="Se arrastra al periodo siguiente" />
      {:else}
        <Resultado etiqueta="Sin actividad o resultado cero" valor="0" />
      {/if}
    </div>
  {/if}
</div>
