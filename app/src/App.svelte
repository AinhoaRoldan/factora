<script lang="ts">
  import { onMount, untrack } from "svelte";
  import BarraLateral from "./lib/componentes/BarraLateral.svelte";
  import Aviso from "./lib/componentes/Aviso.svelte";
  import PantallaClientes from "./lib/clientes/PantallaClientes.svelte";
  import PantallaArticulos from "./lib/articulos/PantallaArticulos.svelte";
  import PantallaProveedores from "./lib/proveedores/PantallaProveedores.svelte";
  import PantallaAgentes from "./lib/agentes/PantallaAgentes.svelte";
  import PantallaListas from "./lib/listas/PantallaListas.svelte";
  import PantallaContabilidad from "./lib/contabilidad/PantallaContabilidad.svelte";
  import PantallaBancos from "./lib/bancos/PantallaBancos.svelte";
  import PantallaUtilidades from "./lib/utilidades/PantallaUtilidades.svelte";
  import PantallaConfiguracion from "./lib/configuracion/PantallaConfiguracion.svelte";
  import PantallaVariantes from "./lib/variantes/PantallaVariantes.svelte";
  import PantallaTrazabilidad from "./lib/trazabilidad/PantallaTrazabilidad.svelte";
  import PantallaDocumentos from "./lib/documentos/PantallaDocumentos.svelte";
  import PantallaMostrador from "./lib/documentos/PantallaMostrador.svelte";
  import { RUTAS_DOCUMENTOS } from "./lib/documentos/configuracion";
  import PantallaBienvenida from "./lib/empresas/PantallaBienvenida.svelte";
  import PantallaEmpresa from "./lib/empresas/PantallaEmpresa.svelte";
  import DialogoCambiarEmpresa from "./lib/empresas/DialogoCambiarEmpresa.svelte";
  import { cambioEmpresa } from "./lib/empresas/cambio.svelte";
  import PantallaRecibos from "./lib/recibos/PantallaRecibos.svelte";
  import PantallaEtiquetas from "./lib/etiquetas/PantallaEtiquetas.svelte";
  import Calculadora from "./lib/calculadora/Calculadora.svelte";
  import { calculadora } from "./lib/calculadora/calculadora.svelte";
  import { navegacion } from "./lib/navegacion.svelte";
  import { sesion } from "./lib/sesion.svelte";
  import PantallaInformes from "./lib/informes/PantallaInformes.svelte";
  import PantallaCorreo from "./lib/correo/PantallaCorreo.svelte";
  import PantallaVerifactu from "./lib/verifactu/PantallaVerifactu.svelte";
  import AvisoEnvioAeat from "./lib/verifactu/AvisoEnvioAeat.svelte";
  import AvisoCaducidadCertificados from "./lib/certificados/AvisoCaducidadCertificados.svelte";
  import { avisoCaducidad } from "./lib/certificados/avisoCaducidad.svelte";
  import { envioAutomatico } from "./lib/verifactu/envioAutomatico.svelte";
  import PantallaFormatos from "./lib/formatos/PantallaFormatos.svelte";
  import Tutorial from "./lib/tutorial/Tutorial.svelte";
  import DialogoAvisoAlbaranes from "./lib/albaranes/DialogoAvisoAlbaranes.svelte";
  import { avisoAlbaranes } from "./lib/albaranes/aviso.svelte";
  import { tutorial } from "./lib/tutorial/tutorial.svelte";

  onMount(() => sesion.cargar());

  // Desvanece la intro y pantalla de arranque de index.html en cuanto se sabe qué empresa abrir,
  // pero sin cortar la intro (dura DURACION_INTRO desde que se abrió la ventana).
  const DURACION_INTRO = 2400;
  $effect(() => {
    if (sesion.empresa === undefined) return;
    const arranque = document.getElementById("arranque");
    if (!arranque) return;
    const sinMovimiento = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const restante = sinMovimiento ? 0 : Math.max(0, DURACION_INTRO - performance.now());
    setTimeout(() => {
      arranque.classList.add("saliendo");
      setTimeout(() => arranque.remove(), 300);
    }, restante);
  });

  // Al abrir una empresa (también la que se reabre al arrancar), aviso de albaranes por facturar.
  const empresaAbierta = $derived(sesion.empresa?.codigo ?? null);
  $effect(() => {
    if (empresaAbierta === null) return;
    untrack(() => {
      avisoAlbaranes.cerrar();
      avisoAlbaranes.comprobar();
    });
  });

  // Mientras haya una empresa abierta se consulta cómo va el envío automático a la AEAT.
  $effect(() => {
    if (empresaAbierta === null) return;
    untrack(() => envioAutomatico.iniciar());
    return () => envioAutomatico.detener();
  });

  // Con una empresa abierta se vigila la caducidad de los certificados del almacén (comunes a todas).
  $effect(() => {
    if (empresaAbierta === null) return;
    untrack(() => avisoCaducidad.iniciar());
    return () => avisoCaducidad.detener();
  });

  const ruta = $derived(navegacion.ruta);
  const tipoDocumento = $derived(RUTAS_DOCUMENTOS[ruta]);
  const activo = $derived(ruta === "tiques" ? "mostrador" : ruta);

  function teclado(e: KeyboardEvent) {
    // F1: tutorial paso a paso de la pantalla (o del editor) que se está viendo.
    if (e.key === "F1" && !e.defaultPrevented) {
      e.preventDefault();
      tutorial.abrir();
      return;
    }
    // Ctrl+K: cambiar de empresa (buscando por nombre, código o NIF).
    if (e.key.toLowerCase() === "k" && (e.ctrlKey || e.metaKey) && !e.defaultPrevented && sesion.empresa) {
      e.preventDefault();
      if (cambioEmpresa.abierto) cambioEmpresa.cerrar();
      else cambioEmpresa.abrir();
      return;
    }
    // F9: calculadora (los campos de importe la abren ellos mismos para volcar el resultado).
    if (e.key === "F9" && !e.defaultPrevented) {
      e.preventDefault();
      if (calculadora.abierta) calculadora.cerrar();
      else calculadora.abrir();
    }
  }
</script>

<svelte:window onkeydown={teclado} />

{#if sesion.empresa === null}
  <PantallaBienvenida />
{:else if sesion.empresa}
  <div class="flex h-screen overflow-hidden bg-fondo text-texto">
    <BarraLateral {activo} />
    <main class="flex min-w-0 flex-1 flex-col">
      <AvisoEnvioAeat />
      <AvisoCaducidadCertificados />
      <!-- Cambiar de empresa vuelve a montar la pantalla con los datos de la nueva. -->
      {#key `${sesion.empresa.codigo}/${ruta}`}
        {#if tipoDocumento}
          <PantallaDocumentos tipo={tipoDocumento} />
        {:else if ruta === "mostrador"}
          <PantallaMostrador />
        {:else if ruta === "empresa"}
          <PantallaEmpresa />
        {:else if ruta === "articulos"}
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
        {:else if ruta === "listados" || ruta === "estadistica"}
          <PantallaInformes menu={ruta} />
        {:else if ruta === "correo"}
          <PantallaCorreo />
        {:else if ruta === "verifactu"}
          <PantallaVerifactu />
        {:else if ruta === "formatos"}
          <PantallaFormatos />
        {:else if ruta === "recibos"}
          <PantallaRecibos />
        {:else if ruta === "etiquetas"}
          <PantallaEtiquetas />
        {:else if ruta === "variantes"}
          <PantallaVariantes />
        {:else if ruta === "trazabilidad"}
          <PantallaTrazabilidad />
        {:else}
          <PantallaClientes />
        {/if}
      {/key}
    </main>
  </div>
{/if}

{#if sesion.empresa && avisoAlbaranes.aviso}
  <DialogoAvisoAlbaranes aviso={avisoAlbaranes.aviso} ejemplo={avisoAlbaranes.ejemplo} oncerrar={() => avisoAlbaranes.cerrar()} />
{/if}

{#if sesion.empresa && cambioEmpresa.abierto}
  <DialogoCambiarEmpresa />
{/if}

{#if calculadora.abierta}
  <Calculadora />
{/if}

<Aviso />

<Tutorial />
