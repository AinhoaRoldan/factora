<script lang="ts">
  import { errorDe, mensajeError } from "../errores";
  import type { RepresentanteAeat, ResultadoEnvioAeat, ResumenCertificado, VistaPreviaEnvio } from "../tipos";
  import * as api from "../api";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDialogoEnvioAeat } from "./tutorial";

  usarTutorial(tutorialDialogoEnvioAeat);

  // Confirma y hace el envío a la AEAT (solo al entorno de pruebas). La contraseña del
  // certificado solo se pide si no está recordada en el llavero; vive aquí y no se guarda.

  let {
    previa,
    certificado,
    representante = null,
    onenviado,
    oncerrar,
  }: {
    previa: VistaPreviaEnvio;
    certificado: ResumenCertificado;
    /** Quien envía en nombre de la empresa, si tiene representante. */
    representante?: RepresentanteAeat | null;
    onenviado: (resultado: ResultadoEnvioAeat) => void;
    oncerrar: () => void;
  } = $props();

  let clave = $state("");
  let ocupado = $state(false);
  let errorClave = $state<string | undefined>();
  let error = $state<string | null>(null);

  async function enviar() {
    if (ocupado) return;
    ocupado = true;
    errorClave = undefined;
    error = null;
    try {
      onenviado(await api.verifactu.enviar(previa.entorno, certificado.clave_guardada ? null : clave));
    } catch (e) {
      const fallo = errorDe(e);
      const deClave = fallo.tipo === "validacion" ? fallo.errores.find((c) => c.campo === "clave") : undefined;
      if (deClave) errorClave = deClave.mensaje.charAt(0).toUpperCase() + deClave.mensaje.slice(1);
      else error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo
  id="envio-aeat"
  titulo="Enviar a la AEAT (pruebas)"
  descripcion="Entorno de pruebas de la Agencia Tributaria: sin efectos fiscales."
  ancho="max-w-md"
  {error}
  {oncerrar}
  onaceptar={enviar}
  onteclado={(e) => { if (e.key === "Enter" && !e.ctrlKey && (e.target as HTMLElement).tagName === "INPUT") { e.preventDefault(); enviar(); } }}
>
  <dl class="grid grid-cols-[7rem_1fr] gap-y-1 rounded-md bg-fondo px-3 py-2.5 text-[13px]">
    <dt class="text-texto-2">Registros</dt><dd>{previa.registros} {previa.registros === 1 ? "registro" : "registros"}</dd>
    <dt class="text-texto-2">Certificado</dt><dd class="truncate" title={certificado.titular}>{certificado.titular}</dd>
    {#if representante}
      <dt class="text-texto-2">Representante</dt><dd class="truncate" title="{representante.nombre} ({representante.nif})">{representante.nombre} · {representante.nif}</dd>
    {/if}
    <dt class="text-texto-2">Destino</dt><dd class="truncate font-mono text-[12px]" title={previa.url}>{previa.url.replace(/^https:\/\//, "").split("/")[0]}</dd>
  </dl>
  {#if !certificado.clave_guardada}
    <div class="mt-3">
      <Campo id="envio-clave" etiqueta="Contraseña del certificado" error={errorClave}>
        <input id="envio-clave" class="entrada" type="password" autocomplete="off" bind:value={clave}
          aria-invalid={errorClave ? "true" : undefined} aria-describedby={errorClave ? "envio-clave-mensaje" : undefined} />
      </Campo>
    </div>
  {/if}
  <p class="mt-3 text-[12px] text-texto-2">
    Se envían los registros pendientes firmando la conexión con tu certificado. Después la AEAT pide esperar un tiempo antes del
    siguiente envío. Lo que la AEAT ya tiene aceptado no se vuelve a enviar.
  </p>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar} data-tutorial="envio-cancelar">Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={ocupado || (!certificado.clave_guardada && clave === "")} onclick={enviar} data-tutorial="envio-confirmar">
      <Icono nombre="enviar" /> {ocupado ? "Enviando…" : "Enviar"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
