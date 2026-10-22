<script lang="ts">
  import { formatearFechaHora, formatearTamano } from "../numeros";
  import { onDestroy, onMount, tick } from "svelte";
  import * as api from "../api";
  import { esEditable } from "../acciones";
  import { avisos } from "../avisos.svelte";
  import { errorDe, mensajeError } from "../errores";
    import type { EstadoMensaje, MensajeCorreo } from "../tipos";
  import BarraAtajos from "../componentes/BarraAtajos.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import DialogoConfiguracionCorreo from "./DialogoConfiguracionCorreo.svelte";
  import DialogoPlantillasCorreo from "./DialogoPlantillasCorreo.svelte";
  import DialogoRedactar from "./DialogoRedactar.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialCorreo } from "./tutorial";

  // Administrador de correo de FactuCont: bandeja de salida (pendientes, enviados y con error),
  // mensajes libres, envío de los pendientes, configuración y plantillas por tipo de documento.

  const ESTADOS: Record<EstadoMensaje, { texto: string; color: string }> = {
    pendiente: { texto: "Pendiente", color: "var(--estado-pendiente)" },
    enviado: { texto: "Enviado", color: "var(--estado-cobrada)" },
    error: { texto: "Error", color: "var(--estado-vencida)" },
  };

  let filtro = $state<EstadoMensaje | "">("");
  /** Buscador por destinatario (para o copia) y asunto; lo resuelve el backend. */
  let texto = $state("");
  let temporizador: ReturnType<typeof setTimeout> | undefined;
  let mensajes = $state<MensajeCorreo[]>([]);
  let seleccionado = $state<number | null>(null);
  let cargando = $state(true);
  let error = $state<string | null>(null);
  let enviando = $state(false);
  let dialogo = $state<"redactar" | "configurar" | "plantillas" | "borrar" | null>(null);
  let tabla = $state<HTMLTableElement>();

  usarTutorial(tutorialCorreo);

  const indice = $derived(mensajes.findIndex((m) => m.id === seleccionado));
  const actual = $derived(indice >= 0 ? mensajes[indice] : null);
  const porEnviar = $derived(mensajes.filter((m) => m.estado !== "enviado").length);

  onMount(async () => {
    await cargar();
    tabla?.focus();
  });
  onDestroy(() => clearTimeout(temporizador));

  /** Tras teclear en el buscador, espera un instante antes de consultar. */
  function buscar() {
    clearTimeout(temporizador);
    temporizador = setTimeout(() => cargar(), 250);
  }

  async function cargar(elegir: number | null = seleccionado) {
    try {
      clearTimeout(temporizador);
      mensajes = await api.correo.mensajes(filtro || null, texto.trim() || null);
      error = null;
      seleccionado = mensajes.some((m) => m.id === elegir) ? elegir : (mensajes[0]?.id ?? null);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cargando = false;
    }
  }

  async function enviarPendientes() {
    if (enviando) return;
    enviando = true;
    try {
      const r = await api.correo.enviarPendientes();
      avisos.avisar(
        r.fallidos.length
          ? `Enviados ${r.enviados}; ${r.fallidos.length} con error (mira el detalle de cada uno)`
          : r.enviados === 1
            ? "Enviado 1 mensaje"
            : `Enviados ${r.enviados} mensajes`,
        5000,
      );
      error = null;
      await cargar();
    } catch (e) {
      // Un error de validación aquí es de la configuración (remitente, servidor o carpeta).
      error = errorDe(e).tipo === "validacion" ? `${mensajeError(e)}. Revisa la configuración del correo.` : mensajeError(e);
    } finally {
      enviando = false;
    }
  }

  async function borrar() {
    if (!actual) return;
    const vecino = mensajes[indice + 1] ?? mensajes[indice - 1] ?? null;
    try {
      await api.correo.borrar(actual.id);
      dialogo = null;
      avisos.avisar("Mensaje borrado");
      await cargar(vecino?.id ?? null);
      tabla?.focus();
    } catch (e) {
      dialogo = null;
      error = mensajeError(e);
    }
  }

  async function cerrarDialogo(recargar = false) {
    dialogo = null;
    if (recargar) await cargar();
    await tick();
    tabla?.focus();
  }

  function seleccionar(i: number) {
    if (mensajes.length === 0) return;
    seleccionado = mensajes[Math.max(0, Math.min(mensajes.length - 1, i))].id;
    tick().then(() => document.getElementById(`mensaje-${seleccionado}`)?.scrollIntoView({ block: "nearest" }));
  }

  function teclado(e: KeyboardEvent) {
    if (dialogo || e.defaultPrevented || esEditable(e.target)) return;
    if (e.target instanceof HTMLElement && e.target.closest("button, [role=radiogroup]") && e.key !== "Insert" && e.key !== "F5") return;
    switch (e.key) {
      case "Insert":
        dialogo = "redactar";
        break;
      case "F5":
        enviarPendientes();
        break;
      case "ArrowDown":
        seleccionar(indice + 1);
        break;
      case "ArrowUp":
        seleccionar(indice - 1);
        break;
      case "Delete":
        if (!actual) return;
        dialogo = "borrar";
        break;
      default:
        return;
    }
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col gap-3 px-6 pt-5 pb-4">
  <header class="flex items-center gap-3">
    <h1 class="text-xl font-semibold tracking-tight">Correo</h1>
    <div class="ml-auto flex items-center gap-2">
      <button type="button" class="boton boton-secundario" data-tutorial="correo-plantillas" onclick={() => (dialogo = "plantillas")}><Icono nombre="formatos" /> Plantillas</button>
      <button type="button" class="boton boton-secundario" data-tutorial="correo-configuracion" onclick={() => (dialogo = "configurar")}><Icono nombre="configuracion" /> Configuración</button>
      <button type="button" class="boton boton-secundario" title="Nuevo mensaje (Ins)" data-tutorial="correo-redactar" onclick={() => (dialogo = "redactar")}><Icono nombre="mas" /> Redactar</button>
      <button type="button" class="boton boton-primario" disabled={enviando} title="Enviar pendientes (F5)" data-tutorial="correo-enviar" onclick={enviarPendientes}>
        <Icono nombre="enviar" /> {enviando ? "Enviando…" : "Enviar pendientes"}
      </button>
    </div>
  </header>

  <div class="flex items-center gap-3">
    <div data-tutorial="correo-bandeja">
      <Segmentado
        etiqueta="Bandeja"
        opciones={[
          { valor: "", etiqueta: "Todos" },
          { valor: "pendiente", etiqueta: "Pendientes" },
          { valor: "enviado", etiqueta: "Enviados" },
          { valor: "error", etiqueta: "Con error" },
        ]}
        bind:valor={filtro}
        oncambio={() => cargar()}
      />
    </div>
    <div class="relative w-64" data-tutorial="correo-buscar">
      <label for="correo-buscar" class="sr-only">Buscar por destinatario o asunto</label>
      <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-texto-2" />
      <input
        id="correo-buscar"
        bind:value={texto}
        oninput={buscar}
        type="search"
        autocomplete="off"
        spellcheck="false"
        placeholder="Destinatario o asunto"
        class="entrada pl-8"
      />
    </div>
    <p class="ml-auto text-[12px] text-texto-2" role="status" aria-live="polite" data-tutorial="correo-recuento">
      {#if !cargando}{mensajes.length} {mensajes.length === 1 ? "mensaje" : "mensajes"}{porEnviar ? ` · ${porEnviar} por enviar` : ""}{/if}
    </p>
  </div>

  {#if error}
    <div role="alert" class="flex items-center gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />
      {error}
    </div>
  {/if}

  <div class="flex min-h-0 flex-1 gap-4">
    <div class="flex min-w-0 flex-[3] flex-col overflow-hidden rounded-lg border border-borde bg-superficie" data-tutorial="correo-mensajes">
      <div class="min-h-0 flex-1 overflow-auto">
        <table
          bind:this={tabla}
          role="grid"
          aria-label="Mensajes"
          aria-activedescendant={seleccionado !== null ? `mensaje-${seleccionado}` : undefined}
          tabindex="0"
          class="tabla w-full table-fixed border-separate border-spacing-0 text-[13px]"
        >
          <colgroup><col class="w-32" /><col class="w-52" /><col /><col class="w-10" /><col class="w-40" /></colgroup>
          <thead>
            <tr><th scope="col">Estado</th><th scope="col">Para</th><th scope="col">Asunto</th><th scope="col" title="Adjuntos"><Icono nombre="adjunto" tamano={13} /></th><th scope="col">Fecha</th></tr>
          </thead>
          <tbody>
            {#each mensajes as m (m.id)}
              <tr id="mensaje-{m.id}" aria-selected={m.id === seleccionado} onclick={() => (seleccionado = m.id)}>
                <td><span class="chip" style:--color={ESTADOS[m.estado].color}><span class="punto"></span>{ESTADOS[m.estado].texto}</span></td>
                <td>{m.para.join(", ")}</td>
                <td class="font-medium">{m.asunto}</td>
                <td class="text-center text-texto-2">{m.adjuntos.length || ""}</td>
                <td class="tabular-nums text-texto-2">{formatearFechaHora(m.enviado ?? m.creado)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if !cargando && mensajes.length === 0}
          <div class="flex flex-col items-center px-6 py-16 text-center text-texto-2">
            <Icono nombre="correo" tamano={22} />
            {#if texto.trim()}
              <p class="mt-2 font-medium text-texto">Ningún mensaje coincide con «{texto.trim()}»</p>
              <p class="mt-1 text-[13px]">Se busca en los destinatarios (para y copia) y en el asunto.</p>
            {:else}
              <p class="mt-2 font-medium text-texto">La bandeja está vacía</p>
              <p class="mt-1 text-[13px]">Envía un documento desde su pantalla (Salida → Enviar por correo) o redacta un mensaje.</p>
            {/if}
          </div>
        {/if}
      </div>
    </div>

    <aside class="flex min-w-0 flex-[2] flex-col overflow-hidden rounded-lg border border-borde bg-superficie" aria-label="Mensaje seleccionado" data-tutorial="correo-detalle">
      {#if actual}
        <div class="flex flex-col gap-1 border-b border-borde px-4 py-3 text-[13px]">
          <p class="text-[15px] font-semibold">{actual.asunto}</p>
          <p><span class="text-texto-2">Para:</span> {actual.para.join(", ")}</p>
          {#if actual.cc.length}<p><span class="text-texto-2">CC:</span> {actual.cc.join(", ")}</p>{/if}
          <p class="text-texto-2">
            Creado {formatearFechaHora(actual.creado)}{#if actual.enviado}{` · enviado ${formatearFechaHora(actual.enviado)}`}{/if}
          </p>
        </div>
        {#if actual.estado === "error" && actual.error}
          <div role="alert" class="flex items-start gap-2 border-b border-borde bg-peligro-suave px-4 py-2 text-[12px] text-peligro">
            <Icono nombre="alerta" clase="mt-px" /> <span>{actual.error}</span>
          </div>
        {/if}
        <div class="min-h-0 flex-1 overflow-auto px-4 py-3 text-[13px] leading-5 whitespace-pre-wrap">{actual.cuerpo}</div>
        {#if actual.adjuntos.length}
          <ul class="flex flex-wrap gap-2 border-t border-borde px-4 py-2.5" aria-label="Adjuntos">
            {#each actual.adjuntos as a (a.nombre)}
              <li class="flex items-center gap-1.5 rounded-md border border-borde bg-fondo px-2 py-1 text-[12px]">
                <Icono nombre="adjunto" tamano={14} clase="text-texto-2" /> {a.nombre} <span class="text-texto-2">{formatearTamano(a.tamano)}</span>
              </li>
            {/each}
          </ul>
        {/if}
        <div class="flex justify-end border-t border-borde px-4 py-2">
          <button type="button" class="boton boton-secundario" title="Borrar (Supr)" data-tutorial="correo-borrar" onclick={() => (dialogo = "borrar")}><Icono nombre="borrar" /> Borrar</button>
        </div>
      {:else}
        <div class="flex flex-1 items-center justify-center p-6 text-[13px] text-texto-2">Ningún mensaje seleccionado.</div>
      {/if}
    </aside>
  </div>
</div>

<BarraAtajos
  atajos={[
    { teclas: ["Ins"], accion: "Redactar" },
    { teclas: ["F5"], accion: "Enviar pendientes" },
    { teclas: ["Supr"], accion: "Borrar" },
  ]}
/>

{#if dialogo === "redactar"}
  <DialogoRedactar
    oncerrar={() => cerrarDialogo()}
    onhecho={async (m) => {
      avisos.avisar("Mensaje en la bandeja de salida");
      dialogo = null;
      filtro = "";
      await cargar(m.id);
      tabla?.focus();
    }}
  />
{/if}

{#if dialogo === "configurar"}
  <DialogoConfiguracionCorreo
    oncerrar={() => cerrarDialogo()}
    onhecho={() => {
      avisos.avisar("Configuración del correo guardada");
      cerrarDialogo();
    }}
  />
{/if}

{#if dialogo === "plantillas"}
  <DialogoPlantillasCorreo oncerrar={() => cerrarDialogo()} />
{/if}

{#if dialogo === "borrar" && actual}
  <Confirmacion
    titulo="¿Borrar el mensaje?"
    mensaje="Se borrará el mensaje «{actual.asunto}» para {actual.para.join(', ')}."
    textoConfirmar="Borrar"
    onconfirmar={borrar}
    oncancelar={() => cerrarDialogo()}
  />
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
  .tabla td {
    height: 2.25rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tabla tbody tr[aria-selected="true"] td {
    background: var(--acento-suave);
  }
  .tabla:focus {
    outline: none;
  }
  .tabla:focus tbody tr[aria-selected="true"] td:first-child {
    box-shadow: inset 3px 0 0 var(--acento);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    height: 1.375rem;
    padding: 0 0.5rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--color) 13%, transparent);
    color: var(--color);
    font-size: 12px;
    font-weight: 500;
  }
  .punto {
    width: 0.375rem;
    height: 0.375rem;
    border-radius: 999px;
    background: currentColor;
  }
</style>
