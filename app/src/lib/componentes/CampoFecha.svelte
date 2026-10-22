<script lang="ts">
  import { tick } from "svelte";
  import Icono from "./Icono.svelte";
  import { deIso, fechaIso, formatearFecha, hoyIso, leerFecha, sumarDias, sumarMeses } from "../numeros";

  // Campo de fecha propio (el <input type=date> de WebKitGTK no sigue el tema ni el teclado de
  // FactuCont). En el campo: d/m/aaaa, d/m, d; H = hoy; ↑↓ día; Ctrl+↑↓ mes; Ctrl+Inicio/Fin
  // primer/último día del mes; Ctrl+Intro o Alt+↓ abre el calendario. En el calendario: ←→ día,
  // ↑↓ semana, RePág/AvPág mes, Ctrl+RePág/AvPág año, Inicio/Fin semana, H hoy, Intro elige, Esc cierra.

  const MESES = [
    "enero", "febrero", "marzo", "abril", "mayo", "junio",
    "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre",
  ];
  const DIAS = ["L", "M", "X", "J", "V", "S", "D"];

  let {
    id,
    valor = $bindable(),
    opcional = false,
    invalido = false,
    describedby,
    etiqueta,
    deshabilitado = false,
    clase = "",
    placeholder = "dd/mm/aaaa",
    oncambio,
  }: {
    id: string;
    /** Fecha ISO ("2026-10-20"); `null` solo si es `opcional`. */
    valor: string | null;
    opcional?: boolean;
    invalido?: boolean;
    describedby?: string;
    etiqueta?: string;
    deshabilitado?: boolean;
    clase?: string;
    /** Texto del campo vacío (p. ej. «Cualquiera» en un filtro opcional). */
    placeholder?: string;
    oncambio?: (valor: string | null) => void;
  } = $props();

  let entrada: HTMLInputElement;
  let enfocado = $state(false);
  let texto = $state("");
  let erroneo = $state(false);
  let abierto = $state(false);
  /** Día resaltado en el calendario. */
  let cursor = $state(hoyIso());
  let posicion = $state({ x: 0, y: 0, arriba: false });

  const mostrado = $derived(formatearFecha(valor));
  const idCalendario = $derived(`${id}-calendario`);

  const semanas = $derived.by(() => {
    const primero = deIso(cursor);
    primero.setDate(1);
    const desfase = (primero.getDay() + 6) % 7;
    const inicio = sumarDias(fechaIso(primero), -desfase);
    return Array.from({ length: 6 }, (_, s) => Array.from({ length: 7 }, (_, d) => sumarDias(inicio, s * 7 + d)));
  });
  const mesCursor = $derived(deIso(cursor).getMonth());
  const tituloMes = $derived(`${MESES[mesCursor]} ${deIso(cursor).getFullYear()}`);

  function fijar(nuevo: string | null) {
    if (nuevo === valor) return;
    valor = nuevo;
    oncambio?.(nuevo);
  }

  function alEnfocar() {
    enfocado = true;
    erroneo = false;
    texto = mostrado;
    tick().then(() => entrada.select());
  }

  function confirmarTexto(): boolean {
    if (texto.trim() === "") {
      if (opcional) {
        fijar(null);
        return true;
      }
      texto = mostrado;
      return false;
    }
    const leida = leerFecha(texto, valor ?? hoyIso());
    if (leida === null) {
      erroneo = true;
      return false;
    }
    fijar(leida);
    texto = formatearFecha(leida);
    return true;
  }

  function alSalir() {
    if (abierto) return;
    confirmarTexto();
    enfocado = false;
    erroneo = false;
  }

  function mover(nueva: string) {
    fijar(nueva);
    texto = formatearFecha(nueva);
    tick().then(() => entrada.select());
  }

  function finDeMes(iso: string): string {
    const f = deIso(iso);
    return fechaIso(new Date(f.getFullYear(), f.getMonth() + 1, 0));
  }

  function alPulsar(e: KeyboardEvent) {
    const base = leerFecha(texto, valor ?? hoyIso()) ?? valor ?? hoyIso();
    if ((e.key === "Enter" && e.ctrlKey) || (e.key === "ArrowDown" && e.altKey)) {
      e.preventDefault();
      e.stopPropagation();
      abrir();
      return;
    }
    if ((e.key === "h" || e.key === "H") && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      mover(hoyIso());
      return;
    }
    if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      e.preventDefault();
      const signo = e.key === "ArrowUp" ? 1 : -1;
      mover(e.ctrlKey ? sumarMeses(base, signo) : sumarDias(base, signo));
      return;
    }
    if (e.ctrlKey && (e.key === "Home" || e.key === "End")) {
      e.preventDefault();
      const f = deIso(base);
      if (e.shiftKey) mover(e.key === "Home" ? `${f.getFullYear()}-01-01` : `${f.getFullYear()}-12-31`);
      else mover(e.key === "Home" ? fechaIso(new Date(f.getFullYear(), f.getMonth(), 1)) : finDeMes(base));
      return;
    }
    if (e.key === "Enter") confirmarTexto();
  }

  async function abrir() {
    if (deshabilitado) return;
    confirmarTexto();
    cursor = valor ?? hoyIso();
    const r = entrada.getBoundingClientRect();
    const alto = 300;
    const arriba = window.innerHeight - r.bottom < alto && r.top > alto;
    posicion = { x: Math.min(r.left, window.innerWidth - 268), y: arriba ? r.top - 4 : r.bottom + 4, arriba };
    abierto = true;
    await tick();
    document.getElementById(idCalendario)?.focus();
  }

  function cerrar(enfocar = true) {
    abierto = false;
    if (enfocar) tick().then(() => entrada.focus());
  }

  function elegir(iso: string) {
    fijar(iso);
    texto = formatearFecha(iso);
    cerrar();
  }

  function alPulsarCalendario(e: KeyboardEvent) {
    const f = deIso(cursor);
    const desfase = (f.getDay() + 6) % 7;
    let nuevo: string | null = null;
    switch (e.key) {
      case "ArrowLeft":
        nuevo = sumarDias(cursor, -1);
        break;
      case "ArrowRight":
        nuevo = sumarDias(cursor, 1);
        break;
      case "ArrowUp":
        nuevo = sumarDias(cursor, -7);
        break;
      case "ArrowDown":
        nuevo = sumarDias(cursor, 7);
        break;
      case "PageUp":
        nuevo = sumarMeses(cursor, e.ctrlKey ? -12 : -1);
        break;
      case "PageDown":
        nuevo = sumarMeses(cursor, e.ctrlKey ? 12 : 1);
        break;
      case "Home":
        nuevo = sumarDias(cursor, -desfase);
        break;
      case "End":
        nuevo = sumarDias(cursor, 6 - desfase);
        break;
      case "h":
      case "H":
        nuevo = hoyIso();
        break;
      case "Enter":
      case " ":
        e.preventDefault();
        e.stopPropagation();
        elegir(cursor);
        return;
      case "Escape":
        e.preventDefault();
        e.stopPropagation();
        cerrar();
        return;
      case "Tab":
        e.preventDefault();
        cerrar();
        return;
      default:
        return;
    }
    e.preventDefault();
    e.stopPropagation();
    cursor = nuevo;
  }

  function alPulsarFuera(e: PointerEvent) {
    if (!abierto) return;
    const destino = e.target as Node;
    if (!document.getElementById(idCalendario)?.contains(destino) && !entrada.parentElement?.contains(destino)) {
      cerrar(false);
      enfocado = false;
    }
  }
</script>

<svelte:window onpointerdown={alPulsarFuera} />

<div class={["relative", clase]}>
  <input
    bind:this={entrada}
    {id}
    type="text"
    inputmode="numeric"
    autocomplete="off"
    spellcheck="false"
    {placeholder}
    class="entrada pr-8 tabular-nums"
    value={enfocado ? texto : mostrado}
    disabled={deshabilitado}
    aria-label={etiqueta}
    aria-invalid={invalido || erroneo ? "true" : undefined}
    aria-describedby={describedby}
    onfocus={alEnfocar}
    oninput={(e) => {
      texto = (e.target as HTMLInputElement).value;
      erroneo = false;
    }}
    onblur={alSalir}
    onkeydown={alPulsar}
  />
  <button
    type="button"
    tabindex="-1"
    class="absolute top-1/2 right-1 grid size-6 -translate-y-1/2 place-items-center rounded text-texto-2 hover:bg-fondo hover:text-texto"
    aria-label="Abrir el calendario (Ctrl+Intro)"
    title="Calendario (Ctrl+Intro)"
    disabled={deshabilitado}
    onclick={() => (abierto ? cerrar() : abrir())}
  >
    <Icono nombre="calendario" tamano={14} />
  </button>
</div>

{#if abierto}
  <div
    id={idCalendario}
    role="dialog"
    aria-label="Calendario"
    tabindex="-1"
    onkeydown={alPulsarCalendario}
    class="fixed z-50 w-64 rounded-lg border border-borde bg-superficie p-2 shadow-panel outline-none"
    style:left="{posicion.x}px"
    style:top={posicion.arriba ? undefined : `${posicion.y}px`}
    style:bottom={posicion.arriba ? `${window.innerHeight - posicion.y}px` : undefined}
  >
    <div class="mb-1 flex items-center justify-between">
      <button
        type="button"
        tabindex="-1"
        class="grid size-7 place-items-center rounded text-texto-2 hover:bg-fondo"
        aria-label="Mes anterior (RePág)"
        onclick={() => (cursor = sumarMeses(cursor, -1))}
      >
        <Icono nombre="izquierda" tamano={15} />
      </button>
      <span class="text-[13px] font-semibold first-letter:uppercase" aria-live="polite">{tituloMes}</span>
      <button
        type="button"
        tabindex="-1"
        class="grid size-7 place-items-center rounded text-texto-2 hover:bg-fondo"
        aria-label="Mes siguiente (AvPág)"
        onclick={() => (cursor = sumarMeses(cursor, 1))}
      >
        <Icono nombre="derecha" tamano={15} />
      </button>
    </div>
    <div role="grid" aria-label={tituloMes} class="grid grid-cols-7 gap-0.5 text-center text-[12px]">
      {#each DIAS as dia (dia)}
        <span role="columnheader" class="py-1 font-semibold text-texto-2">{dia}</span>
      {/each}
      {#each semanas as semana, s (s)}
        {#each semana as dia (dia)}
          <button
            type="button"
            tabindex="-1"
            role="gridcell"
            aria-selected={dia === valor}
            class={[
              "h-7 rounded tabular-nums",
              deIso(dia).getMonth() !== mesCursor && "text-texto-2 opacity-60",
              dia === cursor && "ring-2 ring-acento",
              dia === valor ? "bg-acento text-sobre-acento" : "hover:bg-fondo",
              dia === hoyIso() && dia !== valor && "font-bold text-acento",
            ]}
            onpointerdown={(e) => e.preventDefault()}
            onclick={() => elegir(dia)}
          >
            {deIso(dia).getDate()}
          </button>
        {/each}
      {/each}
    </div>
    <div class="mt-1.5 flex items-center justify-between border-t border-borde pt-1.5 text-[11px] text-texto-2">
      <button type="button" tabindex="-1" class="rounded px-1.5 py-0.5 hover:bg-fondo" onclick={() => elegir(hoyIso())}>
        Hoy <kbd>H</kbd>
      </button>
      <span><kbd>Intro</kbd> elegir · <kbd>Esc</kbd></span>
    </div>
  </div>
{/if}
