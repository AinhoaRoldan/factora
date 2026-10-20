<script lang="ts">
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { seleccionVacia, type SeleccionArticulos } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import CamposSeleccion from "./CamposSeleccion.svelte";

  // Editar › Poner las existencias a cero. Se ajustan las existencias iniciales para que las
  // actuales queden a cero; los documentos posteriores vuelven a moverlas.

  let { oncerrar }: { oncerrar: (resultado?: string) => void } = $props();

  let seleccion = $state<SeleccionArticulos>(seleccionVacia());
  let confirmado = $state(false);
  let ocupado = $state(false);
  let error = $state<string | null>(null);

  async function aplicar() {
    if (ocupado || !confirmado) return;
    ocupado = true;
    error = null;
    try {
      const { afectados } = await api.edicion.existenciasACero($state.snapshot(seleccion));
      oncerrar(`Existencias a cero en ${afectados} ${afectados === 1 ? "artículo" : "artículos"}`);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo
  titulo="Poner las existencias a cero"
  descripcion="Útil para servicios o fabricación propia, cuyas existencias solo bajan. Sin criterios afecta a todos los artículos."
  {error}
  {oncerrar}
>
  <div class="flex flex-col gap-4">
    <CamposSeleccion bind:seleccion />
    <div class="flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" clase="mt-px" />
      <span>Las existencias actuales de los artículos elegidos pasarán a ser 0. No se puede deshacer.</span>
    </div>
    <Casilla id="existencias-confirmar" etiqueta="Entiendo que no se puede deshacer" bind:checked={confirmado} />
  </div>
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={() => oncerrar()}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-peligro" disabled={ocupado || !confirmado} onclick={aplicar}>Poner a cero</button>
  {/snippet}
</Dialogo>
