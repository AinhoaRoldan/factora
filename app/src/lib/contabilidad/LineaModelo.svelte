<script lang="ts">
  import type { Decimal } from "../tipos";
  import { importe, esNegativo } from "./formato";

  // Una línea de un modelo: casilla (si está contrastada), concepto, base opcional e importe.
  let {
    etiqueta,
    valor,
    base,
    casilla,
    nota,
    nivel = "normal",
  }: {
    etiqueta: string;
    valor: Decimal;
    base?: Decimal;
    casilla?: string;
    nota?: string;
    nivel?: "normal" | "subtotal" | "total";
  } = $props();
</script>

<div
  class={[
    "linea grid items-baseline gap-3 px-4 text-[13px]",
    nivel === "normal" && "py-1.5",
    nivel === "subtotal" && "border-t border-borde py-2 font-medium",
    nivel === "total" && "border-t border-borde py-2.5 font-semibold",
  ]}
>
  <span class="text-[11px] whitespace-nowrap tabular-nums text-texto-2">{casilla ?? ""}</span>
  <span class="min-w-0">
    {etiqueta}
    {#if nota}<span class="block text-[11px] font-normal text-texto-2">{nota}</span>{/if}
  </span>
  <span class="text-right tabular-nums text-texto-2">{base !== undefined ? importe(base) : ""}</span>
  <span class={["text-right tabular-nums", esNegativo(valor) && "text-peligro"]}>{importe(valor)}</span>
</div>

<style>
  .linea {
    grid-template-columns: 2.75rem minmax(0, 1fr) 7.5rem 7.5rem;
  }
</style>
