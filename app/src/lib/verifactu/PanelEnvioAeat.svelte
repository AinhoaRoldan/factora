<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { formatearFechaHora } from "../numeros";
  import { sesion } from "../sesion.svelte";
  import type { Configuracion, EnvioAeat, RegistroConProblema, ResultadoEnvioAeat, ResumenCertificado, VistaPreviaEnvio } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import DialogoEnvioAeat from "./DialogoEnvioAeat.svelte";
  import DialogoEnvioAutomatico from "./DialogoEnvioAutomatico.svelte";
  import DialogoMensajeAeat from "./DialogoMensajeAeat.svelte";
  import DialogoSubsanar from "./DialogoSubsanar.svelte";
  import BloqueRepresentante from "./BloqueRepresentante.svelte";
  import { certificadoSirvePara, COLOR_TONO, estadoEnvio, estadoRegistro, textoEspera, textoErrorRegistro } from "./envio";
  import { envioAutomatico } from "./envioAutomatico.svelte";

  // Envío de los registros Veri*factu a la AEAT. Solo el entorno de pruebas (preproducción, sin
  // efectos fiscales): el de producción está bloqueado en esta versión.

  let { onenviado }: { onenviado: () => void } = $props();

  const ENTORNO = "pruebas" as const;

  let previa = $state<VistaPreviaEnvio | null>(null);
  let envios = $state<EnvioAeat[]>([]);
  let problemas = $state<RegistroConProblema[]>([]);
  let aSubsanar = $state<RegistroConProblema | null>(null);
  let certificado = $state<ResumenCertificado | null>(null);
  /** El certificado elegido es de la empresa (o de la entidad que representa). */
  let esDeLaEmpresa = $state(true);
  let cargando = $state(true);
  let espera = $state(0);
  let error = $state<string | null>(null);
  let resultado = $state<ResultadoEnvioAeat | null>(null);
  let verMensaje = $state(false);
  let configuracion = $state<Configuracion | null>(null);
  let automatico = $state(false);
  /** Valor que se quiere dar al envío automático, mientras se pide confirmación. */
  let aConfirmar = $state<boolean | null>(null);
  let guardando = $state(false);
  let enviando = $state(false);
  let temporizador: ReturnType<typeof setInterval> | undefined;

  const representante = $derived(configuracion?.representante_aeat ?? null);
  const deQuien = $derived(representante ? "del representante" : "de la empresa");

  const motivoSinEnvio = $derived.by(() => {
    if (!previa) return "";
    if (!certificado) return representante ? "Elige el certificado del representante en Utilidades → Certificados." : "La empresa no tiene certificado: elígelo en Utilidades → Certificados.";
    if (certificado.estado.tipo === "caducado") return `El certificado ${deQuien} está caducado.`;
    if (certificado.estado.tipo === "futuro") return `El certificado ${deQuien} todavía no es válido.`;
    if (!esDeLaEmpresa) {
      return representante
        ? `El certificado no es del representante ${representante.nombre}: la AEAT no aceptaría el envío.`
        : `El certificado no es de ${sesion.empresa?.nombre ?? "la empresa"}: la AEAT no aceptaría el envío.`;
    }
    if (previa.registros === 0) return "No hay registros pendientes de enviar.";
    if (espera > 0) return `La AEAT pide esperar: ${textoEspera(espera)}.`;
    return "";
  });

  onMount(async () => {
    await cargar();
    temporizador = setInterval(() => (espera = Math.max(0, espera - 1)), 1000);
  });
  onDestroy(() => clearInterval(temporizador));

  async function cargar() {
    try {
      previa = await api.verifactu.vistaPreviaEnvio(ENTORNO);
      espera = previa.espera;
      envios = await api.verifactu.envios(ENTORNO);
      problemas = await api.verifactu.conProblemas(ENTORNO);
      configuracion = await api.configuracion.obtener();
      automatico = configuracion.envio_automatico_aeat;
      const huella = configuracion.certificado;
      certificado = huella ? ((await api.certificados.listar()).find((c) => c.huella === huella) ?? null) : null;
      esDeLaEmpresa = !certificado
        ? true
        : configuracion.representante_aeat
          ? certificadoSirvePara(certificado, configuracion.representante_aeat.nif)
          : (await api.certificados.deEmpresa()).some((c) => c.huella === certificado!.huella);
      error = null;
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cargando = false;
    }
  }

  async function terminado(r: ResultadoEnvioAeat) {
    enviando = false;
    resultado = r;
    await cargar();
    onenviado();
  }

  async function subsanado() {
    aSubsanar = null;
    resultado = null;
    await cargar();
    onenviado();
    await envioAutomatico.refrescar();
  }

  /** Se ha guardado (o quitado) el representante: cambia el certificado que hace falta. */
  async function representanteGuardado(nueva: Configuracion) {
    configuracion = nueva;
    await cargar();
    await envioAutomatico.refrescar();
  }

  /** Guarda el nuevo valor del envío automático (ya confirmado). */
  async function guardarAutomatico(valor: boolean) {
    if (!configuracion || guardando) return;
    guardando = true;
    try {
      configuracion = await api.configuracion.actualizar({ ...configuracion, envio_automatico_aeat: valor });
      error = null;
      await envioAutomatico.refrescar();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      automatico = configuracion.envio_automatico_aeat;
      guardando = false;
      aConfirmar = null;
    }
  }

  /** La casilla cambia el valor, pero hasta confirmar se queda como estaba. */
  function cambiarAutomatico() {
    aConfirmar = automatico;
    automatico = !automatico;
  }

  const estadoAuto = $derived.by(() => {
    const d = envioAutomatico.estado?.decision;
    if (!automatico || !d) return "Apagado: los envías tú con el botón de abajo.";
    switch (d.tipo) {
      case "al_dia":
        return "Al día: no hay nada pendiente.";
      case "esperar":
        return `Siguiente envío en ${textoEspera(d.segundos)}.`;
      case "bloqueado":
        return `No puede enviar solo: ${d.motivo}.`;
      case "enviar":
        return "Enviando…";
      default:
        return "";
    }
  });

  const detalle = $derived(resultado?.situaciones.filter((s) => s.estado !== "correcto") ?? []);
</script>

<div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pb-1">
  <p class="flex items-start gap-2 rounded-md border border-borde bg-superficie px-4 py-2.5 text-[13px] text-texto-2" data-tutorial="envio-aviso">
    <Icono nombre="verifactu" clase="mt-px shrink-0" />
    <span>
      Solo se envía al <strong class="text-texto">entorno de pruebas</strong> de la AEAT, que no tiene efectos fiscales. El envío a producción
      no está habilitado en esta versión.
    </span>
  </p>

  {#if error}
    <div role="alert" class="flex items-center gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-4 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />{error}
    </div>
  {/if}

  {#if resultado}
    {@const e = estadoEnvio(resultado.envio)}
    <div
      role="status"
      data-tutorial="envio-resultado"
      class={["flex flex-col gap-1 rounded-md border px-4 py-2.5 text-[13px]", e.tono === "bien" ? "border-estado-cobrada/40 bg-estado-cobrada/10" : "border-peligro/40 bg-peligro-suave"]}
    >
      <p class="flex items-center gap-2 font-medium">
        <Icono nombre={e.tono === "bien" ? "hecho" : "alerta"} />
        Envío {e.texto.toLowerCase()}: {resultado.envio.registros} {resultado.envio.registros === 1 ? "registro" : "registros"}.
        {#if resultado.envio.csv}<span class="font-normal text-texto-2">CSV <span class="seleccionable font-mono">{resultado.envio.csv}</span></span>{/if}
      </p>
      {#if resultado.envio.error}<p class="seleccionable text-peligro">{resultado.envio.error}</p>{/if}
      {#each detalle as s (s.registro_id)}
        <p class="seleccionable text-[12px]">Registro {s.registro_id}: {textoErrorRegistro(s) || "sin detalle"}</p>
      {/each}
    </div>
  {/if}

  <section class="grid grid-cols-4 gap-3" data-tutorial="envio-resumen">
    <div class="u-tarjeta">
      <p class="text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Pendientes</p>
      <p class="mt-1 text-2xl font-semibold tabular-nums">{previa?.registros ?? "–"}</p>
      {#if previa && previa.sin_datos > 0}<p class="text-[11px] text-texto-2">{previa.sin_datos} anteriores a Veri*factu, no se envían</p>{/if}
    </div>
    <div class="u-tarjeta">
      <p class="text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Siguiente envío</p>
      <p class="mt-1 text-[15px] font-medium">{previa ? textoEspera(espera) : "–"}</p>
    </div>
    <div class="u-tarjeta col-span-2 min-w-0">
      <p class="text-[11px] font-semibold tracking-wide text-texto-2 uppercase">Certificado {representante ? "del representante" : "de la empresa"}</p>
      {#if certificado}
        <p class="mt-1 truncate text-[14px] font-medium" title={certificado.titular}>{certificado.titular}</p>
        <p class="text-[12px] text-texto-2">
          Vale hasta el {certificado.valido_hasta.split("-").reverse().join("/")} ·
          {certificado.clave_guardada ? "contraseña recordada" : "se pedirá la contraseña"}
        </p>
      {:else if previa}
        <p class="mt-1 text-[14px] text-peligro">{representante ? `Sin certificado de ${representante.nombre}` : `Sin certificado en ${sesion.empresa?.nombre ?? "la empresa"}`}</p>
        <p class="text-[12px] text-texto-2">Elígelo en Utilidades → Certificados.</p>
      {/if}
    </div>
  </section>

  {#if configuracion}
    <BloqueRepresentante {configuracion} onguardado={representanteGuardado} />
  {/if}

  <section class="u-tarjeta flex items-start gap-4" data-tutorial="envio-automatico">
    <Casilla id="envio-automatico" etiqueta="Enviar automáticamente a la AEAT (pruebas)" bind:checked={automatico} deshabilitado={!configuracion || guardando} oncambio={cambiarAutomatico}
      descripcion="Factora manda solo los registros en cuanto se puede, también con otra empresa abierta o en la lista de «Todas las empresas»: respeta la espera que pide la AEAT, reintenta si falla y marca las incidencias. Necesita el certificado (el de la empresa o el de su representante) con la contraseña recordada." />
    <p class="ml-auto max-w-72 shrink-0 text-right text-[12px] text-texto-2" data-tutorial="envio-automatico-estado">{estadoAuto}</p>
  </section>

  <div class="flex items-center gap-2">
    <button type="button" class="boton boton-secundario" disabled={!previa || previa.registros === 0} onclick={() => (verMensaje = true)} data-tutorial="envio-ver-mensaje">
      <Icono nombre="lista" /> Ver el mensaje
    </button>
    <button type="button" class="boton boton-primario" disabled={cargando || motivoSinEnvio !== ""} title={motivoSinEnvio} onclick={() => (enviando = true)} data-tutorial="envio-enviar">
      <Icono nombre="enviar" /> Enviar a la AEAT (pruebas)
    </button>
    {#if motivoSinEnvio}<p class="text-[12px] text-texto-2" data-tutorial="envio-motivo">{motivoSinEnvio}</p>{/if}
  </div>

  {#if problemas.length > 0}
    <section class="u-tarjeta border-peligro/40 p-0!" data-tutorial="envio-problemas">
      <header class="px-4 py-3">
        <h2 class="u-titulo text-peligro">Registros que la AEAT ha devuelto</h2>
        <p class="text-[12px] text-texto-2">Rechazados o aceptados con errores. Corrígelos y se enviarán de nuevo.</p>
      </header>
      <table class="u-listado border-t border-borde" aria-label="Registros con problemas">
        <colgroup><col class="w-28" /><col class="w-28" /><col class="w-32" /><col /><col class="w-32" /></colgroup>
        <thead><tr><th>Factura</th><th>Registro</th><th>Estado</th><th>Motivo</th><th></th></tr></thead>
        <tbody>
          {#each problemas as p (p.registro.id)}
            {@const estado = estadoRegistro(p.situacion.estado)}
            <tr>
              <td class="font-medium tabular-nums">{p.registro.num_serie}</td>
              <td>{p.registro.tipo === "alta" ? "Alta" : "Anulación"}</td>
              <td><span class="estado" style:--color={COLOR_TONO[estado.tono]}><span class="punto" aria-hidden="true"></span>{estado.texto}</span></td>
              <td class="text-texto-2" title={textoErrorRegistro(p.situacion)}>{textoErrorRegistro(p.situacion)}</td>
              <td class="text-right">
                {#if p.subsanable}
                  <button type="button" class="boton boton-secundario" onclick={() => (aSubsanar = p)} data-tutorial="envio-subsanar">Corregir…</button>
                {:else}
                  <span class="text-[12px] text-texto-2" title="Consúltalo con tu asesor">No se puede</span>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/if}

  <section class="u-tarjeta p-0!" data-tutorial="envio-historial">
    <header class="px-4 py-3">
      <h2 class="u-titulo">Envíos hechos</h2>
      <p class="text-[12px] text-texto-2">Los más recientes primero.</p>
    </header>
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
      <p class="border-t border-borde px-4 py-6 text-center text-[13px] text-texto-2">Todavía no has enviado nada a la AEAT.</p>
    {/if}
  </section>
</div>

{#if aConfirmar !== null && previa}
  <DialogoEnvioAutomatico
    encender={aConfirmar}
    pendientes={previa.registros}
    {guardando}
    onaceptar={() => guardarAutomatico(aConfirmar === true)}
    oncerrar={() => (aConfirmar = null)}
  />
{/if}

{#if aSubsanar}
  <DialogoSubsanar problema={aSubsanar} onsubsanado={subsanado} oncerrar={() => (aSubsanar = null)} />
{/if}
{#if verMensaje && previa}
  <DialogoMensajeAeat {previa} oncerrar={() => (verMensaje = false)} />
{/if}
{#if enviando && previa && certificado}
  <DialogoEnvioAeat {previa} {certificado} {representante} onenviado={terminado} oncerrar={() => (enviando = false)} />
{/if}

<style>
  .estado {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    height: 1.375rem;
    padding: 0 0.5rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--color) 13%, transparent);
    font-size: 12px;
  }
  .punto {
    width: 0.4375rem;
    height: 0.4375rem;
    border-radius: 999px;
    background: var(--color);
  }
</style>
