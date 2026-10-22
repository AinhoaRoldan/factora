
<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { formatearFechaHora } from "../numeros";
  import { mensajeError } from "../errores";
  import type { AjustesCopias, FrecuenciaCopia, InformeCopiaMasiva } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";
  import BarraAvance from "../multiempresa/BarraAvance.svelte";
  import { seguirAvance } from "../multiempresa/avance.svelte";

  // Copias automáticas de todas las empresas: ajuste global (no es de una empresa) que cumple el
  // programa mientras está abierto. Solo se podan las copias programadas; las manuales y las de
  // archivar un ejercicio no se tocan nunca.

  let { oncopiada }: { oncopiada?: (informe: InformeCopiaMasiva) => void } = $props();

  const FRECUENCIAS: { valor: FrecuenciaCopia; etiqueta: string }[] = [
    { valor: "diaria", etiqueta: "Cada día" },
    { valor: "semanal", etiqueta: "Cada semana" },
  ];
  const HORAS = Array.from({ length: 24 }, (_, h) => ({ valor: h, etiqueta: `${String(h).padStart(2, "0")}:00` }));
  const CONSERVAR = [1, 2, 3, 5, 7, 10, 14, 30, 60, 90, 180, 365].map((n) => ({ valor: n, etiqueta: n === 1 ? "1 copia" : `${n} copias` }));

  const avance = seguirAvance("copias");

  let ajustes = $state<AjustesCopias | null>(null);
  let guardado = $state("");
  let error = $state<string | null>(null);
  let aviso = $state<string | null>(null);
  let ocupado = $state(false);

  const cambiado = $derived(ajustes !== null && JSON.stringify(ajustes) !== guardado);

  onMount(async () => {
    try {
      mostrar(await api.multiempresa.ajustesCopias());
    } catch (e) {
      error = mensajeError(e);
    }
  });

  function mostrar(a: AjustesCopias) {
    ajustes = a;
    guardado = JSON.stringify(a);
  }

  async function guardar() {
    if (!ajustes || ocupado) return;
    error = aviso = null;
    try {
      mostrar(await api.multiempresa.guardarAjustesCopias(ajustes));
      aviso = ajustes?.activadas
        ? "Copias automáticas activadas. Se hacen mientras Factora está abierto."
        : "Copias automáticas desactivadas.";
    } catch (e) {
      error = mensajeError(e);
    }
  }

  async function ahora() {
    if (ocupado) return;
    ocupado = true;
    error = aviso = null;
    avance.reiniciar();
    try {
      const informe = await api.multiempresa.ejecutarCopiaProgramada();
      aviso = `Copia programada hecha: ${informe.correctas} empresas${informe.fallidas ? `, ${informe.fallidas} con error` : ""}${
        informe.podadas.length ? `; se han borrado ${informe.podadas.length} programadas antiguas` : ""
      }.`;
      mostrar(await api.multiempresa.ajustesCopias());
      oncopiada?.(informe);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<section class="u-tarjeta flex flex-col gap-4" data-tutorial="utilidades-programadas">
  <div class="flex items-center gap-4">
    <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="calendario" tamano={20} /></div>
    <div class="min-w-0">
      <h2 class="u-titulo">Copias automáticas</h2>
      <p class="u-texto">
        Factora copia solo todas las empresas mientras está abierto, a partir de la hora que elijas. Es un ajuste general,
        no de una empresa.
      </p>
    </div>
  </div>

  {#if ajustes}
    <div class="flex flex-wrap items-end gap-x-6 gap-y-3">
      <div data-tutorial="utilidades-programadas-activar">
        <Casilla id="programadas-activadas" etiqueta="Hacer copias automáticas" bind:checked={ajustes.activadas} />
      </div>
      <div class="flex flex-col gap-1" data-tutorial="utilidades-programadas-frecuencia">
        <span class="text-[12px] font-medium text-texto-2">Cuándo</span>
        <Segmentado etiqueta="Frecuencia de las copias automáticas" opciones={FRECUENCIAS} bind:valor={ajustes.frecuencia} />
      </div>
      <Campo id="programadas-hora" etiqueta="No antes de las" clase="w-28">
        <Selector id="programadas-hora" opciones={HORAS} bind:valor={ajustes.hora} />
      </Campo>
      <Campo id="programadas-conservar" etiqueta="Conservar de cada empresa" clase="w-40">
        <div data-tutorial="utilidades-programadas-conservar">
          <Selector id="programadas-conservar" opciones={CONSERVAR} bind:valor={ajustes.conservar} />
        </div>
      </Campo>
      <button type="button" class="boton boton-primario" disabled={!cambiado || ocupado} onclick={guardar} data-tutorial="utilidades-programadas-guardar">
        Guardar
      </button>
    </div>

    <p class="text-[12px] text-texto-2" data-tutorial="utilidades-programadas-estado">
      {#if ajustes.ultima}
        Última vez: {formatearFechaHora(ajustes.ultima)} · {ajustes.ultima_correctas} empresas copiadas{ajustes.ultima_fallidas ? `, ${ajustes.ultima_fallidas} con error` : ""}.
      {:else}
        Todavía no se ha hecho ninguna copia automática.
      {/if}
      Al pasar de las que se conservan se borran las programadas más antiguas de cada empresa; las copias hechas a mano y las de
      archivar un ejercicio no se borran nunca.
    </p>

    <div class="flex items-center gap-3">
      <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={ahora} data-tutorial="utilidades-programadas-ahora">
        <Icono nombre="guardar" /> {ocupado ? "Copiando…" : "Hacer la copia programada ahora"}
      </button>
      <span class="text-[12px] text-texto-2">Sirve para probar los ajustes; también poda las programadas antiguas.</span>
    </div>
    {#if ocupado}<BarraAvance avance={avance.actual} texto="Copiando" />{/if}
  {/if}

  {#if aviso}
    <p role="status" class="u-resultado u-ok"><Icono nombre="hecho" clase="mt-px text-estado-cobrada" /><span class="min-w-0">{aviso}</span></p>
  {/if}
  {#if error}
    <p role="alert" class="u-resultado u-error"><Icono nombre="alerta" clase="mt-px" /><span class="seleccionable min-w-0 break-all">{error}</span></p>
  {/if}
</section>
