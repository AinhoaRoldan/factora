<script lang="ts">
  import { fly } from "svelte/transition";
  import { avisos } from "../avisos.svelte";
  import Icono from "./Icono.svelte";
</script>

{#if avisos.texto}
  <div
    role="status"
    transition:fly={{ y: 8, duration: 150 }}
    class="fixed right-6 bottom-20 z-50 flex max-w-md items-center gap-2 rounded-md border border-borde bg-superficie px-3 py-2 text-[13px] shadow-panel"
  >
    <Icono nombre="hecho" clase="text-acento" />
    {avisos.texto}
  </div>
{/if}
