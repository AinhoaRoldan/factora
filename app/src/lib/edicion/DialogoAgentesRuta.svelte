<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import type { Agente } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Selector from "../componentes/Selector.svelte";

  // Editar › Asignar agentes a clientes por rutas.

  let { oncerrar }: { oncerrar: (resultado?: string) => void } = $props();

  let rutas = $state<string[]>([]);
  let agentes = $state<Agente[]>([]);
  let ruta = $state("");
  let agenteId = $state<number | null>(null);
  let copiarComision = $state(true);
  let ocupado = $state(false);
  let error = $state<string | null>(null);

  const opcionesRuta = $derived(rutas.map((r) => ({ valor: r, etiqueta: r })));
  const opcionesAgente = $derived(agentes.map((a) => ({ valor: a.id as number | null, etiqueta: `${a.codigo} · ${a.nombre}` })));

  onMount(async () => {
    try {
      [rutas, agentes] = await Promise.all([api.listas.obtener("rutas"), api.agentes.listar("")]);
      ruta = rutas[0] ?? "";
      agenteId = agentes.find((a) => a.rutas.includes(ruta))?.id ?? agentes[0]?.id ?? null;
      await tick();
      document.getElementById("agentes-ruta")?.focus();
    } catch (e) {
      error = mensajeError(e);
    }
  });

  /** Propone el agente que tiene asignada la ruta elegida. */
  function cambiarRuta(nueva: string) {
    const propio = agentes.find((a) => a.rutas.some((r) => r.toLowerCase() === nueva.toLowerCase()));
    if (propio) agenteId = propio.id;
  }

  async function aplicar() {
    if (ocupado || agenteId === null) return;
    ocupado = true;
    error = null;
    try {
      const { afectados } = await api.edicion.agentesPorRuta(ruta, agenteId, copiarComision);
      oncerrar(`Agente asignado a ${afectados} ${afectados === 1 ? "cliente" : "clientes"} de la ruta ${ruta}`);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo titulo="Asignar agentes a clientes por rutas" descripcion="Pone el agente elegido a todos los clientes de la ruta." {error} {oncerrar}>
  {#if rutas.length === 0 || agentes.length === 0}
    <p class="text-[13px] text-texto-2">
      {rutas.length === 0 ? "No hay rutas: créalas en «Listas»." : "No hay agentes: da de alta alguno en «Agentes»."}
    </p>
  {:else}
    <div class="grid grid-cols-2 gap-x-3 gap-y-3">
      <Campo id="agentes-ruta" etiqueta="Ruta">
        <Selector id="agentes-ruta" opciones={opcionesRuta} bind:valor={ruta} oncambio={cambiarRuta} />
      </Campo>
      <Campo id="agentes-agente" etiqueta="Agente">
        <Selector id="agentes-agente" opciones={opcionesAgente} bind:valor={agenteId} />
      </Campo>
      <div class="col-span-2">
        <Casilla
          id="agentes-copiar"
          etiqueta="Asignar la comisión del agente en cada cliente"
          descripcion="Si no, cada cliente conserva su comisión."
          bind:checked={copiarComision}
        />
      </div>
    </div>
  {/if}
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={() => oncerrar()}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={ocupado || agenteId === null || !ruta} onclick={aplicar}>Asignar</button>
  {/snippet}
</Dialogo>
