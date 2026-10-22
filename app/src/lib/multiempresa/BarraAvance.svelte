
<script lang="ts">
  import type { AvanceMultiempresa } from "../tipos";
  import { porcentaje } from "./avance.svelte";

  // Barra de progreso de una operación sobre varias empresas, con la empresa en curso.

  let { avance, texto = "Procesando" }: { avance: AvanceMultiempresa | null; texto?: string } = $props();

  const pct = $derived(porcentaje(avance));
</script>

<div class="flex flex-col gap-1" aria-live="polite" data-tutorial="multiempresa-avance">
  <div class="flex items-baseline justify-between gap-3 text-[12px] text-texto-2">
    <span class="min-w-0 truncate">{texto}{avance?.empresa ? `: ${avance.empresa}` : "…"}</span>
    <span class="shrink-0 tabular-nums">{avance ? `${avance.hecho} de ${avance.total}` : ""}</span>
  </div>
  <div
    role="progressbar"
    aria-label={texto}
    aria-valuemin="0"
    aria-valuemax="100"
    aria-valuenow={pct}
    class="h-2 overflow-hidden rounded-full bg-fondo"
  >
    <div class="h-full rounded-full bg-acento transition-[width] duration-150" style:width="{pct}%"></div>
  </div>
</div>
