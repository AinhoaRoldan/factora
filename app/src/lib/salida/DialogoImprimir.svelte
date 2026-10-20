<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";

  // Imprimir un documento: el PDF se abre en el visor del sistema, desde donde se elige la
  // impresora (diferencia intencionada con FactuCont, que imprimía directamente). Qué ejemplar
  // es original, copia o duplicado lo decide el backend según las impresiones anteriores.

  let {
    id,
    descripcion,
    onhecho,
    oncerrar,
  }: {
    id: number;
    /** «la factura 2600007». */
    descripcion: string;
    onhecho: (ruta: string) => void;
    oncerrar: () => void;
  } = $props();

  let copias = $state(1);
  let imprimiendo = $state(false);
  let error = $state<string | null>(null);
  let botonImprimir = $state<HTMLButtonElement>();

  // Intro imprime al momento: el foco empieza en «Imprimir» (1-5 cambian los ejemplares).
  onMount(async () => {
    await tick();
    botonImprimir?.focus();
  });

  async function imprimir() {
    if (imprimiendo) return;
    imprimiendo = true;
    error = null;
    try {
      onhecho(await api.impresion.imprimir(id, copias));
    } catch (e) {
      error = mensajeError(e);
    } finally {
      imprimiendo = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    const boton = e.target instanceof HTMLButtonElement && e.target.getAttribute("role") !== "radio" && e.target !== botonImprimir;
    if (e.key === "Enter" && !e.defaultPrevented && !boton) {
      e.preventDefault();
      imprimir();
    } else if (/^[1-5]$/.test(e.key)) {
      copias = Number(e.key);
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div onkeydown={teclado}>
  <Dialogo titulo="Imprimir" descripcion="Se generará el PDF de {descripcion} y se abrirá en el visor para imprimirlo." ancho={440} {error} {oncerrar}>
    <div class="flex flex-col gap-3">
      <div class="flex items-center gap-3">
        <span class="w-32 text-[12px] font-medium text-texto-2">Ejemplares</span>
        <Segmentado etiqueta="Ejemplares" opciones={[1, 2, 3, 4, 5].map((n) => ({ valor: n, etiqueta: String(n) }))} bind:valor={copias} />
      </div>
      <p class="text-[12px] leading-5 text-texto-2">
        El primer ejemplar sale como <strong class="font-semibold text-texto">original</strong> y los demás como
        <strong class="font-semibold text-texto">copia</strong>. Si el documento ya se imprimió, todos salen como
        <strong class="font-semibold text-texto">duplicado</strong>.
      </p>
    </div>
    {#snippet pie()}
      <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
      <button bind:this={botonImprimir} type="button" class="boton boton-primario" disabled={imprimiendo} onclick={imprimir}>
        <Icono nombre="imprimir" /> {imprimiendo ? "Generando…" : "Imprimir"} <kbd>Intro</kbd>
      </button>
    {/snippet}
  </Dialogo>
</div>
