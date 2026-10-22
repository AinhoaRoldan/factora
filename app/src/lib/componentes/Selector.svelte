<script lang="ts" generics="T extends string | number | null">
  import { tick } from "svelte";
  import Icono from "./Icono.svelte";
  import { anadirTecla, BUSQUEDA_VACIA, borrarTecla, esTeclaDeTexto, filtraLista, filtrar, resumenFiltro, saltar, type Busqueda } from "./selector";

  // Lista desplegable propia (patrón ARIA "select-only combobox"): el <select> nativo de
  // WebKitGTK abre un menú con el aspecto del sistema que no sigue el tema de la aplicación.
  // Teclado: Alt+↓/Intro/Espacio abre; ↑↓ Inicio Fin se mueven; escribir salta a la opción que
  // empieza por lo escrito (una pausa de 0,7 s empieza de nuevo) y, si hay más de 15 opciones,
  // filtra la lista por lo escrito (Retroceso borra, Esc quita el filtro); Intro/Espacio/Tab eligen;
  // Esc cierra sin cambiar. La lógica pura está en selector.ts.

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
  let busqueda = $state<Busqueda>(BUSQUEDA_VACIA);
  let boton: HTMLButtonElement;
  let lista = $state<HTMLUListElement>();

  const seleccionada = $derived(opciones.find((o) => o.valor === valor));
  const idLista = $derived(`${id}-opciones`);
  /** Con muchas opciones, lo escrito filtra la lista; con pocas, solo salta. */
  const filtra = $derived(filtraLista(opciones.length));
  const visibles = $derived(filtra ? filtrar(opciones, busqueda.texto) : opciones);

  async function abrir() {
    busqueda = BUSQUEDA_VACIA;
    activo = Math.max(0, visibles.findIndex((o) => o.valor === valor));
    const espacio = window.innerHeight - boton.getBoundingClientRect().bottom;
    haciaArriba = espacio < Math.min(opciones.length, 8) * 32 + (filtra ? 48 : 16);
    abierto = true;
    await tick();
    lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  function cerrar() {
    abierto = false;
    busqueda = BUSQUEDA_VACIA;
  }

  function elegir(indice: number) {
    const opcion = visibles[indice];
    cerrar();
    boton.focus();
    if (opcion && opcion.valor !== valor) {
      valor = opcion.valor;
      oncambio?.(opcion.valor);
    }
  }

  async function mover(indice: number) {
    activo = Math.min(Math.max(indice, 0), Math.max(visibles.length - 1, 0));
    await tick();
    lista?.children[activo]?.scrollIntoView({ block: "nearest" });
  }

  /** Lo escrito: filtra la lista (si es larga) o salta a la opción que empieza por ello. */
  async function escribir(tecla: string) {
    busqueda = anadirTecla(busqueda, tecla, Date.now(), filtra);
    if (filtra) {
      await mover(0);
      return;
    }
    const destino = saltar(visibles.map((o) => o.etiqueta), activo, busqueda.texto);
    if (destino >= 0) await mover(destino);
  }

  async function alPulsar(evento: KeyboardEvent) {
    if (!abierto) {
      if (["ArrowDown", "ArrowUp", "Enter", " "].includes(evento.key)) {
        evento.preventDefault();
        abrir();
      } else if (esTeclaDeTexto(evento)) {
        // Escribir con la lista cerrada la abre y salta/filtra por lo escrito.
        evento.preventDefault();
        await abrir();
        await escribir(evento.key);
      }
      return;
    }
    // El espacio forma parte de lo escrito mientras se está filtrando con texto.
    if (evento.key === " " && filtra && busqueda.texto !== "") {
      evento.preventDefault();
      escribir(" ");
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
        mover(visibles.length - 1);
        break;
      case "Enter":
      case " ":
        evento.preventDefault();
        if (visibles.length > 0) elegir(activo);
        break;
      case "Tab":
        if (visibles.length > 0) elegir(activo);
        else cerrar();
        break;
      case "Backspace":
        if (filtra && busqueda.texto !== "") {
          evento.preventDefault();
          busqueda = borrarTecla(busqueda, Date.now());
          mover(0);
        }
        break;
      case "Escape":
        // No debe cerrar también el editor que contiene la lista.
        evento.preventDefault();
        evento.stopPropagation();
        // Primero quita el filtro; con la lista entera, cierra.
        if (filtra && busqueda.texto !== "") {
          busqueda = BUSQUEDA_VACIA;
          mover(0);
        } else cerrar();
        break;
      default:
        if (esTeclaDeTexto(evento)) {
          evento.preventDefault();
          escribir(evento.key);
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
    <div
      class={[
        "absolute inset-x-0 z-30 overflow-hidden rounded-md border border-borde bg-superficie shadow-panel",
        haciaArriba ? "bottom-full mb-1" : "top-full mt-1",
      ]}
    >
      {#if filtra}
        <p class="border-b border-borde px-3 py-1.5 text-[12px] text-texto-2" aria-live="polite" data-selector-filtro>
          {#if busqueda.texto === ""}
            Escribe para filtrar · {resumenFiltro(visibles.length, opciones.length)}
          {:else}
            «{busqueda.texto}» · {resumenFiltro(visibles.length, opciones.length)}
          {/if}
        </p>
      {/if}
      <ul bind:this={lista} id={idLista} role="listbox" tabindex="-1" aria-label={filtra ? "Opciones (escribe para filtrar)" : undefined} class="max-h-64 overflow-y-auto p-1">
        {#each visibles as opcion, i (opcion.valor)}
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
    </div>
  {/if}
</div>
