<script lang="ts">
  import type { Situacion } from "../tipos";

  // Etiqueta de color de la situación de un documento (tokens --estado-* de app.css).
  const COLOR: Record<Situacion, string> = {
    borrador: "var(--estado-borrador)",
    emitido: "var(--estado-emitida)",
    pendiente: "var(--estado-pendiente)",
    vencido: "var(--estado-vencida)",
    cobrado: "var(--estado-cobrada)",
    anulado: "var(--estado-rectificada)",
    rectificado: "var(--estado-rectificada)",
  };

  let { situacion, texto }: { situacion: Situacion; texto: string } = $props();
</script>

<span class="chip" style:--color={COLOR[situacion]} class:tachado={situacion === "anulado"}>
  <span class="punto" aria-hidden="true"></span>{texto}
</span>

<style>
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
    font-weight: 600;
    white-space: nowrap;
  }
  .punto {
    width: 0.375rem;
    height: 0.375rem;
    border-radius: 999px;
    background: var(--color);
  }
  .tachado {
    text-decoration: line-through;
  }
</style>
