<script lang="ts">
  import { tick } from "svelte";
  import { fecha as formatoFecha, hoy, isoDe, leerFecha } from "../formato";
  import Icono from "./Icono.svelte";

  // Campo de fecha propio (el <input type=date> de WebKitGTK no sigue el tema): se teclea
  // «dd/mm/aaaa» (también «1/3», «010326»…) o se elige en el calendario.
  // Teclado: + / − suman o restan un día, Alt+↓ abre el calendario; en él, flechas, RePág/AvPág
  // (mes), Intro elige y Esc cierra.

  const DIAS = ["L", "M", "X", "J", "V", "S", "D"];
  const MESES = [
    "enero", "febrero", "marzo", "abril", "mayo", "junio",
    "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre",
  ];

  let {
    id,
    valor = $bindable(),
    vacio = false,
    invalido = false,
    describedby,
    placeholder = "dd/mm/aaaa",
    oncambio,
  }: {
    id: string;
    valor: string | null;
    /** Admite dejar la fecha en blanco. */
    vacio?: boolean;
    invalido?: boolean;
    describedby?: string;
    placeholder?: string;
    oncambio?: (valor: string | null) => void;
  } = $props();

  let texto = $state(formatoFecha(valor));
  let erroneo = $state(false);
  let abierto = $state(false);
  let activo = $state(hoy());
  let entrada: HTMLInputElement;
  let calendario = $state<HTMLDivElement>();

  // Último valor mostrado: si el valor cambia desde fuera (otro registro, valor propuesto), se muestra.
  let mostrado: string | null = valor;
  $effect(() => {
    if (valor !== mostrado) {
      mostrado = valor;
      texto = formatoFecha(valor);
      erroneo = false;
    }
  });

  const mesVisible = $derived(activo.slice(0, 7));
  const celdas = $derived.by(() => {
    const [a, m] = mesVisible.split("-").map(Number);
    const primero = (new Date(a, m - 1, 1).getDay() + 6) % 7;
    return Array.from({ length: 42 }, (_, i) => {
      const d = new Date(a, m - 1, 1 - primero + i);
      return { iso: isoDe(d.getFullYear(), d.getMonth() + 1, d.getDate()), dia: d.getDate(), fuera: d.getMonth() !== m - 1 };
    });
  });

  function fijar(nuevo: string | null) {
    mostrado = nuevo;
    texto = formatoFecha(nuevo);
    erroneo = false;
    if (nuevo !== valor) {
      valor = nuevo;
      oncambio?.(nuevo);
    }
  }

  function confirmarTexto() {
    if (!texto.trim()) {
      if (vacio) fijar(null);
      else erroneo = true;
      return;
    }
    const leida = leerFecha(texto, valor ? Number(valor.slice(0, 4)) : undefined);
    if (leida) fijar(leida);
    else erroneo = true;
  }

  function sumar(iso: string, dias: number): string {
    const [a, m, d] = iso.split("-").map(Number);
    const f = new Date(a, m - 1, d + dias);
    return isoDe(f.getFullYear(), f.getMonth() + 1, f.getDate());
  }

  function sumarMeses(iso: string, meses: number): string {
    const [a, m, d] = iso.split("-").map(Number);
    const ultimo = new Date(a, m - 1 + meses + 1, 0).getDate();
    const f = new Date(a, m - 1 + meses, Math.min(d, ultimo));
    return isoDe(f.getFullYear(), f.getMonth() + 1, f.getDate());
  }

  async function abrir() {
    confirmarTexto();
    activo = valor ?? hoy();
    abierto = true;
    await tick();
    calendario?.focus();
  }

  function cerrar(enfocar = true) {
    abierto = false;
    if (enfocar) entrada.focus();
  }

  function elegir(iso: string) {
    fijar(iso);
    cerrar();
  }

  function teclaCampo(e: KeyboardEvent) {
    if ((e.altKey && e.key === "ArrowDown") || e.key === "F4") {
      e.preventDefault();
      abrir();
    } else if ((e.key === "+" || e.key === "-") && !e.ctrlKey) {
      e.preventDefault();
      confirmarTexto();
      fijar(sumar(valor ?? hoy(), e.key === "+" ? 1 : -1));
    } else if (e.key === "Enter") {
      confirmarTexto();
    }
  }

  function teclaCalendario(e: KeyboardEvent) {
    const movimientos: Record<string, () => string> = {
      ArrowLeft: () => sumar(activo, -1),
      ArrowRight: () => sumar(activo, 1),
      ArrowUp: () => sumar(activo, -7),
      ArrowDown: () => sumar(activo, 7),
      PageUp: () => sumarMeses(activo, -1),
      PageDown: () => sumarMeses(activo, 1),
      Home: () => hoy(),
    };
    if (movimientos[e.key]) {
      e.preventDefault();
      activo = movimientos[e.key]();
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      elegir(activo);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      cerrar();
    } else if (e.key === "Tab") {
      cerrar(false);
    }
  }

  function fuera(e: PointerEvent) {
    if (abierto && !entrada.parentElement?.parentElement?.contains(e.target as Node)) cerrar(false);
  }
</script>

<svelte:window onpointerdown={fuera} />

<div class="relative">
  <div class="relative">
    <input
      bind:this={entrada}
      {id}
      class="entrada pr-8 tabular-nums"
      autocomplete="off"
      spellcheck="false"
      inputmode="numeric"
      {placeholder}
      bind:value={texto}
      onblur={confirmarTexto}
      onkeydown={teclaCampo}
      oninput={() => (erroneo = false)}
      aria-invalid={invalido || erroneo ? "true" : undefined}
      aria-describedby={describedby}
    />
    <button
      type="button"
      tabindex="-1"
      class="absolute top-1/2 right-1 grid size-6 -translate-y-1/2 place-items-center rounded text-texto-2 hover:bg-fondo hover:text-texto"
      title="Calendario (Alt+↓)"
      aria-label="Abrir calendario"
      onclick={() => (abierto ? cerrar() : abrir())}
    >
      <Icono nombre="calendario" tamano={14} />
    </button>
  </div>

  {#if abierto}
    <div
      bind:this={calendario}
      role="grid"
      tabindex="0"
      aria-label="Calendario"
      aria-activedescendant="{id}-dia-{activo}"
      onkeydown={teclaCalendario}
      class="absolute top-full left-0 z-30 mt-1 w-64 rounded-md border border-borde bg-superficie p-2 shadow-panel outline-none"
    >
      <div class="mb-1 flex items-center justify-between">
        <button type="button" tabindex="-1" class="boton-mini" aria-label="Mes anterior" onclick={() => (activo = sumarMeses(activo, -1))}>‹</button>
        <span class="text-[13px] font-medium capitalize">{MESES[Number(mesVisible.slice(5, 7)) - 1]} {mesVisible.slice(0, 4)}</span>
        <button type="button" tabindex="-1" class="boton-mini" aria-label="Mes siguiente" onclick={() => (activo = sumarMeses(activo, 1))}>›</button>
      </div>
      <div class="grid grid-cols-7 text-center text-[11px] text-texto-2" role="row">
        {#each DIAS as dia (dia)}<span role="columnheader" class="py-1">{dia}</span>{/each}
      </div>
      <div class="grid grid-cols-7 gap-0.5" role="rowgroup">
        {#each celdas as celda (celda.iso)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <span
            id="{id}-dia-{celda.iso}"
            role="gridcell"
            tabindex="-1"
            aria-selected={celda.iso === valor}
            onclick={() => elegir(celda.iso)}
            class={[
              "grid h-7 place-items-center rounded text-[12px] tabular-nums",
              celda.fuera && "text-texto-2 opacity-60",
              celda.iso === activo && "ring-1 ring-acento",
              celda.iso === valor ? "bg-acento font-semibold text-sobre-acento" : "hover:bg-fondo",
              celda.iso === hoy() && celda.iso !== valor && "font-semibold text-acento",
            ]}
          >
            {celda.dia}
          </span>
        {/each}
      </div>
      <div class="mt-1.5 flex justify-between border-t border-borde pt-1.5">
        <button type="button" tabindex="-1" class="boton-mini px-2" onclick={() => elegir(hoy())}>Hoy</button>
        {#if vacio}
          <button type="button" tabindex="-1" class="boton-mini px-2" onclick={() => { fijar(null); cerrar(); }}>Sin fecha</button>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .boton-mini {
    display: inline-grid;
    place-items: center;
    min-width: 1.75rem;
    height: 1.625rem;
    border-radius: 0.25rem;
    font-size: 13px;
    color: var(--texto-secundario);
  }
  .boton-mini:hover {
    background: var(--fondo);
    color: var(--texto);
  }
</style>
