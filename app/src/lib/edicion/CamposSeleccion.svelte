<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import type { Proveedor, SeleccionArticulos } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Selector from "../componentes/Selector.svelte";

  // Criterios comunes de las operaciones masivas sobre artículos: familia, proveedor y rango de códigos.

  let { seleccion = $bindable(), oncambio }: { seleccion: SeleccionArticulos; oncambio?: () => void } = $props();

  let familias = $state<string[]>([]);
  let proveedores = $state<Proveedor[]>([]);

  const opcionesFamilia = $derived([
    { valor: null as string | null, etiqueta: "(todas)" },
    ...familias.map((f) => ({ valor: f as string | null, etiqueta: f })),
  ]);
  const opcionesProveedor = $derived([
    { valor: null as number | null, etiqueta: "(todos)" },
    ...proveedores.map((p) => ({ valor: p.id as number | null, etiqueta: `${p.codigo} · ${p.nombre}` })),
  ]);

  onMount(async () => {
    [familias, proveedores] = await Promise.all([api.listas.obtener("familias"), api.proveedores.listar("")]);
  });

  function texto(valor: string | null) {
    return valor ?? "";
  }
</script>

<fieldset class="grid grid-cols-2 gap-x-3 gap-y-3">
  <legend class="col-span-2 mb-1 text-[11px] font-semibold tracking-wider text-texto-2 uppercase">Artículos afectados</legend>
  <Campo id="seleccion-familia" etiqueta="Familia">
    <Selector id="seleccion-familia" opciones={opcionesFamilia} bind:valor={seleccion.familia} oncambio={() => oncambio?.()} />
  </Campo>
  <Campo id="seleccion-proveedor" etiqueta="Proveedor">
    <Selector id="seleccion-proveedor" opciones={opcionesProveedor} bind:valor={seleccion.proveedor_id} oncambio={() => oncambio?.()} />
  </Campo>
  <Campo id="seleccion-desde" etiqueta="Desde el código">
    <input
      id="seleccion-desde"
      class="entrada"
      autocomplete="off"
      placeholder="(el primero)"
      value={texto(seleccion.codigo_desde)}
      oninput={(e) => {
        seleccion.codigo_desde = e.currentTarget.value || null;
        oncambio?.();
      }}
    />
  </Campo>
  <Campo id="seleccion-hasta" etiqueta="Hasta el código">
    <input
      id="seleccion-hasta"
      class="entrada"
      autocomplete="off"
      placeholder="(el último)"
      value={texto(seleccion.codigo_hasta)}
      oninput={(e) => {
        seleccion.codigo_hasta = e.currentTarget.value || null;
        oncambio?.();
      }}
    />
  </Campo>
</fieldset>
