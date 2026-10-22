<script lang="ts">
  import * as api from "../api";
  import type { Modelo111, Modelo115, PeriodoFiscal } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import BotonGuardar from "./BotonGuardar.svelte";
  import { destinoAeat, destinoPdf } from "./exportaciones";
  import LineaModelo from "./LineaModelo.svelte";
  import Resultado from "./Resultado.svelte";
  import Tarjeta from "./Tarjeta.svelte";
  import TablaPerceptores from "./TablaPerceptores.svelte";
  import { nombrePeriodo, textoError } from "./formato";

  let { periodo, onaviso }: { periodo: PeriodoFiscal; onaviso: (texto: string) => void } = $props();

  let m111 = $state<Modelo111 | null>(null);
  let m115 = $state<Modelo115 | null>(null);
  let error = $state<string | null>(null);
  let peticion = 0;

  $effect(() => {
    cargar(periodo);
  });

  async function cargar(p: PeriodoFiscal) {
    const numero = ++peticion;
    try {
      const [a, b] = await Promise.all([api.fiscal.modelo111(p), api.fiscal.modelo115(p)]);
      if (numero !== peticion) return;
      [m111, m115] = [a, b];
      error = null;
    } catch (e) {
      if (numero === peticion) error = textoError(e);
    }
  }
</script>

<div class="flex flex-col gap-4">
  {#if error}
    <p role="alert" class="flex items-center gap-2 rounded-md bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />{error}
    </p>
  {/if}
  <div class="flex flex-wrap items-center gap-3">
    <p class="flex-1 text-[12px] text-texto-2" data-tutorial="contabilidad-retenciones-nota">
      Retenciones que la empresa practica en sus gastos. El epígrafe decide el modelo: alquileres → 115; nóminas → 111
      (trabajo); el resto con retención → 111 (actividades económicas).
    </p>
    <div class="flex gap-2" data-tutorial="contabilidad-retenciones-pdf">
      <BotonGuardar etiqueta="PDF del 111" icono="imprimir" deshabilitado={!m111} destino={() => destinoPdf("modelo_111", periodo)} {onaviso} />
      <BotonGuardar etiqueta="PDF del 115" icono="imprimir" deshabilitado={!m115} destino={() => destinoPdf("modelo_115", periodo)} {onaviso} />
    </div>
    <div class="flex gap-2" data-tutorial="contabilidad-retenciones-aeat">
      <BotonGuardar etiqueta="Fichero del 111" icono="guardar" deshabilitado={!m111} destino={() => destinoAeat("modelo_111", periodo)} {onaviso} />
      <BotonGuardar etiqueta="Fichero del 115" icono="guardar" deshabilitado={!m115} destino={() => destinoAeat("modelo_115", periodo)} {onaviso} />
    </div>
  </div>

  {#if m111 && m115}
    <div class="grid grid-cols-1 gap-4 xl:grid-cols-2">
      <div class="flex flex-col gap-3" data-tutorial="contabilidad-111">
        <Tarjeta titulo="Modelo 111 · Retenciones del trabajo y profesionales" columnas={["Percepciones", "Retenciones"]}>
          <LineaModelo
            etiqueta="Rendimientos del trabajo"
            nota="{m111.trabajo.perceptores} perceptor{m111.trabajo.perceptores === 1 ? '' : 'es'}"
            base={m111.trabajo.base}
            valor={m111.trabajo.retenciones}
          />
          <LineaModelo
            etiqueta="Rendimientos de actividades económicas"
            nota="{m111.actividades.perceptores} perceptor{m111.actividades.perceptores === 1 ? '' : 'es'}"
            base={m111.actividades.base}
            valor={m111.actividades.retenciones}
          />
          <LineaModelo etiqueta="Total retenciones" valor={m111.total_retenciones} nivel="total" />
        </Tarjeta>
        <Resultado
          etiqueta="111 a ingresar"
          tono={Number(m111.a_ingresar) > 0 ? "ingresar" : "neutro"}
          valor={m111.a_ingresar}
          detalle={nombrePeriodo(periodo)}
        />
        <TablaPerceptores perceptores={m111.perceptores} />
      </div>

      <div class="flex flex-col gap-3" data-tutorial="contabilidad-115">
        <Tarjeta titulo="Modelo 115 · Retenciones de arrendamientos" columnas={["Base", "Retenciones"]}>
          <LineaModelo
            etiqueta="Arrendamientos de inmuebles urbanos"
            nota="{m115.arrendamientos.perceptores} arrendador{m115.arrendamientos.perceptores === 1 ? '' : 'es'}"
            base={m115.arrendamientos.base}
            valor={m115.arrendamientos.retenciones}
          />
          <LineaModelo etiqueta="Total retenciones" valor={m115.a_ingresar} nivel="total" />
        </Tarjeta>
        <Resultado
          etiqueta="115 a ingresar"
          tono={Number(m115.a_ingresar) > 0 ? "ingresar" : "neutro"}
          valor={m115.a_ingresar}
          detalle={nombrePeriodo(periodo)}
        />
        <TablaPerceptores perceptores={m115.perceptores} />
      </div>
    </div>
  {/if}
</div>
