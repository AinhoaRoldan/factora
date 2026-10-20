<script lang="ts">
  import * as api from "../api";
  import { errorDe, mensajeError } from "../errores";
  import type { MensajeCorreo } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";

  // Enviar un documento por correo: el backend prepara el mensaje (plantilla del tipo y PDF
  // adjunto) y lo deja en la bandeja de salida; el envío se hace desde la pantalla Correo.

  let {
    id,
    descripcion,
    onhecho,
    oncerrar,
  }: {
    id: number;
    descripcion: string;
    onhecho: (mensaje: MensajeCorreo) => void;
    oncerrar: () => void;
  } = $props();

  let para = $state("");
  let preparando = $state(false);
  let error = $state<string | null>(null);
  let errorPara = $state<string | undefined>();

  async function preparar() {
    if (preparando) return;
    preparando = true;
    error = null;
    errorPara = undefined;
    const destinatarios = para.split(/[,;\s]+/).filter(Boolean);
    try {
      onhecho(await api.correo.enviarDocumento(id, destinatarios.length ? destinatarios : null));
    } catch (e) {
      const fallo = errorDe(e);
      const delCampo = fallo.tipo === "validacion" ? fallo.errores.find((c) => c.campo === "para") : undefined;
      if (delCampo) errorPara = destinatarios.length ? delCampo.mensaje : "El cliente no tiene correo electrónico: escribe la dirección";
      else error = mensajeError(e);
    } finally {
      preparando = false;
    }
  }
</script>

<Dialogo titulo="Enviar por correo" descripcion="Se preparará un mensaje con {descripcion} en PDF en la bandeja de salida." ancho={480} {error} {oncerrar}>
  <Campo id="enviar-para" etiqueta="Para" error={errorPara} ayuda="Déjalo vacío para usar el correo del cliente. Varias direcciones, separadas por comas.">
    <input
      id="enviar-para"
      class="entrada"
      autocomplete="off"
      spellcheck="false"
      bind:value={para}
      aria-invalid={errorPara ? "true" : undefined}
      aria-describedby="enviar-para-mensaje"
      onkeydown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          preparar();
        }
      }}
    />
  </Campo>
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={preparando} onclick={preparar}>
      <Icono nombre="correo" /> {preparando ? "Preparando…" : "Preparar mensaje"} <kbd>Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
