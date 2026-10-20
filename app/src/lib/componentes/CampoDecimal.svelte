<script lang="ts">
  import { formatear, interpretar } from "../decimal";

  // Campo numérico con formato español ("1.234,56"). El valor enlazado es el decimal en texto con
  // punto, como lo intercambia el backend ("1234.56"), o "" si el campo es opcional y está vacío.
  // Mientras tiene el foco se edita sin separador de miles; al salir se interpreta y se formatea.
  // Un texto que no es un número no cambia el valor y deja el campo marcado.

  let {
    id,
    valor = $bindable(),
    decimales = 0,
    opcional = false,
    sufijo,
    invalido = false,
    describedby,
    soloLectura = false,
    etiquetaAccesible,
    oncambio,
  }: {
    id: string;
    valor: string;
    /** Decimales mínimos que se muestran (los escritos de más se conservan). */
    decimales?: number;
    /** Admite quedar vacío (valor ""); si no, vacío equivale a 0. */
    opcional?: boolean;
    sufijo?: string;
    invalido?: boolean;
    describedby?: string;
    soloLectura?: boolean;
    etiquetaAccesible?: string;
    /** Se llama al confirmar un valor distinto (al salir del campo o con Intro). */
    oncambio?: (valor: string) => void;
  } = $props();

  let enfocado = $state(false);
  let texto = $state("");
  let erroneo = $state(false);

  // Fuera de edición el texto sigue al valor (p. ej. precios recalculados por el backend).
  $effect(() => {
    if (!enfocado) texto = formatear(valor, decimales);
  });

  function alEnfocar(e: FocusEvent) {
    enfocado = true;
    texto = formatear(valor, 0, false);
    const campo = e.currentTarget as HTMLInputElement;
    requestAnimationFrame(() => campo.select());
  }

  function confirmar() {
    const interpretado = interpretar(texto);
    if (interpretado === null) {
      erroneo = true;
      return;
    }
    erroneo = false;
    const nuevo = interpretado === "" && !opcional ? "0" : interpretado;
    if (nuevo !== valor) {
      valor = nuevo;
      oncambio?.(nuevo);
    }
  }

  function alSalir() {
    confirmar();
    enfocado = false;
    if (!erroneo) texto = formatear(valor, decimales);
  }

  function alPulsar(e: KeyboardEvent) {
    if (e.key === "Enter") confirmar();
  }
</script>

<div class="relative">
  <input
    {id}
    class={["entrada text-right tabular-nums", sufijo && "pr-7"]}
    inputmode="decimal"
    autocomplete="off"
    spellcheck="false"
    readonly={soloLectura}
    tabindex={soloLectura ? -1 : undefined}
    aria-label={etiquetaAccesible}
    aria-invalid={invalido || erroneo ? "true" : undefined}
    aria-describedby={describedby}
    title={erroneo ? "No es un número: escribe, por ejemplo, 1.234,56" : undefined}
    bind:value={texto}
    onfocus={alEnfocar}
    onblur={alSalir}
    onkeydown={alPulsar}
  />
  {#if sufijo}
    <span class="pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2 text-[12px] text-texto-2">{sufijo}</span>
  {/if}
</div>

<style>
  input[readonly] {
    background: var(--fondo);
    color: var(--texto-secundario);
  }
</style>
