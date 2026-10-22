<script lang="ts">
  import { navegacion } from "../navegacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { avisoCaducidad, enlaceCertificados } from "./avisoCaducidad.svelte";
  import { filtroDelAviso, textoAviso } from "./lista";

  // Aviso permanente (en todas las pantallas) de certificados caducados o a punto de caducar:
  // sin él, nadie se entera hasta que falla un envío a la AEAT.

  const resumen = $derived(avisoCaducidad.resumen);
  const texto = $derived(resumen ? textoAviso(resumen) : null);
  const grave = $derived((resumen?.caducados ?? 0) > 0);

  function ver() {
    const filtro = resumen ? filtroDelAviso(resumen) : null;
    if (filtro) enlaceCertificados.pedir(filtro);
    navegacion.ir("utilidades");
  }
</script>

{#if texto}
  <div
    role="alert"
    data-tutorial="aviso-certificados"
    class={[
      "flex shrink-0 items-center gap-3 border-b px-6 py-2 text-[13px]",
      grave ? "border-peligro/40 bg-peligro-suave text-peligro" : "border-estado-pendiente/40 bg-estado-pendiente/10 text-estado-pendiente",
    ]}
  >
    <Icono nombre="alerta" />
    <span class="min-w-0 flex-1">{texto}</span>
    <button type="button" class="boton boton-secundario shrink-0" onclick={ver}>Ver certificados</button>
  </div>
{/if}
