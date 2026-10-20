<script lang="ts">
  import BarraLateral from "./lib/componentes/BarraLateral.svelte";
  import PantallaClientes from "./lib/clientes/PantallaClientes.svelte";
</script>

<div class="flex h-screen overflow-hidden bg-fondo text-texto">
  <BarraLateral activo="clientes" />
  <main class="flex min-w-0 flex-1 flex-col">
    <PantallaClientes />
  </main>
</div>
