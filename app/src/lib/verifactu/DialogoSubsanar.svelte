<script lang="ts">
  import { untrack } from "svelte";
  import * as api from "../api";
  import { errorDe, mensajeError } from "../errores";
  import type { PersonaRegistro, RegistroConProblema } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDialogoSubsanar } from "./tutorial";

  usarTutorial(tutorialDialogoSubsanar);
  import { textoErrorRegistro } from "./envio";

  // Corrige un registro que la AEAT rechazó o aceptó con errores: genera un registro NUEVO con la
  // misma clave de factura (el original no se toca) que queda pendiente de enviar. No envía nada.

  let {
    problema,
    onsubsanado,
    oncerrar,
  }: { problema: RegistroConProblema; onsubsanado: () => void; oncerrar: () => void } = $props();

  const r = $derived(problema.registro);
  const esAlta = $derived(r.tipo === "alta");
  const persona = $derived<PersonaRegistro | undefined>(problema.destinatarios[0]);
  const nifActual = $derived(persona && "nif" in persona.id ? persona.id.nif : "");
  const extranjero = $derived(persona !== undefined && !("nif" in persona.id));
  const rechazado = $derived(problema.situacion.estado === "incorrecto");

  // Valores iniciales de los campos: el diálogo se crea de nuevo para cada registro.
  let nombre = $state(untrack(() => problema.destinatarios[0]?.nombre ?? ""));
  let nif = $state(untrack(() => nifActual));
  let descripcion = $state(untrack(() => problema.descripcion ?? ""));
  let ocupado = $state(false);
  let errores = $state<Record<string, string>>({});
  let error = $state<string | null>(null);

  async function subsanar() {
    if (ocupado) return;
    ocupado = true;
    errores = {};
    error = null;
    try {
      const cambiaDestinatario = esAlta && persona !== undefined && !extranjero && (nombre !== persona.nombre || nif.trim() !== nifActual);
      await api.verifactu.subsanar("pruebas", r.id, {
        descripcion: esAlta && descripcion.trim() !== (problema.descripcion ?? "") ? descripcion : null,
        destinatario: cambiaDestinatario ? { nombre, id: { nif } } : null,
      });
      onsubsanado();
    } catch (e) {
      const fallo = errorDe(e);
      if (fallo.tipo === "validacion") {
        errores = Object.fromEntries(fallo.errores.map((c) => [c.campo, c.mensaje.charAt(0).toUpperCase() + c.mensaje.slice(1)]));
      } else {
        error = mensajeError(e);
      }
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo id="subsanar" titulo="Corregir y reenviar" subtitulo="{esAlta ? 'Alta' : 'Anulación'} {r.num_serie}" ancho="max-w-lg" {error} {oncerrar} onaceptar={subsanar}>
  <div class="rounded-md bg-peligro-suave px-3 py-2.5 text-[13px]" data-tutorial="subsanar-error">
    <p class="font-medium text-peligro">{rechazado ? "La AEAT rechazó este registro" : "La AEAT lo aceptó con errores"}</p>
    <p class="seleccionable mt-0.5">{textoErrorRegistro(problema.situacion) || "La AEAT no da más detalle."}</p>
  </div>

  {#if esAlta}
    <div class="mt-4 flex flex-col gap-3" data-tutorial="subsanar-campos">
      {#if persona}
        {#if extranjero}
          <p class="text-[12px] text-texto-2">El destinatario tiene un identificador extranjero: no se puede cambiar desde aquí.</p>
        {:else}
          <Campo id="subsanar-nombre" etiqueta="Nombre o razón social del destinatario" error={errores.destinatario}>
            <input id="subsanar-nombre" class="entrada" bind:value={nombre} />
          </Campo>
          <Campo id="subsanar-nif" etiqueta="NIF del destinatario">
            <input id="subsanar-nif" class="entrada" bind:value={nif} />
          </Campo>
        {/if}
      {/if}
      <Campo id="subsanar-descripcion" etiqueta="Descripción de la operación" error={errores.descripcion}>
        <input id="subsanar-descripcion" class="entrada" bind:value={descripcion} />
      </Campo>
      <p class="text-[12px] text-texto-2">
        La factura impresa no cambia. Corrige aquí solo lo que esté mal <strong>en el registro</strong> respecto a la factura; si la factura
        misma es incorrecta, hay que hacer una factura rectificativa.
      </p>
    </div>
  {:else}
    <p class="mt-4 text-[13px]">La anulación no tiene datos que corregir: se repite tal cual.</p>
  {/if}
  <p class="mt-3 flex items-start gap-2 text-[12px] text-texto-2">
    <Icono nombre="alerta" clase="mt-px shrink-0" />
    <span>
      Se crea un registro nuevo, encadenado al último, que queda pendiente de enviar. El registro original no se modifica.
      Este paso no envía nada: después lo mandas con «Enviar a la AEAT» (o lo manda el envío automático).
    </span>
  </p>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={ocupado} onclick={subsanar} data-tutorial="subsanar-confirmar">
      {ocupado ? "Corrigiendo…" : "Corregir"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
