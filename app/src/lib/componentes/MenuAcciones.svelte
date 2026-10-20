<script lang="ts">
  import { tick } from "svelte";
  import Icono, { type NombreIcono } from "./Icono.svelte";

  // Botón con menú desplegable (patrón ARIA «menu button»), p. ej. el menú Editar de FactuCont.
  // Teclado: Intro/Espacio/↓ abre; ↑↓ Inicio Fin se mueven; Intro elige; Esc o Tab cierran.

  export interface Opcion {
    etiqueta: string;
    descripcion?: string;
    accion: () => void;
  }

  let {
    id,
    etiqueta,
    icono,
    opciones,
    atajo,
    arriba = false,
  }: { id: string; etiqueta: string; icono?: NombreIcono; opciones: Opcion[]; atajo?: string; /** Despliega hacia arriba (botones al pie). */ arriba?: boolean } = $props();

  let abierto = $state(false);
  let activo = $state(0);
  let boton: HTMLButtonElement;
  let menu = $state<HTMLUListElement>();

  export async function abrir() {
    abierto = true;
    activo = 0;
    await tick();
    menu?.focus();
  }

  function cerrar(devolverFoco = true) {
    abierto = false;
    if (devolverFoco) boton.focus();
  }

  function elegir(i: number) {
    cerrar(false);
    opciones[i]?.accion();
  }

  function alPulsarBoton(e: KeyboardEvent) {
    if (["ArrowDown", "Enter", " "].includes(e.key)) {
      e.preventDefault();
      abrir();
    }
  }

  function alPulsarMenu(e: KeyboardEvent) {
    switch (e.key) {
      case "ArrowDown":
        activo = (activo + 1) % opciones.length;
        break;
      case "ArrowUp":
        activo = (activo - 1 + opciones.length) % opciones.length;
        break;
      case "Home":
        activo = 0;
        break;
      case "End":
        activo = opciones.length - 1;
        break;
      case "Enter":
      case " ":
        elegir(activo);
        break;
      case "Escape":
        e.stopPropagation();
        cerrar();
        break;
      case "Tab":
        cerrar(false);
        return;
      default:
        return;
    }
    e.preventDefault();
  }

  function alPulsarFuera(e: PointerEvent) {
    if (abierto && !boton.parentElement?.contains(e.target as Node)) cerrar(false);
  }
</script>

<svelte:window onpointerdown={alPulsarFuera} />

<div class="relative">
  <button
    bind:this={boton}
    {id}
    type="button"
    class="boton boton-secundario"
    aria-haspopup="menu"
    aria-expanded={abierto}
    aria-controls="{id}-menu"
    title={atajo ? `${etiqueta} (${atajo})` : etiqueta}
    onclick={() => (abierto ? cerrar() : abrir())}
    onkeydown={alPulsarBoton}
  >
    {#if icono}<Icono nombre={icono} />{/if}
    {etiqueta}
    <Icono nombre="desplegar" tamano={14} clase="text-texto-2" />
  </button>
  {#if abierto}
    <ul
      bind:this={menu}
      id="{id}-menu"
      role="menu"
      tabindex="-1"
      aria-activedescendant="{id}-opcion-{activo}"
      onkeydown={alPulsarMenu}
      class:bottom-full={arriba}
      class:mb-1={arriba}
      class:mt-1={!arriba}
      class="absolute right-0 z-30 w-72 rounded-md border border-borde bg-superficie p-1 shadow-panel focus:outline-none"
    >
      {#each opciones as opcion, i (opcion.etiqueta)}
        <!-- El teclado lo gestiona el menú mediante aria-activedescendant. -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id="{id}-opcion-{i}"
          role="menuitem"
          class={["flex flex-col rounded px-2.5 py-1.5", i === activo && "bg-acento-suave"]}
          onpointermove={() => (activo = i)}
          onpointerdown={(e) => e.preventDefault()}
          onclick={() => elegir(i)}
        >
          <span class="text-[13px] font-medium">{opcion.etiqueta}</span>
          {#if opcion.descripcion}
            <span class="text-[12px] text-texto-2">{opcion.descripcion}</span>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>
