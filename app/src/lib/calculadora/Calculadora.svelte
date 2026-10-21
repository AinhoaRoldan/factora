<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import Icono from "../componentes/Icono.svelte";
  import { calculadora } from "./calculadora.svelte";
  import { evaluar, leer, limpiar, mostrar, textoExpresion, type Elemento, type Operador } from "./motor";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialCalculadora, tutorialCalculadoraCampo } from "./tutorial";

  // Abierta desde un campo, el tutorial no hace la cuenta de ejemplo (se perdería el número del campo).
  usarTutorial(calculadora.destino ? tutorialCalculadoraCampo : tutorialCalculadora);

  // Calculadora de escritorio (Otros → Calculadora de FactuCont). Ventana flotante que se puede
  // mover; se maneja entera con el teclado:
  //   0-9 , .  + - * /  ( )   Intro o = calcula   Ctrl+Intro calcula y vuelca en el campo
  //   Retroceso borra un dígito   C borra el número   Inicio borra todo (AC)   S cambia el signo
  //   I guarda en memoria (Min)   R recupera (MR)   Ctrl++ suma a memoria   Ctrl+− resta   E = 166,386
  //   Esc cierra sin volcar.

  const PESETAS_POR_EURO = 166.386;

  let expresion = $state<Elemento[]>([]);
  let entrada = $state("0");
  /** El número de la pantalla aún no se ha añadido a la expresión. */
  let pendiente = $state(false);
  /** La próxima cifra empieza un número nuevo. */
  let nueva = $state(true);
  let memoria = $state<number | null>(null);
  let ultimaOperacion = $state("");
  let pulsada = $state<string | null>(null);
  let panel: HTMLDivElement;
  let posicion = $state({ x: 0, y: 0 });

  onMount(() => {
    const inicial = Number.parseFloat(calculadora.inicial);
    if (Number.isFinite(inicial) && inicial !== 0) {
      entrada = mostrar(inicial);
      pendiente = true;
    }
    posicion = { x: window.innerWidth - 300, y: 72 };
    panel.focus();
  });

  const ultimo = $derived(expresion[expresion.length - 1]);
  const abiertos = $derived(expresion.filter((e) => e.tipo === "abre").length - expresion.filter((e) => e.tipo === "cierra").length);

  function numero(): Elemento {
    return { tipo: "num", valor: leer(entrada) };
  }

  function cifra(c: string) {
    if (entrada === "Error") entrada = "0";
    if (nueva) {
      entrada = c === "," ? "0," : c;
      nueva = false;
    } else if (c === ",") {
      if (!entrada.includes(",")) entrada += ",";
    } else if (entrada.replace(/[-,]/g, "").length < 15) {
      entrada = entrada === "0" ? c : entrada === "-0" ? `-${c}` : entrada + c;
    }
    pendiente = true;
  }

  function operador(op: Operador) {
    if (pendiente) {
      expresion.push(numero());
      pendiente = false;
    } else if (ultimo?.tipo === "op") {
      expresion[expresion.length - 1] = { tipo: "op", op };
      return;
    } else if (!ultimo || ultimo.tipo === "abre") {
      expresion.push(numero());
    }
    expresion.push({ tipo: "op", op });
    nueva = true;
  }

  function abre() {
    if (pendiente) {
      expresion.push(numero(), { tipo: "op", op: "*" });
      pendiente = false;
    }
    expresion.push({ tipo: "abre" });
    nueva = true;
  }

  function cierra() {
    if (abiertos <= 0) return;
    if (pendiente || ultimo?.tipo === "op" || ultimo?.tipo === "abre") expresion.push(numero());
    expresion.push({ tipo: "cierra" });
    pendiente = false;
    nueva = true;
  }

  function igual(): number {
    if (pendiente || !ultimo || ultimo.tipo === "op" || ultimo.tipo === "abre") expresion.push(numero());
    const resultado = evaluar(expresion);
    ultimaOperacion = `${textoExpresion(expresion)}${")".repeat(Math.max(0, abiertos))} =`;
    expresion = [];
    entrada = mostrar(resultado);
    pendiente = Number.isFinite(resultado);
    nueva = true;
    return resultado;
  }

  function borrarNumero() {
    entrada = "0";
    nueva = true;
    pendiente = false;
  }

  function borrarTodo() {
    expresion = [];
    ultimaOperacion = "";
    borrarNumero();
  }

  function retroceso() {
    if (nueva || entrada === "Error") return;
    entrada = entrada.length <= 1 || (entrada.length === 2 && entrada.startsWith("-")) ? "0" : entrada.slice(0, -1);
  }

  function signo() {
    if (entrada === "Error") return;
    entrada = entrada.startsWith("-") ? entrada.slice(1) : entrada === "0" ? entrada : `-${entrada}`;
    pendiente = true;
  }

  function fijar(valor: number) {
    entrada = mostrar(valor);
    pendiente = true;
    nueva = true;
  }

  function memoriaMas(signo: 1 | -1) {
    memoria = limpiar((memoria ?? 0) + signo * leer(entrada));
    nueva = true;
  }

  function volcar() {
    const resultado = igual();
    if (Number.isFinite(resultado)) calculadora.volcar(String(limpiar(resultado)));
  }

  function accion(clave: string) {
    pulsada = clave;
    setTimeout(() => (pulsada = pulsada === clave ? null : pulsada), 120);
    const acciones: Record<string, () => void> = {
      "+": () => operador("+"),
      "-": () => operador("-"),
      "*": () => operador("*"),
      "/": () => operador("/"),
      "(": abre,
      ")": cierra,
      "=": () => igual(),
      C: borrarNumero,
      AC: borrarTodo,
      "⌫": retroceso,
      "±": signo,
      E: () => fijar(PESETAS_POR_EURO),
      Min: () => {
        memoria = leer(entrada);
        nueva = true;
      },
      MR: () => memoria !== null && fijar(memoria),
      "M+": () => memoriaMas(1),
      "M−": () => memoriaMas(-1),
      Volcar: volcar,
    };
    if (/^[0-9,]$/.test(clave)) cifra(clave);
    else acciones[clave]?.();
  }

  function teclado(e: KeyboardEvent) {
    const k = e.key;
    let clave: string | null = null;
    if (e.ctrlKey && k === "Enter") clave = calculadora.destino ? "Volcar" : "=";
    else if (e.ctrlKey && (k === "+" || k === "Add")) clave = "M+";
    else if (e.ctrlKey && (k === "-" || k === "Subtract")) clave = "M−";
    else if (e.ctrlKey || e.altKey || e.metaKey) return;
    else if (/^[0-9]$/.test(k)) clave = k;
    else if (k === "," || k === "." || k === "Decimal") clave = ",";
    else if (["+", "-", "*", "/", "(", ")"].includes(k)) clave = k;
    else if (k === "Enter" || k === "=") clave = "=";
    else if (k === "Backspace") clave = "⌫";
    else if (k === "Delete" || k.toLowerCase() === "c") clave = "C";
    else if (k === "Home") clave = "AC";
    else if (k.toLowerCase() === "s") clave = "±";
    else if (k.toLowerCase() === "e") clave = "E";
    else if (k.toLowerCase() === "i") clave = "Min";
    else if (k.toLowerCase() === "r") clave = "MR";
    else if (k === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      calculadora.cerrar();
      return;
    }
    if (clave) {
      e.preventDefault();
      e.stopPropagation();
      accion(clave);
    }
  }

  function arrastrar(e: PointerEvent) {
    if ((e.target as HTMLElement).closest("button")) return;
    const inicio = { x: e.clientX - posicion.x, y: e.clientY - posicion.y };
    const mover = (m: PointerEvent) => {
      posicion = {
        x: Math.min(Math.max(0, m.clientX - inicio.x), window.innerWidth - 260),
        y: Math.min(Math.max(0, m.clientY - inicio.y), window.innerHeight - 120),
      };
    };
    const soltar = () => {
      window.removeEventListener("pointermove", mover);
      window.removeEventListener("pointerup", soltar);
    };
    window.addEventListener("pointermove", mover);
    window.addEventListener("pointerup", soltar);
  }

  type Tecla = { clave: string; etiqueta?: string; clase?: string; titulo?: string };
  const teclas: Tecla[] = [
    { clave: "Min", clase: "memoria", titulo: "Guardar en memoria (I)" },
    { clave: "MR", clase: "memoria", titulo: "Recuperar memoria (R)" },
    { clave: "M+", clase: "memoria", titulo: "Sumar a memoria (Ctrl++)" },
    { clave: "M−", clase: "memoria", titulo: "Restar de memoria (Ctrl+−)" },
    { clave: "AC", clase: "borrar", titulo: "Borrar todo (Inicio)" },
    { clave: "7" }, { clave: "8" }, { clave: "9" },
    { clave: "/", etiqueta: "÷", clase: "operador" },
    { clave: "C", clase: "borrar", titulo: "Borrar el número (C)" },
    { clave: "4" }, { clave: "5" }, { clave: "6" },
    { clave: "*", etiqueta: "×", clase: "operador" },
    { clave: "⌫", clase: "borrar", titulo: "Borrar una cifra (Retroceso)" },
    { clave: "1" }, { clave: "2" }, { clave: "3" },
    { clave: "-", etiqueta: "−", clase: "operador" },
    { clave: "(", clase: "operador" },
    { clave: "0" }, { clave: "," },
    { clave: "±", titulo: "Cambiar el signo (S)" },
    { clave: "+", clase: "operador" },
    { clave: ")", clase: "operador" },
  ];
</script>

<div
  bind:this={panel}
  role="dialog"
  aria-label="Calculadora"
  tabindex="-1"
  onkeydown={teclado}
  data-tutorial="calc"
  transition:fly={{ y: -8, duration: 120 }}
  style="left: {posicion.x}px; top: {posicion.y}px"
  class="calculadora fixed z-50 w-[260px] rounded-lg border border-borde bg-superficie shadow-panel outline-none"
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <header class="flex h-9 cursor-move items-center gap-2 border-b border-borde px-3" onpointerdown={arrastrar} data-tutorial="calc-titulo">
    <Icono nombre="calculadora" tamano={14} clase="text-texto-2" />
    <span class="text-[12px] font-semibold">Calculadora</span>
    {#if memoria !== null}
      <span class="rounded bg-acento-suave px-1 text-[10px] font-semibold text-texto" title="Memoria: {mostrar(memoria)}">M</span>
    {/if}
    <button
      type="button"
      tabindex="-1"
      class="ml-auto grid size-6 place-items-center rounded text-texto-2 hover:bg-fondo hover:text-texto"
      aria-label="Cerrar"
      title="Cerrar (Esc)"
      data-tutorial="calc-cerrar"
      onclick={() => calculadora.cerrar()}
    >
      <Icono nombre="cerrar" tamano={14} />
    </button>
  </header>

  <div class="px-3 pt-2.5">
    <div class="rounded-md border border-borde bg-fondo px-2.5 py-1.5 text-right" data-tutorial="calc-pantalla">
      <div class="h-4 truncate text-[11px] text-texto-2 tabular-nums" aria-hidden="true">
        {expresion.length ? `${textoExpresion(expresion)}${abiertos > 0 ? " " + ")".repeat(abiertos) : ""}` : ultimaOperacion}
      </div>
      <output class="block truncate text-[24px] leading-8 font-semibold tabular-nums" aria-live="polite">{entrada}</output>
    </div>
    {#if calculadora.destino}
      <p class="mt-1 truncate text-[11px] text-texto-2">Ctrl+Intro vuelca en «{calculadora.destino}»</p>
    {/if}
  </div>

  <div class="grid grid-cols-5 gap-1 p-3" data-tutorial="calc-teclado">
    {#each teclas as t (t.clave)}
      <button
        type="button"
        tabindex="-1"
        title={t.titulo}
        data-tecla={t.clave}
        class={["tecla-calc", t.clase, pulsada === t.clave && "pulsada"]}
        onpointerdown={(e) => e.preventDefault()}
        onclick={() => accion(t.clave)}
      >
        {t.etiqueta ?? t.clave}
      </button>
    {/each}
    <button
      type="button"
      tabindex="-1"
      data-tecla="="
      class={["tecla-calc igual", calculadora.destino ? "col-span-3" : "col-span-5", pulsada === "=" && "pulsada"]}
      onpointerdown={(e) => e.preventDefault()}
      onclick={() => accion("=")}
    >
      =
    </button>
    {#if calculadora.destino}
      <button
        type="button"
        tabindex="-1"
        title="Calcular y volcar en el campo (Ctrl+Intro)"
        data-tecla="Volcar"
        class={["tecla-calc volcar col-span-2", pulsada === "Volcar" && "pulsada"]}
        onpointerdown={(e) => e.preventDefault()}
        onclick={() => accion("Volcar")}
      >
        Volcar
      </button>
    {/if}
  </div>
</div>

<style>
  .calculadora:focus-visible {
    outline: none;
    box-shadow:
      0 0 0 2px color-mix(in srgb, var(--acento) 40%, transparent),
      var(--sombra);
  }
  .tecla-calc {
    height: 2.125rem;
    border: 1px solid var(--borde);
    border-bottom-width: 2px;
    border-radius: 0.375rem;
    background: var(--superficie);
    color: var(--texto);
    font-size: 14px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    transition: background-color 0.08s;
  }
  .tecla-calc:hover {
    background: var(--fondo);
  }
  .tecla-calc.pulsada,
  .tecla-calc:active {
    background: var(--acento-suave);
    border-bottom-width: 1px;
  }
  .tecla-calc.operador {
    color: var(--acento);
    font-weight: 600;
  }
  .tecla-calc.memoria,
  .tecla-calc.borrar {
    font-size: 12px;
    color: var(--texto-secundario);
  }
  .tecla-calc.igual,
  .tecla-calc.volcar {
    border-color: transparent;
    background: var(--acento);
    color: var(--sobre-acento);
    font-weight: 600;
  }
  .tecla-calc.volcar {
    background: color-mix(in srgb, var(--acento) 80%, var(--texto));
    font-size: 13px;
  }
  .tecla-calc.igual:hover,
  .tecla-calc.volcar:hover {
    background: var(--acento-hover);
  }
</style>
