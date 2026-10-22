<script lang="ts">
  import { navegacion } from "../navegacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { avisoAutomatico } from "./envio";
  import { envioAutomatico } from "./envioAutomatico.svelte";

  // Aviso permanente (Orden HAC/1177/2024, art. 16.4): mientras queden registros por remitir a la
  // AEAT por una incidencia o porque falta el certificado, se ve en todas las pantallas.

  const aviso = $derived(envioAutomatico.estado ? avisoAutomatico(envioAutomatico.estado) : null);
</script>

{#if aviso}
  <div role="alert" data-tutorial="aviso-envio-aeat" class="flex shrink-0 items-center gap-3 border-b border-peligro/40 bg-peligro-suave px-6 py-2 text-[13px] text-peligro">
    <Icono nombre="alerta" />
    <span class="min-w-0 flex-1">{aviso.texto}</span>
    {#if navegacion.ruta !== "verifactu"}
      <button type="button" class="boton boton-secundario shrink-0" onclick={() => navegacion.ir("verifactu")}>Ver Veri*factu</button>
    {/if}
  </div>
{/if}
