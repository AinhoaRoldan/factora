<script lang="ts">
  import * as api from "../api";
  import { repartirErrores } from "../formulario";
  import type { MensajeCorreo } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";

  // Mensaje libre para la bandeja de salida. El backend valida las direcciones y el asunto.

  let { onhecho, oncerrar }: { onhecho: (m: MensajeCorreo) => void; oncerrar: () => void } = $props();

  type CampoMensaje = "para" | "cc" | "asunto" | "cuerpo";
  const esCampo = (c: string): c is CampoMensaje => ["para", "cc", "asunto", "cuerpo"].includes(c);

  let para = $state("");
  let cc = $state("");
  let asunto = $state("");
  let cuerpo = $state("");
  let errores = $state<Partial<Record<CampoMensaje, string>>>({});
  let general = $state<string | null>(null);
  let guardando = $state(false);

  const direcciones = (texto: string) => texto.split(/[,;\s]+/).filter(Boolean);

  async function guardar() {
    if (guardando) return;
    guardando = true;
    try {
      onhecho(await api.correo.redactar({ para: direcciones(para), cc: direcciones(cc), asunto, cuerpo }));
    } catch (e) {
      const r = repartirErrores(e, esCampo);
      errores = r.campos;
      general = r.general;
    } finally {
      guardando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      guardar();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div onkeydown={teclado}>
  <Dialogo titulo="Nuevo mensaje" descripcion="Queda en la bandeja de salida hasta que envíes los pendientes." ancho={620} error={general} {oncerrar}>
    <div class="flex flex-col gap-3">
      <Campo id="redactar-para" etiqueta="Para" error={errores.para} ayuda="Varias direcciones, separadas por comas.">
        <input id="redactar-para" class="entrada" autocomplete="off" spellcheck="false" bind:value={para} aria-invalid={errores.para ? "true" : undefined} aria-describedby="redactar-para-mensaje" />
      </Campo>
      <Campo id="redactar-cc" etiqueta="Copia (CC)" error={errores.cc}>
        <input id="redactar-cc" class="entrada" autocomplete="off" spellcheck="false" bind:value={cc} aria-invalid={errores.cc ? "true" : undefined} />
      </Campo>
      <Campo id="redactar-asunto" etiqueta="Asunto" error={errores.asunto}>
        <input id="redactar-asunto" class="entrada" autocomplete="off" bind:value={asunto} aria-invalid={errores.asunto ? "true" : undefined} />
      </Campo>
      <Campo id="redactar-cuerpo" etiqueta="Mensaje" error={errores.cuerpo}>
        <textarea id="redactar-cuerpo" class="entrada" rows="9" bind:value={cuerpo}></textarea>
      </Campo>
    </div>
    {#snippet pie()}
      <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
      <button type="button" class="boton boton-primario" disabled={guardando} onclick={guardar}>
        <Icono nombre="correo" /> Dejar en la bandeja <kbd>Ctrl+Intro</kbd>
      </button>
    {/snippet}
  </Dialogo>
</div>
