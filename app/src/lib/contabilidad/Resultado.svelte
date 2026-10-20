<script lang="ts">
  import type { Decimal } from "../tipos";
  import { importe } from "./formato";

  // Recuadro con el resultado final de una liquidación.
  let {
    etiqueta,
    valor,
    tono = "neutro",
    detalle,
  }: { etiqueta: string; valor: Decimal; tono?: "ingresar" | "favor" | "neutro"; detalle?: string } = $props();
</script>

<div
  role="status"
  class={[
    "flex items-center gap-4 rounded-lg border px-4 py-3",
    tono === "ingresar" && "border-estado-pendiente/40 bg-estado-pendiente/10",
    tono === "favor" && "border-estado-cobrada/40 bg-estado-cobrada/10",
    tono === "neutro" && "border-borde bg-superficie",
  ]}
>
  <div class="min-w-0">
    <p class="text-[12px] font-semibold tracking-wide text-texto-2 uppercase">{etiqueta}</p>
    {#if detalle}<p class="mt-0.5 text-[12px] text-texto-2">{detalle}</p>{/if}
  </div>
  <p class="ml-auto text-2xl font-semibold tabular-nums">{importe(valor)} €</p>
</div>
