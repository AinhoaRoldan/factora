<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { atraparFoco, enfocables } from "../acciones";
  import Icono from "./Icono.svelte";

  // Ventana de diálogo modal centrada: título (con subtítulo o descripción), contenido y pie con
  // los botones. Esc cierra salvo que un control interior ya haya usado la tecla (listas
  // desplegables, calendario…), Ctrl+Intro acepta si hay `onaceptar`, el foco no sale del
  // diálogo y empieza en el primer campo del contenido (o en `enfocar`, un selector CSS).

  let {
    id = "dialogo",
    titulo,
    subtitulo,
    descripcion,
    ancho = "max-w-lg",
    error = null,
    enfocar,
    oncerrar,
    onaceptar,
    onteclado,
    children,
    pie,
  }: {
    /** Prefijo de los identificadores: el título es `{id}-titulo` (lo usan los tutoriales). */
    id?: string;
    titulo: string;
    /** Texto corto al lado del título (p. ej. el documento al que se refiere). */
    subtitulo?: string;
    /** Explicación debajo del título. */
    descripcion?: string;
    /** Clase de anchura máxima (`max-w-md`…) o anchura en píxeles. */
    ancho?: string | number;
    /** Error general, en un aviso encima del contenido. */
    error?: string | null;
    enfocar?: string;
    oncerrar: () => void;
    onaceptar?: () => void;
    /** Teclas del contenido antes de las del diálogo (puede llamar a `preventDefault`). */
    onteclado?: (e: KeyboardEvent) => void;
    children: Snippet;
    /** Botones del pie. */
    pie?: Snippet;
  } = $props();

  let caja: HTMLDivElement;

  onMount(async () => {
    await tick();
    const destino = enfocar ? caja.querySelector<HTMLElement>(enfocar) : null;
    const contenido = enfocables(caja).filter((e) => e.closest("[data-contenido]"));
    const campo = contenido.find((e) => e.matches("input, textarea, [role=combobox]"));
    const pie = enfocables(caja).filter((e) => e.closest("footer"));
    (destino ?? campo ?? contenido[0] ?? pie[0] ?? caja).focus();
  });

  function teclado(e: KeyboardEvent) {
    onteclado?.(e);
    if (e.defaultPrevented) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      oncerrar();
    } else if (e.key === "Enter" && e.ctrlKey && onaceptar) {
      e.preventDefault();
      e.stopPropagation();
      onaceptar();
    }
  }
</script>

<div class="fixed inset-0 z-40 grid place-items-center bg-velo p-4" transition:fade={{ duration: 120 }}>
  <div
    bind:this={caja}
    role="dialog"
    aria-modal="true"
    aria-labelledby="{id}-titulo"
    aria-describedby={descripcion ? `${id}-descripcion` : undefined}
    tabindex="-1"
    onkeydown={teclado}
    use:atraparFoco
    transition:scale={{ duration: 120, start: 0.97 }}
    style:width={typeof ancho === "number" ? `min(${ancho}px, 100%)` : undefined}
    class={[
      "flex max-h-[90vh] flex-col rounded-lg border border-borde bg-superficie shadow-panel outline-none",
      typeof ancho === "string" && ["w-full", ancho],
    ]}
  >
    <header class="flex shrink-0 items-start gap-3 border-b border-borde px-5 py-3.5">
      <div class="min-w-0">
        <div class="flex items-baseline gap-3">
          <h2 id="{id}-titulo" class="text-[15px] font-semibold">{titulo}</h2>
          {#if subtitulo}<span class="truncate text-[13px] text-texto-2">{subtitulo}</span>{/if}
        </div>
        {#if descripcion}
          <p id="{id}-descripcion" class="mt-0.5 text-[13px] text-texto-2">{descripcion}</p>
        {/if}
      </div>
      <button
        type="button"
        class="ml-auto grid size-7 shrink-0 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-texto"
        title="Cerrar (Esc)"
        aria-label="Cerrar"
        tabindex="-1"
        onclick={oncerrar}
      >
        <Icono nombre="cerrar" />
      </button>
    </header>
    <div data-contenido class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
      {#if error}
        <div role="alert" class="mb-3 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
          <Icono nombre="alerta" clase="mt-px" />
          <span>{error}</span>
        </div>
      {/if}
      {@render children()}
    </div>
    {#if pie}
      <footer class="flex shrink-0 items-center justify-end gap-2 border-t border-borde px-5 py-3">
        {@render pie()}
      </footer>
    {/if}
  </div>
</div>
