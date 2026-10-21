<script lang="ts">
  import Icono from "../componentes/Icono.svelte";
  import DialogoExportar from "./DialogoExportar.svelte";
  import type { Destino } from "./exportaciones";

  // Botón que abre el diálogo de guardar para un destino (CSV, PDF o fichero de la AEAT).
  // `destino` se evalúa al pulsar, con el periodo y las opciones de ese momento.
  let {
    etiqueta,
    icono = "exportar",
    destino,
    onaviso,
    "data-tutorial": tutorial,
    titulo,
    deshabilitado = false,
  }: {
    etiqueta: string;
    icono?: "exportar" | "imprimir" | "guardar";
    destino: () => Destino;
    onaviso: (texto: string) => void;
    /** Marca para los tutoriales (F1). */
    "data-tutorial"?: string;
    titulo?: string;
    deshabilitado?: boolean;
  } = $props();

  let abierto = $state<Destino | null>(null);
</script>

<button
  type="button"
  class="boton boton-secundario"
  disabled={deshabilitado}
  title={titulo}
  data-tutorial={tutorial}
  onclick={() => (abierto = destino())}
>
  <Icono nombre={icono} />
  {etiqueta}
</button>

{#if abierto}
  <DialogoExportar
    {...abierto}
    oncerrar={() => (abierto = null)}
    onexportado={(texto) => {
      abierto = null;
      onaviso(texto);
    }}
  />
{/if}
