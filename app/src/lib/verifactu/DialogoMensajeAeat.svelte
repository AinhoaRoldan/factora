<script lang="ts">
  import type { VistaPreviaEnvio } from "../tipos";
  import Dialogo from "../componentes/Dialogo.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDialogoMensajeAeat } from "./tutorial";

  usarTutorial(tutorialDialogoMensajeAeat);
  import { formatearXml } from "./envio";

  // El mensaje XML que se enviaría, con sangría para leerlo. Solo lectura: no envía nada.

  let { previa, oncerrar }: { previa: VistaPreviaEnvio; oncerrar: () => void } = $props();
</script>

<Dialogo id="mensaje-aeat" titulo="Mensaje para la AEAT" subtitulo="{previa.registros} {previa.registros === 1 ? 'registro' : 'registros'}" descripcion="Es lo que se enviaría a {previa.url}. Esta ventana no envía nada." ancho={880} {oncerrar}>
  <pre class="seleccionable max-h-[55vh] overflow-auto rounded-md bg-fondo p-3 font-mono text-[11.5px] leading-[1.5] whitespace-pre-wrap break-all" data-tutorial="mensaje-xml">{formatearXml(previa.xml)}</pre>
  {#snippet pie()}
    <button type="button" class="boton boton-primario" onclick={oncerrar}>Cerrar <kbd>Esc</kbd></button>
  {/snippet}
</Dialogo>
