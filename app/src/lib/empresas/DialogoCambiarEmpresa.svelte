<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { sesion } from "../sesion.svelte";
  import type { ResumenEmpresa } from "../tipos";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { guardarReciente } from "./busqueda";
  import { cambioEmpresa } from "./cambio.svelte";
  import SelectorEmpresa from "./SelectorEmpresa.svelte";
  import { tutorialCambiarEmpresa } from "./tutorial";

  usarTutorial(tutorialCambiarEmpresa);

  let empresas = $state<ResumenEmpresa[]>([]);
  let cargando = $state(true);
  let abriendo = $state(false);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      empresas = await api.empresas.listar();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      cargando = false;
    }
  });

  async function abrir(codigo: string) {
    if (codigo === sesion.empresa?.codigo) {
      cambioEmpresa.cerrar();
      return;
    }
    if (abriendo) return;
    abriendo = true;
    error = null;
    try {
      await sesion.abrir(codigo);
      guardarReciente(codigo);
      cambioEmpresa.cerrar();
    } catch (e) {
      error = mensajeError(e);
    } finally {
      abriendo = false;
    }
  }

  /** Todas las empresas, nueva o importar: vuelve a la pantalla de bienvenida. */
  async function todas() {
    cambioEmpresa.cerrar();
    await sesion.cerrar();
  }
</script>

<Dialogo id="cambiar-empresa" titulo="Cambiar de empresa" descripcion="Escribe para buscar por nombre, código o NIF." ancho="max-w-xl" {error} oncerrar={() => cambioEmpresa.cerrar()}>
  {#if cargando}
    <p class="py-6 text-center text-[13px] text-texto-2">Cargando empresas…</p>
  {:else}
    <SelectorEmpresa {empresas} actual={sesion.empresa?.codigo ?? null} ocupado={abriendo} altura="max-h-[46vh]" onabrir={abrir} />
  {/if}
  {#snippet pie()}
    <button type="button" class="boton boton-secundario mr-auto" onclick={todas} data-tutorial="cambiar-empresa-todas">
      <Icono nombre="empresa" /> Nueva empresa o importar…
    </button>
    <button type="button" class="boton boton-secundario" onclick={() => cambioEmpresa.cerrar()}>Cerrar <kbd>Esc</kbd></button>
  {/snippet}
</Dialogo>
