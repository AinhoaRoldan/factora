<script lang="ts">
  import { formatearFecha, formatearImporte } from "../numeros";
  import { onMount } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
    import type { ResultadoFicheroDevoluciones } from "../tipos";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialFicheroDevoluciones } from "./tutorial";

  // Fichero de rechazos o devoluciones que da el banco (pain.002 o camt.054). Primero se analiza
  // (sin tocar nada) y se enseña qué recibo corresponde a cada adeudo; después se registran.

  usarTutorial(tutorialFicheroDevoluciones);

  let {
    ruta,
    onregistradas,
    oncerrar,
  }: {
    ruta: string;
    onregistradas: (texto: string) => void;
    oncerrar: () => void;
  } = $props();

  let analisis = $state<ResultadoFicheroDevoluciones | null>(null);
  let error = $state<string | null>(null);
  let ocupado = $state(true);

  const aplicables = $derived(analisis?.lineas.filter((l) => l.aplicable).length ?? 0);

  onMount(async () => {
    try {
      analisis = await api.remesas.importarDevoluciones(ruta, false);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  });

  async function registrar() {
    if (ocupado || aplicables === 0) return;
    ocupado = true;
    error = null;
    try {
      const r = await api.remesas.importarDevoluciones(ruta, true);
      const fuera = r.lineas.length - r.registradas.length;
      onregistradas(
        `Registradas ${r.registradas.length} devoluciones del fichero ${r.identificador}: esos recibos vuelven a estar pendientes.` +
          (fuera > 0 ? ` ${fuera} adeudos del fichero no se han registrado.` : ""),
      );
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo titulo="Devoluciones del banco" descripcion={ruta} ancho={760} {error} {oncerrar}>
  {#if !analisis}
    <p class="py-6 text-center text-[13px] text-texto-2">{ocupado ? "Leyendo el fichero…" : "No se ha podido leer el fichero."}</p>
  {:else}
    <p class="mb-3 text-[13px]">
      Fichero <strong>{analisis.formato}</strong> · {analisis.identificador} · {formatearFecha(analisis.fecha)} ·
      <span class="tabular-nums">{analisis.lineas.length}</span> adeudos, <span class="tabular-nums">{aplicables}</span> se pueden registrar.
    </p>
    <div class="max-h-80 overflow-y-auto rounded-md border border-borde" data-tutorial="recibos-fichero-lineas">
      <table class="u-listado" aria-label="Adeudos del fichero">
        <colgroup><col class="w-28" /><col /><col class="w-24" /><col class="w-56" /><col class="w-9" /></colgroup>
        <thead>
          <tr><th>Recibo</th><th>Cliente y remesa</th><th class="text-right!">Importe</th><th>Motivo</th><th></th></tr>
        </thead>
        <tbody>
          {#each analisis.lineas as l, i (i)}
            <tr>
              <td class="font-mono text-[12px]">{l.referencia || "—"}</td>
              <td>
                {#if l.aviso}
                  <span class="text-texto-2">{l.aviso}</span>
                {:else}
                  {l.cliente} <span class="text-texto-2">· {l.remesa}</span>
                {/if}
              </td>
              <td class="text-right tabular-nums">{l.importe ? formatearImporte(l.importe) : "—"}</td>
              <td title={l.descripcion}>{l.motivo} · {l.descripcion}{l.clase === "rechazo" ? " (rechazo)" : ""}</td>
              <td>
                {#if l.aplicable}
                  <Icono nombre="hecho" tamano={14} clase="text-estado-cobrada" />
                {:else}
                  <Icono nombre="alerta" tamano={14} clase="text-texto-2" />
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar</button>
    <button type="button" class="boton boton-primario" disabled={ocupado || aplicables === 0} onclick={registrar} data-tutorial="recibos-fichero-registrar">
      {ocupado && analisis ? "Registrando…" : `Registrar ${aplicables} devoluciones`}
    </button>
  {/snippet}
</Dialogo>
