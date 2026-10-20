<script lang="ts">
  import { tick } from "svelte";
  import { formatearNumero, leerDecimal } from "../formato";

  // Campo numérico con formato español. El valor es un decimal canónico en texto ("1234.5"),
  // como lo serializa el backend. Mientras se edita se admite coma o punto como decimal (como en
  // FactuCont); al salir se muestra con miles y coma ("1.234,50"). Sin coma flotante.

  let {
    id,
    valor = $bindable(),
    decimales,
    sufijo,
    vacio = false,
    invalido = false,
    describedby,
    etiqueta,
    deshabilitado = false,
    soloLectura = false,
    clase = "",
    oncambio,
    onkeydown,
    onfocus,
  }: {
    id?: string;
    valor: string;
    /** Decimales al mostrarlo (sin editar); sin indicar, los que tenga. */
    decimales?: number;
    sufijo?: string;
    /** Admite dejarlo vacío (`valor` = ""). Si no, al vaciarlo vuelve al valor anterior. */
    vacio?: boolean;
    invalido?: boolean;
    describedby?: string;
    /** Nombre accesible cuando no hay `<label>` (rejillas). */
    etiqueta?: string;
    deshabilitado?: boolean;
    soloLectura?: boolean;
    clase?: string;
    oncambio?: (valor: string) => void;
    onkeydown?: (e: KeyboardEvent) => void;
    onfocus?: (e: FocusEvent) => void;
  } = $props();

  let enfocado = $state(false);
  let texto = $state("");
  let erroneo = $state(false);

  const mostrado = $derived(
    valor === "" || valor === null || valor === undefined
      ? ""
      : `${formatearNumero(valor, decimales)}${sufijo ? ` ${sufijo}` : ""}`,
  );

  function editable(v: string): string {
    return v ? v.replace(".", ",") : "";
  }

  function fijar(nuevo: string) {
    if (nuevo === valor) return;
    valor = nuevo;
    oncambio?.(nuevo);
  }

  async function alEnfocar(e: FocusEvent) {
    enfocado = true;
    erroneo = false;
    texto = editable(valor);
    onfocus?.(e);
    await tick();
    (e.target as HTMLInputElement).select();
  }

  function alEscribir(e: Event) {
    const entrada = e.target as HTMLInputElement;
    const limpio = entrada.value.replace(/[^\d,.\-+]/g, "");
    if (limpio !== entrada.value) entrada.value = limpio;
    texto = limpio;
    const leido = leerDecimal(limpio);
    erroneo = leido === null && !(vacio && limpio.trim() === "") && limpio.trim() !== "";
    if (leido !== null) fijar(leido);
    else if (vacio && limpio.trim() === "") fijar("");
  }

  function alSalir() {
    enfocado = false;
    erroneo = false;
  }
</script>

<input
  {id}
  type="text"
  inputmode="decimal"
  autocomplete="off"
  spellcheck="false"
  class={["entrada text-right tabular-nums", clase]}
  value={enfocado ? texto : mostrado}
  disabled={deshabilitado}
  readonly={soloLectura}
  aria-label={etiqueta}
  aria-invalid={invalido || erroneo ? "true" : undefined}
  aria-describedby={describedby}
  onfocus={alEnfocar}
  oninput={alEscribir}
  onblur={alSalir}
  {onkeydown}
/>
