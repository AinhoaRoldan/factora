<script lang="ts">
  import { untrack } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { formatearFechaHora } from "../numeros";
  import type { EnvioAeat, EstadoEnvioFiltro } from "../tipos";
  import "../utilidades/utilidades.css";
  import Segmentado from "../componentes/Segmentado.svelte";
  import { COLOR_TONO, estadoEnvio } from "./envio";

  // «Envíos hechos» a la AEAT (pruebas): los más recientes primero, de 50 en 50 («Ver más») y con
  // filtro por estado. El filtro y la paginación los resuelve la base de datos.

  /** Cambia cuando hay un envío nuevo: vuelve a la primera página. */
  let { recarga = 0 }: { recarga?: number } = $props();

  const POR_PAGINA = 50;
  type Filtro = EstadoEnvioFiltro | "todos";
  const FILTROS: { valor: Filtro; etiqueta: string }[] = [
    { valor: "todos", etiqueta: "Todos" },
    { valor: "correcto", etiqueta: "Correctos" },
    { valor: "parcial", etiqueta: "Parciales" },
    { valor: "rechazado", etiqueta: "Rechazados" },
    { valor: "sin_respuesta", etiqueta: "Sin respuesta" },
  ];

  let filtro = $state<Filtro>("todos");
  let envios = $state<EnvioAeat[]>([]);
  let total = $state(0);
  let cargando = $state(true);
  let cargandoMas = $state(false);
  let error = $state<string | null>(null);
  /** Para descartar la respuesta de una consulta que ya no es la última. */
  let consulta = 0;

  async function pagina(desplazamiento: number) {
    return api.verifactu.buscarEnvios({
      entorno: "pruebas",
      estado: filtro === "todos" ? null : filtro,
      limite: POR_PAGINA,
      desplazamiento,
    });
  }

  async function cargar() {
    const esta = ++consulta;
    try {
      const p = await pagina(0);
      if (esta !== consulta) return;
      envios = p.envios;
      total = p.total;
      error = null;
    } catch (e) {
      if (esta === consulta) error = mensajeError(e);
    } finally {
      if (esta === consulta) cargando = false;
    }
  }

  async function verMas() {
    if (cargandoMas) return;
    cargandoMas = true;
    const esta = consulta;
    try {
      const p = await pagina(envios.length);
      if (esta !== consulta) return;
      const vistos = new Set(envios.map((e) => e.id));
      envios = [...envios, ...p.envios.filter((e) => !vistos.has(e.id))];
      total = p.total;
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cargandoMas = false;
    }
  }

  // Solo cuando llega un envío nuevo (el cambio de filtro recarga por su cuenta).
  $effect(() => {
    recarga;
    untrack(() => cargar());
  });
</script>

<section class="u-tarjeta p-0!" data-tutorial="envio-historial">
  <header class="flex flex-wrap items-center gap-3 px-4 py-3">
    <div>
      <h2 class="u-titulo">Envíos hechos</h2>
      <p class="text-[12px] text-texto-2" role="status" aria-live="polite" data-tutorial="envio-historial-recuento">
        {#if cargando}Cargando…{:else}Los más recientes primero · {envios.length} de {total}{/if}
      </p>
    </div>
    <div class="ml-auto" data-tutorial="envio-historial-filtro">
      <Segmentado etiqueta="Estado del envío" opciones={FILTROS} bind:valor={filtro} oncambio={() => cargar()} />
    </div>
  </header>
  {#if error}
    <p role="alert" class="border-t border-borde px-4 py-2 text-[13px] text-peligro">{error}</p>
  {/if}
  <table class="u-listado border-t border-borde" aria-label="Envíos a la AEAT">
    <colgroup><col class="w-44" /><col class="w-24" /><col class="w-32" /><col class="w-48" /><col /></colgroup>
    <thead><tr><th>Fecha</th><th>Registros</th><th>Estado</th><th>CSV</th><th>Error</th></tr></thead>
    <tbody>
      {#each envios as e (e.id)}
        {@const estado = estadoEnvio(e)}
        <tr>
          <td class="tabular-nums">{formatearFechaHora(e.fecha_hora.slice(0, 19))}</td>
          <td class="tabular-nums">{e.registros}</td>
          <td><span class="estado" style:--color={COLOR_TONO[estado.tono]}><span class="punto" aria-hidden="true"></span>{estado.texto}</span></td>
          <td class="font-mono text-[12px]">{e.csv ?? ""}</td>
          <td class="text-texto-2" title={e.error ?? ""}>{e.error ?? ""}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if !cargando && envios.length === 0}
    <p class="border-t border-borde px-4 py-6 text-center text-[13px] text-texto-2">
      {filtro === "todos" ? "Todavía no has enviado nada a la AEAT." : "Ningún envío tiene este estado."}
    </p>
  {/if}
  {#if envios.length < total}
    <div class="flex justify-center border-t border-borde px-4 py-3">
      <button type="button" class="boton boton-secundario" disabled={cargandoMas} data-tutorial="envio-historial-mas" onclick={verMas}>
        {cargandoMas ? "Cargando…" : `Ver más (${total - envios.length} más)`}
      </button>
    </div>
  {/if}
</section>

<style>
  .estado {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    height: 1.375rem;
    padding: 0 0.5rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--color) 13%, transparent);
    color: var(--color);
    font-size: 12px;
  }
  .punto {
    width: 0.4375rem;
    height: 0.4375rem;
    border-radius: 999px;
    background: var(--color);
  }
</style>
