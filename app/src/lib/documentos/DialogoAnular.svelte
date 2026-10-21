<script lang="ts">
  import * as api from "../api";
  import { errorDe, mensajeError } from "../errores";
  import type { Documento } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/DialogoAccion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialAnular } from "./tutorial";

  // Anular una factura o tique emitido: conserva el número y deja de computar. Pide el motivo.

  let {
    id,
    descripcion,
    onhecho,
    oncerrar,
  }: { id: number; descripcion: string; onhecho: (doc: Documento) => void; oncerrar: () => void } = $props();

  usarTutorial(tutorialAnular);

  let motivo = $state("");
  let error = $state<string | null>(null);
  let ocupado = $state(false);

  async function anular() {
    if (ocupado) return;
    ocupado = true;
    error = null;
    try {
      onhecho(await api.documentos.anular(id, motivo));
    } catch (e) {
      const fallo = errorDe(e);
      error = fallo.tipo === "validacion" ? fallo.errores.map((c) => c.mensaje).join(". ") : mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo titulo="Anular {descripcion}" descripcion="Conserva su número pero deja de contar en ventas e impuestos. Si procede de albaranes, estos quedan libres para volver a facturarse." {oncerrar} onaceptar={anular}>
  <Campo id="anular-motivo" etiqueta="Motivo de la anulación" error={error ?? undefined}>
    <textarea
      id="anular-motivo"
      class="entrada"
      rows="3"
      bind:value={motivo}
      aria-invalid={error ? "true" : undefined}
      aria-describedby={error ? "anular-motivo-mensaje" : undefined}
      placeholder="Por ejemplo: emitida por error, cliente equivocado…"
    ></textarea>
  </Campo>
  <p class="mt-3 flex items-start gap-2 text-[12px] text-texto-2">
    <Icono nombre="alerta" tamano={14} clase="mt-px" />
    Para corregir importes o devolver mercancía usa una rectificativa, no la anulación.
  </p>
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-peligro" disabled={ocupado} onclick={anular} data-tutorial="anular-confirmar">
      <Icono nombre="anular" /> {ocupado ? "Anulando…" : "Anular"}
    </button>
  {/snippet}
</Dialogo>
