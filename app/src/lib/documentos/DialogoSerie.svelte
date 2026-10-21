<script lang="ts">
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/DialogoAccion.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialSerie } from "./tutorial";

  // «Nueva serie…» del selector de series. Como en FactuCont, la serie existe en cuanto se graba
  // un documento en ella; hasta entonces solo vive en esta ventana.

  let {
    existentes,
    reservadaR = false,
    oncrear,
    oncerrar,
  }: { existentes: string[]; reservadaR?: boolean; oncrear: (serie: string) => void; oncerrar: () => void } = $props();

  usarTutorial(tutorialSerie);

  let codigo = $state("");
  let error = $state<string | null>(null);

  function crear() {
    const serie = codigo.trim().toUpperCase();
    if (!/^[A-Z0-9]{1,3}$/.test(serie)) {
      error = "Hasta 3 letras o números.";
      return;
    }
    if (existentes.includes(serie)) {
      error = `La serie ${serie} ya existe.`;
      return;
    }
    oncrear(serie);
  }
</script>

<Dialogo titulo="Nueva serie" ancho="max-w-sm" {oncerrar} onaceptar={crear}>
  <Campo
    id="serie-codigo"
    etiqueta="Código de la serie"
    error={error ?? undefined}
    ayuda={reservadaR ? "Hasta 3 letras o números. R = serie rectificativa (reservada)." : "Hasta 3 letras o números."}
  >
    <input
      id="serie-codigo"
      class="entrada uppercase"
      maxlength="3"
      autocomplete="off"
      spellcheck="false"
      bind:value={codigo}
      aria-invalid={error ? "true" : undefined}
      aria-describedby="serie-codigo-mensaje"
      oninput={() => (error = null)}
      onkeydown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          crear();
        }
      }}
    />
  </Campo>
  <p class="mt-3 text-[12px] text-texto-2">La serie aparecerá en la lista cuando grabes el primer documento en ella.</p>
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" onclick={crear} data-tutorial="serie-crear">Crear serie</button>
  {/snippet}
</Dialogo>
