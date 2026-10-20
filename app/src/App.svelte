<script lang="ts">
  import { onMount } from "svelte";
  import BarraLateral from "./lib/componentes/BarraLateral.svelte";
  import Aviso from "./lib/componentes/Aviso.svelte";
  import PantallaClientes from "./lib/clientes/PantallaClientes.svelte";
  import PantallaDocumentos from "./lib/documentos/PantallaDocumentos.svelte";
  import PantallaMostrador from "./lib/documentos/PantallaMostrador.svelte";
  import { RUTAS_DOCUMENTOS } from "./lib/documentos/configuracion";
  import PantallaBienvenida from "./lib/empresas/PantallaBienvenida.svelte";
  import PantallaEmpresa from "./lib/empresas/PantallaEmpresa.svelte";
  import { navegacion } from "./lib/navegacion.svelte";
  import { sesion } from "./lib/sesion.svelte";

  onMount(() => sesion.cargar());

  const ruta = $derived(navegacion.ruta);
  const tipoDocumento = $derived(RUTAS_DOCUMENTOS[ruta]);
  const activo = $derived(ruta === "tiques" ? "mostrador" : ruta);
</script>

{#if sesion.empresa === null}
  <PantallaBienvenida />
{:else if sesion.empresa}
  <div class="flex h-screen overflow-hidden bg-fondo text-texto">
    <BarraLateral {activo} />
    <main class="flex min-w-0 flex-1 flex-col">
      <!-- Cambiar de empresa vuelve a montar la pantalla con los datos de la nueva. -->
      {#key `${sesion.empresa.codigo}/${ruta}`}
        {#if tipoDocumento}
          <PantallaDocumentos tipo={tipoDocumento} />
        {:else if ruta === "mostrador"}
          <PantallaMostrador />
        {:else if ruta === "empresa"}
          <PantallaEmpresa />
        {:else}
          <PantallaClientes />
        {/if}
      {/key}
    </main>
  </div>
{/if}

<Aviso />
