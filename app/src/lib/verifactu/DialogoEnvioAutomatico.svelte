<script lang="ts">
  import Dialogo from "../componentes/Dialogo.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDialogoEnvioAutomatico } from "./tutorial";

  // Confirma encender o apagar el envío automático a la AEAT (pruebas).

  usarTutorial(tutorialDialogoEnvioAutomatico);

  let {
    encender,
    pendientes,
    guardando,
    onaceptar,
    oncerrar,
  }: { encender: boolean; pendientes: number; guardando: boolean; onaceptar: () => void; oncerrar: () => void } = $props();
</script>

<Dialogo
  id="envio-automatico-confirmar"
  titulo={encender ? "¿Enviar automáticamente a la AEAT (pruebas)?" : "¿Apagar el envío automático?"}
  ancho="max-w-md"
  {oncerrar}
  {onaceptar}
>
  {#if encender}
    <p class="text-[13px]">
      Se enviarán solos al entorno de pruebas de la AEAT, con el certificado de la empresa, {pendientes}
      {pendientes === 1 ? "registro pendiente" : "registros pendientes"} y todos los que se creen desde ahora.
    </p>
    <p class="mt-2 text-[13px] text-texto-2">En ese entorno no hay efectos fiscales, pero la AEAT recibe los datos de tus facturas.</p>
  {:else}
    <p class="text-[13px]">Los registros nuevos dejarán de enviarse solos a la AEAT. Los pendientes se quedarán esperando hasta que los envíes tú.</p>
  {/if}
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={guardando} onclick={onaceptar}>
      {encender ? "Encender" : "Apagar"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
