<script lang="ts">
  import { errorDe, mensajeError } from "../errores";
  import Campo from "../componentes/Campo.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDialogoClaveCertificado } from "./tutorial";

  usarTutorial(tutorialDialogoClaveCertificado);

  // Pide la contraseña de un certificado (al importarlo, comprobarlo o recordarla). La
  // contraseña solo vive en este diálogo: se pasa al backend y no se guarda en la interfaz.

  let {
    titulo,
    descripcion,
    textoAceptar,
    ofrecerRecordar = false,
    onaceptar,
    oncerrar,
  }: {
    titulo: string;
    descripcion: string;
    textoAceptar: string;
    /** Mostrar «Recordar la contraseña» (solo si hay llavero del sistema). */
    ofrecerRecordar?: boolean;
    /** Lanza el error del backend si la contraseña no vale. */
    onaceptar: (clave: string, recordar: boolean) => Promise<void>;
    oncerrar: () => void;
  } = $props();

  let clave = $state("");
  let recordar = $state(false);
  let ocupado = $state(false);
  let errorClave = $state<string | undefined>();
  let error = $state<string | null>(null);

  async function aceptar() {
    if (ocupado) return;
    ocupado = true;
    errorClave = undefined;
    error = null;
    try {
      await onaceptar(clave, ofrecerRecordar && recordar);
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

<Dialogo id="clave-certificado" {titulo} {descripcion} ancho="max-w-md" {error} {oncerrar} onaceptar={aceptar}
  onteclado={(e) => { if (e.key === "Enter" && !e.ctrlKey) { e.preventDefault(); aceptar(); } }}>
  <div class="flex flex-col gap-3">
    <Campo id="certificado-clave" etiqueta="Contraseña del certificado" error={errorClave}>
      <input id="certificado-clave" class="entrada" type="password" autocomplete="off" bind:value={clave}
        aria-invalid={errorClave ? "true" : undefined} aria-describedby={errorClave ? "certificado-clave-mensaje" : undefined} />
    </Campo>
    {#if ofrecerRecordar}
      <Casilla id="certificado-recordar" etiqueta="Recordar la contraseña en el llavero del sistema" bind:checked={recordar}
        descripcion="Así no se pide cada vez que se use. Factora no la guarda en sus ficheros." />
    {/if}
  </div>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={ocupado} onclick={aceptar} data-tutorial="certificados-clave-aceptar">
      <Icono nombre="candado" /> {ocupado ? "Comprobando…" : textoAceptar} <kbd>Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
