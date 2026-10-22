<script lang="ts">
  import { formatearFecha } from "../numeros";
  import { onMount } from "svelte";
  import * as api from "../api";
  import { elegirDestinoCopia } from "../dialogos";
  import { mensajeError } from "../errores";
    import type { EstadoEjercicios } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import DialogoCierreVarias from "./DialogoCierreVarias.svelte";

  // Otros → Suprimir un ejercicio. **Diferencia intencionada**: Factora no borra documentos
  // (obligación de conservar las facturas); archiva el ejercicio con una copia y lo cierra.

  let estado = $state<EstadoEjercicios | null>(null);
  let nuevoEnCurso = $state(0);
  let resultado = $state<{ ok: boolean; texto: string } | null>(null);
  let aArchivar = $state<number | null>(null);
  let destino = $state<string | null>(null);
  let archivando = $state(false);
  let errorArchivo = $state<string | null>(null);
  let cerrandoVarias = $state(false);

  const anios = $derived.by(() => {
    if (!estado) return [];
    const todos = new Set([...estado.con_documentos, ...estado.cerrados.map((c) => c.ejercicio), estado.en_curso]);
    return [...todos].sort((a, b) => b - a);
  });
  const opcionesEnCurso = $derived.by(() => {
    if (!estado) return [];
    const cerrados = new Set(estado.cerrados.map((c) => c.ejercicio));
    const candidatos = new Set([estado.en_curso + 1, estado.en_curso, estado.en_curso - 1, ...estado.con_documentos]);
    return [...candidatos].filter((a) => !cerrados.has(a)).sort((a, b) => b - a).map((a) => ({ valor: a, etiqueta: String(a) }));
  });

  onMount(cargar);

  async function cargar() {
    try {
      estado = await api.utilidades.ejercicios();
      nuevoEnCurso = estado.en_curso;
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
  }

  async function cambiarEnCurso() {
    try {
      const empresa = await api.utilidades.cambiarEjercicio(nuevoEnCurso);
      resultado = { ok: true, texto: `El ejercicio en curso es ahora ${empresa.ejercicio}.` };
      await cargar();
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
  }

  async function elegirDestino() {
    if (aArchivar === null) return;
    const elegido = await elegirDestinoCopia(`ejercicio-${aArchivar}.factora`);
    if (elegido) destino = elegido;
  }

  async function archivar() {
    if (aArchivar === null || archivando) return;
    archivando = true;
    errorArchivo = null;
    try {
      const cierre = await api.utilidades.archivarEjercicio(aArchivar, destino);
      aArchivar = null;
      resultado = { ok: true, texto: `Ejercicio ${cierre.ejercicio} archivado. Copia en ${cierre.copia}.` };
      await cargar();
    } catch (e) {
      errorArchivo = mensajeError(e);
    } finally {
      archivando = false;
    }
  }
</script>

<div class="flex max-w-4xl flex-col gap-4">
  {#if estado}
    <section class="u-tarjeta flex items-end gap-4" data-tutorial="utilidades-ejercicio-curso">
      <div class="min-w-0 flex-1">
        <h2 class="u-titulo">Ejercicio en curso: <span class="tabular-nums">{estado.en_curso}</span></h2>
        <p class="u-texto">Es el año que proponen los documentos nuevos. Cámbialo al empezar el año; un ejercicio archivado no puede ser el ejercicio en curso.</p>
      </div>
      <Campo id="ejercicio-en-curso" etiqueta="Nuevo ejercicio" clase="w-40 shrink-0">
        <Selector id="ejercicio-en-curso" opciones={opcionesEnCurso} bind:valor={nuevoEnCurso} />
      </Campo>
      <button type="button" class="boton boton-secundario shrink-0" disabled={nuevoEnCurso === estado.en_curso} onclick={cambiarEnCurso} data-tutorial="utilidades-cambiar-ejercicio">
        Cambiar
      </button>
    </section>

    {#if resultado}
      <p role="status" class={["u-resultado", resultado.ok ? "u-ok" : "u-error"]}>
        <Icono nombre={resultado.ok ? "hecho" : "alerta"} clase={["mt-px", resultado.ok && "text-estado-cobrada"].filter(Boolean).join(" ")} />
        <span class="seleccionable min-w-0 break-all">{resultado.texto}</span>
      </p>
    {/if}

    <section class="u-tarjeta p-0!" data-tutorial="utilidades-archivar">
      <header class="px-4 py-3">
        <h2 class="u-titulo">Archivar un ejercicio</h2>
        <p class="u-texto">
          Guarda una copia de seguridad del ejercicio y lo cierra: sus documentos se pueden consultar e imprimir, y sus
          cobros marcar, pero ya no se pueden crear, modificar ni borrar. A diferencia de «Suprimir un ejercicio» de
          FactuCont, no se borra nada: las facturas deben conservarse al menos 4 años (6 según el Código de Comercio).
        </p>
      </header>
      <table class="u-listado border-t border-borde" aria-label="Ejercicios">
        <colgroup><col class="w-28" /><col class="w-60" /><col /><col class="w-36" /></colgroup>
        <thead><tr><th>Ejercicio</th><th>Estado</th><th>Copia</th><th></th></tr></thead>
        <tbody>
          {#each anios as anio (anio)}
            {@const cierre = estado.cerrados.find((c) => c.ejercicio === anio)}
            <tr>
              <td class="font-medium tabular-nums">{anio}</td>
              <td>
                {#if cierre}
                  <span class="inline-flex items-center gap-1.5 text-texto-2"><Icono nombre="candado" tamano={14} /> Archivado el {formatearFecha(cierre.fecha)}</span>
                {:else if anio === estado.en_curso}
                  <span class="text-acento">En curso</span>
                {:else}
                  <span>Abierto</span>
                {/if}
              </td>
              <td class="text-texto-2" title={cierre?.copia}>{cierre?.copia.split(/[\\/]/).pop() ?? ""}</td>
              <td class="text-right">
                {#if !cierre && anio < estado.en_curso}
                  <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" data-tutorial="utilidades-archivar-boton"
                    onclick={() => { aArchivar = anio; destino = null; errorArchivo = null; }}>
                    <Icono nombre="archivar" tamano={14} /> Archivar…
                  </button>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>

    <section class="u-tarjeta flex items-center gap-4" data-tutorial="utilidades-cerrar-varias">
      <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="empresa" tamano={20} /></div>
      <div class="min-w-0">
        <h2 class="u-titulo">Cerrar el ejercicio en varias empresas</h2>
        <p class="u-texto">
          Para una gestoría: elige un año y las empresas en las que archivarlo. Ves antes qué pasaría con cada una, haces copia
          de todas y recibes un informe por empresa.
        </p>
      </div>
      <button type="button" class="boton boton-secundario ml-auto shrink-0" onclick={() => (cerrandoVarias = true)} data-tutorial="utilidades-cerrar-varias-boton">
        <Icono nombre="archivar" /> Cerrar en varias…
      </button>
    </section>
  {/if}
</div>

{#if cerrandoVarias}
  <DialogoCierreVarias oncerrar={() => (cerrandoVarias = false)} onhecho={cargar} />
{/if}

{#if aArchivar !== null}
  <Dialogo id="archivar" titulo="Archivar el ejercicio {aArchivar}" ancho="max-w-lg" oncerrar={() => (aArchivar = null)}
    onteclado={(e) => { if (e.key === "Enter" && e.ctrlKey) { e.preventDefault(); archivar(); } }}>
    <p class="text-[13px]">
      Se hará una copia de seguridad de la empresa marcada como archivo de {aArchivar} y el ejercicio quedará cerrado.
      No se borra ningún documento ni cambian las existencias.
    </p>
    <div class="mt-4 flex items-end gap-2">
      <Campo id="archivar-destino" etiqueta="Copia del ejercicio" clase="min-w-0 flex-1">
        <input id="archivar-destino" class="entrada text-texto-2" readonly value={destino ?? "Carpeta de copias (nombre automático)"} />
      </Campo>
      <button type="button" class="boton boton-secundario" onclick={elegirDestino} data-tutorial="utilidades-archivar-elegir"><Icono nombre="carpeta" /> Elegir…</button>
    </div>
    {#if errorArchivo}
      <p role="alert" class="mt-3 flex items-start gap-2 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px" />{errorArchivo}</p>
    {/if}
    {#snippet pie()}
      <button type="button" class="boton boton-secundario" onclick={() => (aArchivar = null)} data-tutorial="utilidades-archivar-cancelar">Cancelar <kbd>Esc</kbd></button>
      <button type="button" class="boton boton-primario" disabled={archivando} onclick={archivar} data-tutorial="utilidades-archivar-confirmar">
        <Icono nombre="archivar" /> {archivando ? "Archivando…" : "Archivar"} <kbd>Ctrl+Intro</kbd>
      </button>
    {/snippet}
  </Dialogo>
{/if}
