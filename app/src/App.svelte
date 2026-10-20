<script lang="ts">
  import BarraLateral from "./lib/componentes/BarraLateral.svelte";
  import PantallaClientes from "./lib/clientes/PantallaClientes.svelte";
  import PantallaContabilidad from "./lib/contabilidad/PantallaContabilidad.svelte";

  // Navegación por el fragmento de la URL (#clientes, #contabilidad…), que es lo que enlaza la barra lateral.
  const pantallaDe = () => location.hash.slice(1) || "clientes";
  let pantalla = $state(pantallaDe());
</script>

<svelte:window onhashchange={() => (pantalla = pantallaDe())} />

<div class="flex h-screen overflow-hidden bg-fondo text-texto">
  <BarraLateral activo={pantalla} />
  <main class="flex min-w-0 flex-1 flex-col">
    {#if pantalla === "contabilidad"}
      <PantallaContabilidad />
    {:else}
      <PantallaClientes />
    {/if}
  </main>
</div>
