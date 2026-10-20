<script lang="ts">
  import { tick } from "svelte";
  import * as api from "../api";
  import { formatear } from "../decimal";
  import { mensajeError } from "../errores";
  import { seleccionVacia, type CambioPrecio, type ModificacionPrecios, type PrecioAfectado } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoDecimal from "../componentes/CampoDecimal.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Selector from "../componentes/Selector.svelte";
  import CamposSeleccion from "./CamposSeleccion.svelte";

  // Editar › Modificación automática de precios: simular («Visualizar») y aplicar («Fijar»).

  let { oncerrar }: { oncerrar: (resultado?: string) => void } = $props();

  const PRECIOS: { valor: PrecioAfectado; etiqueta: string }[] = [
    { valor: "compra", etiqueta: "Precio de compra" },
    { valor: "tarifa1", etiqueta: "Tarifa 1" },
    { valor: "tarifa2", etiqueta: "Tarifa 2" },
    { valor: "tarifa3", etiqueta: "Tarifa 3" },
  ];
  const TIPOS = [
    { valor: "porcentaje" as const, etiqueta: "Porcentaje" },
    { valor: "importe" as const, etiqueta: "Importe fijo" },
  ];

  let modificacion = $state<ModificacionPrecios>({
    seleccion: seleccionVacia(),
    precio: "compra",
    variacion: { tipo: "porcentaje", valor: "0" },
  });
  let simulacion = $state<CambioPrecio[] | null>(null);
  let ocupado = $state(false);
  let error = $state<string | null>(null);
  let botonSimular = $state<HTMLButtonElement>();
  let botonAplicar = $state<HTMLButtonElement>();
  /** La simulación muestra el margen solo cuando cambia una tarifa. */
  const conMargen = $derived(modificacion.precio !== "compra");

  function invalidar() {
    simulacion = null;
    error = null;
  }

  async function ejecutar(aplicar: boolean) {
    if (ocupado) return;
    ocupado = true;
    error = null;
    try {
      const cambios = await api.edicion.precios($state.snapshot(modificacion), aplicar);
      if (aplicar) {
        oncerrar(`Precios modificados en ${cambios.length} ${cambios.length === 1 ? "artículo" : "artículos"}`);
      } else {
        simulacion = cambios;
        await tick();
        // Tras simular, lo natural es revisar y aplicar.
        (cambios.length > 0 ? botonAplicar : botonSimular)?.focus();
      }
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }

  const margen = (m: string | null) => (m === null ? "—" : `${formatear(m, 2)} %`);
</script>

<Dialogo
  titulo="Modificación automática de precios"
  descripcion="Sube o baja un precio de los artículos elegidos. Las tarifas con margen siguen a la compra; si cambias una tarifa con margen, se recalcula su margen."
  ancho={720}
  {error}
  {oncerrar}
>
  <div class="flex flex-col gap-4">
    <CamposSeleccion bind:seleccion={modificacion.seleccion} oncambio={invalidar} />
    <fieldset class="grid grid-cols-3 gap-x-3 gap-y-3">
      <legend class="col-span-3 mb-1 text-[11px] font-semibold tracking-wider text-texto-2 uppercase">Cambio</legend>
      <Campo id="precios-precio" etiqueta="Precio que cambia">
        <Selector id="precios-precio" opciones={PRECIOS} bind:valor={modificacion.precio} oncambio={invalidar} />
      </Campo>
      <Campo id="precios-tipo" etiqueta="Cómo">
        <Selector id="precios-tipo" opciones={TIPOS} bind:valor={modificacion.variacion.tipo} oncambio={invalidar} />
      </Campo>
      <Campo id="precios-valor" etiqueta={modificacion.variacion.tipo === "porcentaje" ? "Porcentaje (negativo = bajada)" : "Importe (negativo = bajada)"}>
        <CampoDecimal
          id="precios-valor"
          bind:valor={modificacion.variacion.valor}
          sufijo={modificacion.variacion.tipo === "porcentaje" ? "%" : "€"}
          oncambio={invalidar}
        />
      </Campo>
    </fieldset>

    {#if simulacion}
      <section aria-label="Simulación" class="rounded-md border border-borde">
        <p class="border-b border-borde bg-fondo px-3 py-1.5 text-[12px] text-texto-2" role="status">
          {simulacion.length}
          {simulacion.length === 1 ? "artículo cambiaría" : "artículos cambiarían"}. Revisa y pulsa «Aplicar».
        </p>
        <div class="max-h-60 overflow-y-auto">
          <table class="w-full text-[13px]">
            <thead class="text-left text-[11px] tracking-wider text-texto-2 uppercase">
              <tr>
                <th class="px-3 py-1.5">Código</th>
                <th class="px-3 py-1.5">Descripción</th>
                <th class="px-3 py-1.5 text-right">Antes</th>
                <th class="px-3 py-1.5 text-right">Después</th>
                {#if conMargen}<th class="px-3 py-1.5 text-right">Margen</th>{/if}
              </tr>
            </thead>
            <tbody>
              {#each simulacion as cambio (cambio.articulo_id)}
                <tr class="border-t border-borde">
                  <td class="px-3 py-1 tabular-nums">{cambio.codigo}</td>
                  <td class="truncate px-3 py-1">{cambio.descripcion}</td>
                  <td class="px-3 py-1 text-right tabular-nums text-texto-2">{formatear(cambio.antes, 2)}</td>
                  <td class="px-3 py-1 text-right font-medium tabular-nums">{formatear(cambio.despues, 2)}</td>
                  {#if conMargen}
                    <td class="px-3 py-1 text-right tabular-nums text-texto-2">
                      {margen(cambio.margen_antes)} → {margen(cambio.margen_despues)}
                    </td>
                  {/if}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {/if}
  </div>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={() => oncerrar()}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-secundario" bind:this={botonSimular} onclick={() => ejecutar(false)}>Simular</button>
    <button
      type="button"
      class="boton boton-primario"
      bind:this={botonAplicar}
      disabled={!simulacion || simulacion.length === 0}
      onclick={() => ejecutar(true)}
    >
      Aplicar
    </button>
  {/snippet}
</Dialogo>
