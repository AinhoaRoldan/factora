<script lang="ts">
  import type { Color } from "../tipos";

  // Muestra de un color de tallas y colores: liso o bicolor con listas, cuadros o estampado.
  let { color, tamano = 18 }: { color: Pick<Color, "principal" | "secundario" | "patron">; tamano?: number } = $props();

  const fondo = $derived.by(() => {
    const p = color.principal || "#FFFFFF";
    const s = color.secundario || p;
    switch (color.patron) {
      case "listas_horizontales":
        return `repeating-linear-gradient(0deg, ${p} 0 3px, ${s} 3px 6px)`;
      case "listas_verticales":
        return `repeating-linear-gradient(90deg, ${p} 0 3px, ${s} 3px 6px)`;
      case "cuadros":
        return `repeating-conic-gradient(${p} 0 25%, ${s} 0 50%) 0 0 / 8px 8px`;
      case "estampado":
        return `radial-gradient(${s} 28%, transparent 30%) 0 0 / 6px 6px, ${p}`;
      default:
        return p;
    }
  });
</script>

<span
  class="inline-block shrink-0 rounded-[3px] border border-borde align-middle"
  style="width: {tamano}px; height: {tamano}px; background: {fondo}"
  aria-hidden="true"
></span>
