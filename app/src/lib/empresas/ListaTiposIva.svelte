<script lang="ts">
  import { formatearPorcentaje, leerDecimal } from "../numeros";
  import CampoNumero from "../componentes/CampoNumero.svelte";
  import Icono from "../componentes/Icono.svelte";

  // Tipos de IVA de la empresa como lista editable: el primero es el habitual (el que se propone en
  // las líneas). Clic en un tipo lo hace habitual; × lo quita; el campo añade uno nuevo con Intro.

  let {
    id,
    tipos = $bindable(),
    invalido = false,
    describedby,
    oncambio,
  }: { id: string; tipos: string[]; invalido?: boolean; describedby?: string; oncambio?: () => void } = $props();

  let nuevo = $state("");

  function anadir() {
    const valor = leerDecimal(nuevo);
    if (valor === null) return;
    if (!tipos.includes(valor)) tipos = [...tipos, valor];
    nuevo = "";
    oncambio?.();
  }

  function quitar(tipo: string) {
    tipos = tipos.filter((t) => t !== tipo);
    oncambio?.();
  }

  function habitual(tipo: string) {
    tipos = [tipo, ...tipos.filter((t) => t !== tipo)];
    oncambio?.();
  }
</script>

<div class="flex flex-wrap items-center gap-1.5" role="group" aria-labelledby="{id}-etiqueta" aria-describedby={describedby}>
  {#each tipos as tipo, i (tipo)}
    <span
      class={[
        "inline-flex h-7 items-center overflow-hidden rounded-md border text-[13px]",
        i === 0 ? "border-acento bg-acento-suave" : "border-borde bg-superficie",
        invalido && "border-peligro",
      ]}
    >
      <button
        type="button"
        class="h-full px-2 font-medium tabular-nums"
        title={i === 0 ? "Tipo habitual" : "Hacer habitual"}
        aria-label="{formatearPorcentaje(tipo)}{i === 0 ? ', habitual' : ', hacer habitual'}"
        onclick={() => habitual(tipo)}
      >
        {formatearPorcentaje(tipo)}{#if i === 0}<span class="ml-1 text-[11px] font-normal text-texto-2">habitual</span>{/if}
      </button>
      <button
        type="button"
        class="grid h-full w-6 place-items-center border-l border-borde text-texto-2 hover:bg-peligro-suave hover:text-peligro"
        aria-label="Quitar el {formatearPorcentaje(tipo)}"
        onclick={() => quitar(tipo)}
      >
        <Icono nombre="cerrar" tamano={12} />
      </button>
    </span>
  {/each}
  <div class="flex items-center gap-1">
    <CampoNumero
      {id}
      etiqueta="Nuevo tipo de IVA"
      clase="h-7 w-20"
      vacio
      bind:valor={nuevo}
      onkeydown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          e.stopPropagation();
          anadir();
        }
      }}
    />
    <button type="button" class="boton boton-secundario h-7 px-2" aria-label="Añadir tipo de IVA" onclick={anadir}>
      <Icono nombre="mas" tamano={14} />
    </button>
  </div>
</div>
