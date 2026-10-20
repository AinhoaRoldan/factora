<script lang="ts">
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { seleccionVacia, type SeleccionArticulos } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoDecimal from "../componentes/CampoDecimal.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import CamposSeleccion from "./CamposSeleccion.svelte";

  // Editar › Asignar comisiones a artículos.

  let { oncerrar }: { oncerrar: (resultado?: string) => void } = $props();

  let seleccion = $state<SeleccionArticulos>(seleccionVacia());
  let comision = $state("0");
  let ocupado = $state(false);
  let error = $state<string | null>(null);

  async function aplicar() {
    if (ocupado) return;
    ocupado = true;
    error = null;
    try {
      const { afectados } = await api.edicion.comisiones($state.snapshot(seleccion), comision);
      oncerrar(`Comisión asignada a ${afectados} ${afectados === 1 ? "artículo" : "artículos"}`);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo
  titulo="Asignar comisiones a artículos"
  descripcion="Sustituye la comisión de los artículos elegidos. Se usa en la liquidación de agentes por artículos."
  {error}
  {oncerrar}
>
  <div class="flex flex-col gap-4">
    <CamposSeleccion bind:seleccion />
    <Campo id="comisiones-comision" etiqueta="Comisión" clase="w-40">
      <CampoDecimal id="comisiones-comision" bind:valor={comision} sufijo="%" />
    </Campo>
  </div>
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={() => oncerrar()}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={ocupado} onclick={aplicar}>Asignar</button>
  {/snippet}
</Dialogo>
