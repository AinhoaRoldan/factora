<script lang="ts">
  import { importeEditable, leerImporte } from "../numeros";
  import { calculadora } from "../calculadora/calculadora.svelte";
    import Icono from "./Icono.svelte";

  // Campo de importe: se escribe con coma decimal («1.234,5», «-3,50») y guarda el texto decimal
  // que espera el backend («1234.5»). F9 o el botón abren la calculadora, que vuelca aquí el
  // resultado con Ctrl+Intro (como el icono de acceso rápido de FactuCont).
  let {
    id,
    valor = $bindable(),
    etiqueta = "importe",
    negativos = true,
    invalido = false,
    describedby,
    oncambio,
  }: {
    id: string;
    valor: string;
    /** Nombre del campo para la calculadora. */
    etiqueta?: string;
    negativos?: boolean;
    invalido?: boolean;
    describedby?: string;
    oncambio?: (valor: string) => void;
  } = $props();

  let texto = $state(importeEditable(valor));
  let erroneo = $state(false);
  let entrada: HTMLInputElement;

  let mostrado = valor;
  $effect(() => {
    if (valor !== mostrado) {
      mostrado = valor;
      texto = importeEditable(valor);
      erroneo = false;
    }
  });

  function fijar(nuevo: string) {
    mostrado = nuevo;
    texto = importeEditable(nuevo);
    erroneo = false;
    if (nuevo !== valor) {
      valor = nuevo;
      oncambio?.(nuevo);
    }
  }

  function confirmar() {
    const leido = texto.trim() ? leerImporte(texto) : "0";
    if (leido === null || (!negativos && leido.startsWith("-"))) erroneo = true;
    else fijar(leido);
  }

  function abrirCalculadora() {
    confirmar();
    calculadora.abrir(valor, {
      etiqueta,
      volcar: (resultado) => {
        fijar(negativos ? resultado : resultado.replace(/^-/, ""));
        entrada.focus();
      },
    });
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "F9") {
      e.preventDefault();
      e.stopPropagation();
      abrirCalculadora();
    } else if (e.key === "Enter") {
      confirmar();
    }
  }
</script>

<div class="relative">
  <input
    bind:this={entrada}
    {id}
    class="entrada pr-8 text-right tabular-nums"
    autocomplete="off"
    spellcheck="false"
    inputmode="decimal"
    bind:value={texto}
    onblur={confirmar}
    onkeydown={teclado}
    oninput={() => (erroneo = false)}
    aria-invalid={invalido || erroneo ? "true" : undefined}
    aria-describedby={describedby}
  />
  <button
    type="button"
    tabindex="-1"
    class="absolute top-1/2 right-1 grid size-6 -translate-y-1/2 place-items-center rounded text-texto-2 hover:bg-fondo hover:text-texto"
    title="Calculadora (F9)"
    aria-label="Abrir la calculadora"
    onclick={abrirCalculadora}
  >
    <Icono nombre="calculadora" tamano={14} />
  </button>
</div>
