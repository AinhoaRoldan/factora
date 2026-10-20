<script lang="ts" generics="T extends string | number | null">
  import { tick } from "svelte";
  import Icono from "./Icono.svelte";

  // Lista desplegable propia (patrón ARIA "select-only combobox"): el <select> nativo de
  // WebKitGTK abre un menú con el aspecto del sistema que no sigue el tema de la aplicación.
  // Teclado: Alt+↓/Intro/Espacio abre; ↑↓ Inicio Fin se mueven; una letra salta a la opción
  // que empieza por ella; Intro/Espacio/Tab eligen; Esc cierra sin cambiar.

  type Opcion = { valor: T; etiqueta: string };

  let {
    id,
    opciones,
    valor = $bindable(),
    invalido = false,
    describedby,
    oncambio,
  }: {
    id: string;
    opciones: Opcion[];
    valor: T;
    invalido?: boolean;
    describedby?: string;
    oncambio?: (valor: T) => void;
  } = $props();

  let abierto = $state(false);
  let activo = $state(0);
  let haciaArriba = $state(false);
  let boton: HTMLButtonElement;
  let lista = $state<HTMLUListElement>();

  const seleccionada = $derived(opciones.find((o) => o.valor === valor));
  const idLista = $derived(`${id}-opciones`);

  async function abrir() {
    activo = Math.max(0, opciones.findIndex((o) => o.valor === valor));
    const espacio = window.innerHeight - boton.getBoundingClientRect().bottom;
    haciaArriba = espacio < Math.min(opciones.length, 8) * 32 + 16;
    abierto = true;
    await tick();
    lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function cerrar() {
    abierto = false;
  }

  function elegir(indice: number) {
    const opcion = opciones[indice];
    cerrar();
    boton.focus();
    if (opcion && opcion.valor !== valor) {
      valor = opcion.valor;
      oncambio?.(opcion.valor);
    }
  }

  async function mover(indice: number) {
    activo = Math.min(Math.max(indice, 0), opciones.length - 1);
    await tick();
    lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function alPulsar(evento: KeyboardEvent) {
    if (!abierto) {
      if (["ArrowDown", "ArrowUp", "Enter", " "].includes(evento.key)) {
        evento.preventDefault();
        abrir();
      }
      return;
    }
    switch (evento.key) {
      case "ArrowDown":
        evento.preventDefault();
        mover(activo + 1);
        break;
      case "ArrowUp":
        evento.preventDefault();
        mover(activo - 1);
        break;
      case "Home":
      case "PageUp":
        evento.preventDefault();
        mover(0);
        break;
      case "End":
      case "PageDown":
        evento.preventDefault();
        mover(opciones.length - 1);
        break;
      case "Enter":
      case " ":
        evento.preventDefault();
        elegir(activo);
        break;
      case "Tab":
        elegir(activo);
        break;
      case "Escape":
        // No debe cerrar también el editor que contiene la lista.
        evento.preventDefault();
        evento.stopPropagation();
        cerrar();
        break;
      default:
        if (evento.key.length === 1 && !evento.ctrlKey && !evento.metaKey) {
          const letra = evento.key.toLocaleLowerCase();
          const siguientes = [...opciones.slice(activo + 1), ...opciones.slice(0, activo + 1)];
          const encontrada = siguientes.find((o) => o.etiqueta.toLocaleLowerCase().startsWith(letra));
          if (encontrada) mover(opciones.indexOf(encontrada));
        }
    }
  }

  function alPulsarFuera(evento: PointerEvent) {
    if (abierto && !boton.parentElement?.contains(evento.target as Node)) cerrar();
  }
</script>

<svelte:window onpointerdown={alPulsarFuera} onblur={cerrar} />

<div class="relative">
  <button
    bind:this={boton}
    {id}
    type="button"
    role="combobox"
    class="entrada flex items-center justify-between gap-2 text-left"
    aria-haspopup="listbox"
    aria-expanded={abierto}
    aria-controls={idLista}
    aria-activedescendant={abierto ? `${id}-opcion-${activo}` : undefined}
    aria-invalid={invalido ? "true" : undefined}
    aria-describedby={describedby}
    onclick={() => (abierto ? cerrar() : abrir())}
    onkeydown={alPulsar}
  >
    <span class="truncate">{seleccionada?.etiqueta ?? ""}</span>
    <Icono nombre="desplegar" tamano={15} clase={["shrink-0 text-texto-2 transition-transform", abierto && "rotate-180"].filter(Boolean).join(" ")} />
  </button>

  {#if abierto}
    <ul
      bind:this={lista}
      id={idLista}
      role="listbox"
      tabindex="-1"
      class={[
        "absolute inset-x-0 z-30 max-h-64 overflow-y-auto rounded-md border border-borde bg-superficie p-1 shadow-panel",
        haciaArriba ? "bottom-full mb-1" : "top-full mt-1",
      ]}
    >
      {#each opciones as opcion, i (opcion.valor)}
        <!-- El teclado lo gestiona el combobox mediante aria-activedescendant. -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id="{id}-opcion-{i}"
          role="option"
          aria-selected={opcion.valor === valor}
          class={[
            "flex h-8 items-center justify-between gap-2 rounded px-2 text-[13px]",
            i === activo && "bg-acento-suave",
          ]}
          onpointermove={() => (activo = i)}
          onpointerdown={(e) => e.preventDefault()}
          onclick={() => elegir(i)}
        >
          <span class="truncate">{opcion.etiqueta}</span>
          {#if opcion.valor === valor}
            <Icono nombre="hecho" tamano={14} clase="shrink-0 text-acento" />
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>
