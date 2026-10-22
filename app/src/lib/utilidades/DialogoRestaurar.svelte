<script lang="ts">
  import { formatearFechaHora, formatearTamano } from "../numeros";
  import { onMount } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
    import type { InfoCopia, ResumenEmpresa } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDialogoRestaurar } from "./tutorial";

  usarTutorial(tutorialDialogoRestaurar);

  let {
    copia,
    onrestaurada,
    oncerrar,
  }: { copia: InfoCopia; onrestaurada: (texto: string) => void; oncerrar: () => void } = $props();

  let empresas = $state<ResumenEmpresa[]>([]);
  let modo = $state<"nueva" | "sobrescribir">("nueva");
  let confirmado = $state(false);
  let restaurando = $state(false);
  let error = $state<string | null>(null);

  const m = $derived(copia.manifiesto);
  const existente = $derived(empresas.find((e) => e.codigo === m.empresa.codigo) ?? null);
  const listo = $derived(modo === "nueva" || (existente !== null && confirmado));

  onMount(async () => {
    try {
      empresas = await api.utilidades.listarEmpresas();
    } catch {
      empresas = [];
    }
  });

  async function restaurar() {
    if (!listo || restaurando) return;
    restaurando = true;
    error = null;
    try {
      const sobrescribir = modo === "sobrescribir";
      const empresa = await api.utilidades.restaurarCopia({ origen: copia.ruta, codigo: sobrescribir ? m.empresa.codigo : "", sobrescribir });
      onrestaurada(`Restaurada y abierta la empresa ${empresa.codigo} · ${empresa.nombre}.`);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      restaurando = false;
    }
  }
</script>

<Dialogo id="restaurar" titulo="Restaurar copia de seguridad" ancho="max-w-lg" {oncerrar}
  onteclado={(e) => { if (e.key === "Enter" && e.ctrlKey) { e.preventDefault(); restaurar(); } }}>
  <dl class="grid grid-cols-[8rem_1fr] gap-y-1 rounded-md bg-fondo px-3 py-2.5 text-[13px]" data-tutorial="utilidades-restaurar-datos">
    <dt class="text-texto-2">Empresa</dt><dd>{m.empresa.codigo} · {m.empresa.nombre} <span class="text-texto-2">({m.empresa.nif})</span></dd>
    <dt class="text-texto-2">Hecha el</dt><dd class="tabular-nums">{formatearFechaHora(m.creada)}</dd>
    <dt class="text-texto-2">Contenido</dt><dd>{m.ejercicio ? `Archivo del ejercicio ${m.ejercicio}` : "Copia completa"} · {formatearTamano(copia.tamano)}</dd>
    <dt class="text-texto-2">Fichero</dt><dd class="seleccionable truncate" title={copia.ruta}>{copia.ruta}</dd>
  </dl>

  <div role="radiogroup" aria-label="Cómo restaurar" class="mt-4 flex flex-col gap-2" data-tutorial="utilidades-restaurar-modo">
    {#each [{ v: "nueva" as const, t: "Como una empresa nueva", d: "Se crea con el siguiente código libre; la empresa actual no se toca." },
      { v: "sobrescribir" as const, t: `Sobrescribir la empresa ${m.empresa.codigo}`, d: existente ? `Los datos actuales de ${existente.nombre} se sustituirán por los de la copia.` : "No existe ninguna empresa con ese código." }] as op (op.v)}
      <button
        type="button"
        role="radio"
        aria-checked={modo === op.v}
        disabled={op.v === "sobrescribir" && !existente}
        onclick={() => (modo = op.v)}
        class={[
          "flex items-start gap-3 rounded-md border px-3 py-2.5 text-left disabled:opacity-50",
          modo === op.v ? "border-acento bg-acento-suave/40" : "border-borde hover:bg-fondo",
        ]}
      >
        <span class={["mt-0.5 grid size-4 shrink-0 place-items-center rounded-full border", modo === op.v ? "border-acento" : "border-texto-2/60"]}>
          {#if modo === op.v}<span class="size-2 rounded-full bg-acento"></span>{/if}
        </span>
        <span>
          <span class="block text-[13px] font-medium">{op.t}</span>
          <span class="block text-[12px] text-texto-2">{op.d}</span>
        </span>
      </button>
    {/each}
  </div>

  {#if modo === "sobrescribir" && existente}
    <div class="mt-3 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2.5">
      <Casilla id="restaurar-confirmar" etiqueta="Entiendo que se perderán los datos actuales de la empresa" bind:checked={confirmado}
        descripcion="Haz antes una copia si puedes necesitarlos." />
    </div>
  {/if}

  {#if error}
    <p role="alert" class="mt-3 flex items-start gap-2 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px" />{error}</p>
  {/if}

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar} data-tutorial="utilidades-restaurar-cancelar">Cancelar <kbd>Esc</kbd></button>
    <button type="button" class={["boton", modo === "sobrescribir" ? "boton-peligro" : "boton-primario"]} disabled={!listo || restaurando} onclick={restaurar} data-tutorial="utilidades-restaurar-confirmar">
      <Icono nombre="restaurar" /> {restaurando ? "Restaurando…" : "Restaurar"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
