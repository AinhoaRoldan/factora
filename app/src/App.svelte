<script lang="ts">
  import BarraLateral from "./lib/componentes/BarraLateral.svelte";
  import PantallaClientes from "./lib/clientes/PantallaClientes.svelte";
  import PantallaArticulos from "./lib/articulos/PantallaArticulos.svelte";
  import PantallaProveedores from "./lib/proveedores/PantallaProveedores.svelte";
  import PantallaAgentes from "./lib/agentes/PantallaAgentes.svelte";
  import PantallaListas from "./lib/listas/PantallaListas.svelte";
  import PantallaContabilidad from "./lib/contabilidad/PantallaContabilidad.svelte";
  import PantallaBancos from "./lib/bancos/PantallaBancos.svelte";
  import PantallaUtilidades from "./lib/utilidades/PantallaUtilidades.svelte";
  import PantallaConfiguracion from "./lib/configuracion/PantallaConfiguracion.svelte";
  import Calculadora from "./lib/calculadora/Calculadora.svelte";
  import { calculadora } from "./lib/calculadora/calculadora.svelte";


  // Navegación por el fragmento de la URL (#clientes, #articulos…), que usa la barra lateral.
  const PANTALLAS = ["clientes", "articulos", "proveedores", "agentes", "listas", "contabilidad", "bancos", "utilidades", "configuracion"];

  function leerRuta() {
    const ruta = location.hash.slice(1);
    return PANTALLAS.includes(ruta) ? ruta : "clientes";
  }

  let ruta = $state(leerRuta());

  function teclado(e: KeyboardEvent) {
    // F9: calculadora (los campos de importe la abren ellos mismos para volcar el resultado).
    if (e.key === "F9" && !e.defaultPrevented) {
      e.preventDefault();
      if (calculadora.abierta) calculadora.cerrar();
      else calculadora.abrir();
    }
  }
</script>

<svelte:window onhashchange={() => (ruta = leerRuta())} onkeydown={teclado} />

<div class="flex h-screen overflow-hidden bg-fondo text-texto">
  <BarraLateral activo={ruta} />
  <main class="flex min-w-0 flex-1 flex-col">
    {#key ruta}
      {#if ruta === "articulos"}
        <PantallaArticulos />
      {:else if ruta === "proveedores"}
        <PantallaProveedores />
      {:else if ruta === "agentes"}
        <PantallaAgentes />
      {:else if ruta === "listas"}
        <PantallaListas />
      {:else if ruta === "contabilidad"}
        <PantallaContabilidad />
      {:else if ruta === "bancos"}
        <PantallaBancos />
      {:else if ruta === "utilidades"}
        <PantallaUtilidades />
      {:else if ruta === "configuracion"}
        <PantallaConfiguracion />
      {:else}
        <PantallaClientes />
      {/if}
    {/key}
  </main>
</div>

{#if calculadora.abierta}
  <Calculadora />
{/if}
