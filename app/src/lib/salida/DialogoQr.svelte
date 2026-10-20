<script lang="ts">
  import type { QrVerifactu } from "../tipos";
  import Dialogo from "../componentes/Dialogo.svelte";

  // Código QR tributario (Veri*factu) de una factura o tique: el que se imprime en el documento.

  let { qr, descripcion, oncerrar }: { qr: QrVerifactu; descripcion: string; oncerrar: () => void } = $props();
</script>

<Dialogo titulo="QR Veri*factu" descripcion="Código QR tributario de {descripcion}." ancho={420} {oncerrar}>
  <div class="flex flex-col items-center gap-3">
    <!-- El QR va siempre en negro sobre blanco, también con el tema oscuro, para poder leerlo. -->
    <div class="qr rounded-md border border-borde bg-white p-2" aria-label="Código QR">{@html qr.svg}</div>
    <label for="qr-url" class="self-start text-[12px] font-medium text-texto-2">Dirección de cotejo en la AEAT</label>
    <input id="qr-url" class="entrada font-mono text-[11px]" readonly value={qr.url} onfocus={(e) => e.currentTarget.select()} />
  </div>
  {#snippet pie()}
    <button type="button" class="boton boton-primario" onclick={oncerrar}>Cerrar <kbd>Esc</kbd></button>
  {/snippet}
</Dialogo>

<style>
  .qr :global(svg) {
    display: block;
    width: 220px;
    height: 220px;
  }
</style>
