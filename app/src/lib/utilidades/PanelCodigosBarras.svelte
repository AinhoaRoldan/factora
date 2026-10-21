<script lang="ts">
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import type { CodigoBarras, Simbologia } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";

  // Prueba de códigos de barras: normaliza el código (EAN con su control) y lo dibuja como lo
  // imprimirán las etiquetas.
  const SIMBOLOGIAS: { valor: Simbologia; etiqueta: string }[] = [
    { valor: "ean13", etiqueta: "EAN-13" },
    { valor: "ean8", etiqueta: "EAN-8" },
    { valor: "code39", etiqueta: "Code39" },
    { valor: "optima", etiqueta: "Óptima (la más estrecha)" },
  ];

  let simbologia = $state<Simbologia>("ean13");
  let codigo = $state("2937");
  let texto = $state(true);
  let resultado = $state<CodigoBarras | null>(null);
  let svg = $state("");
  let error = $state<string | null>(null);
  let peticion = 0;

  $effect(() => {
    generar(simbologia, codigo, texto);
  });

  async function generar(s: Simbologia, c: string, conTexto: boolean) {
    const numero = ++peticion;
    if (!c.trim()) {
      resultado = null;
      svg = "";
      error = null;
      return;
    }
    try {
      const [r, dibujo] = await Promise.all([api.codigosBarras.normalizar(s, c), api.codigosBarras.svg(s, c, { texto: conTexto, modulo_mm: 0.33, alto_mm: 15 })]);
      if (numero !== peticion) return;
      resultado = r;
      svg = dibujo;
      error = null;
    } catch (e) {
      if (numero !== peticion) return;
      resultado = null;
      svg = "";
      error = mensajeError(e);
    }
  }
</script>

<div class="flex max-w-4xl flex-col gap-4">
  <section class="u-tarjeta">
    <h2 class="u-titulo">Códigos de barras</h2>
    <p class="u-texto">
      EAN-13 rellena con ceros hasta 12 dígitos y añade el dígito de control (2937 → 0000000029377); con 13 dígitos lo comprueba.
      Code39 admite cifras, mayúsculas, espacio y - . / + $ %.
    </p>
    <div class="mt-4 grid grid-cols-12 items-end gap-3">
      <Campo id="barras-simbologia" etiqueta="Simbología" clase="col-span-4">
        <Selector id="barras-simbologia" opciones={SIMBOLOGIAS} bind:valor={simbologia} />
      </Campo>
      <Campo id="barras-codigo" etiqueta="Código" clase="col-span-5">
        <input id="barras-codigo" class="entrada tabular-nums" autocomplete="off" spellcheck="false" maxlength="40" bind:value={codigo}
          aria-invalid={error ? "true" : undefined} />
      </Campo>
      <div class="col-span-3 pb-1.5">
        <Casilla id="barras-texto" etiqueta="Texto legible" bind:checked={texto} />
      </div>
    </div>
  </section>

  {#if error}
    <p role="alert" class="u-resultado u-error"><Icono nombre="alerta" clase="mt-px" />{error}</p>
  {:else if resultado}
    <section class="u-tarjeta flex items-center gap-6" data-tutorial="utilidades-barras-muestra">
      <div class="rounded-md border border-borde bg-white p-3">
        <!-- SVG generado por el backend (texto escapado). -->
        {@html svg}
      </div>
      <dl class="grid grid-cols-[7rem_1fr] gap-y-1 text-[13px]">
        <dt class="text-texto-2">Simbología</dt><dd>{SIMBOLOGIAS.find((s) => s.valor === resultado?.simbologia)?.etiqueta}</dd>
        <dt class="text-texto-2">Código</dt><dd class="seleccionable font-mono">{resultado.codigo}</dd>
        <dt class="text-texto-2">Anchura</dt><dd class="tabular-nums">{resultado.modulos} módulos</dd>
        {#if resultado.control_code39}
          <dt class="text-texto-2">Control mód. 43</dt><dd class="font-mono">{resultado.control_code39}</dd>
        {/if}
      </dl>
    </section>
  {/if}
</div>
