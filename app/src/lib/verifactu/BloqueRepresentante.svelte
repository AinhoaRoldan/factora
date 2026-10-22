<script lang="ts">
  import * as api from "../api";
  import { errorDe, mensajeError } from "../errores";
  import type { Configuracion } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";

  // Modo «represento a esta empresa» (una gestoría que envía en nombre de sus clientes): se indica
  // quién representa y el envío usa el certificado del representante, no el de la empresa. Solo
  // guarda la configuración de la empresa: no envía nada.

  let { configuracion, onguardado }: { configuracion: Configuracion; onguardado: (nueva: Configuracion) => void } = $props();

  let activo = $state(false);
  let nombre = $state("");
  let nif = $state("");
  let guardando = $state(false);
  let error = $state<string | null>(null);
  let errorNombre = $state<string | undefined>();
  let errorNif = $state<string | undefined>();

  // Vuelve a los valores guardados cuando cambian (al abrir el panel o tras guardar).
  $effect(() => {
    const r = configuracion.representante_aeat;
    activo = r !== null;
    nombre = r?.nombre ?? "";
    nif = r?.nif ?? "";
  });

  const guardado = $derived(configuracion.representante_aeat);
  const hayCambios = $derived(
    activo ? guardado === null || guardado.nombre !== nombre.trim() || guardado.nif !== nif.trim() : guardado !== null,
  );
  const completo = $derived(!activo || (nombre.trim() !== "" && nif.trim() !== ""));

  async function guardar() {
    if (guardando || !hayCambios || !completo) return;
    guardando = true;
    error = null;
    errorNombre = errorNif = undefined;
    try {
      const nueva = await api.configuracion.actualizar({
        ...configuracion,
        representante_aeat: activo ? { nombre: nombre.trim(), nif: nif.trim() } : null,
      });
      onguardado(nueva);
    } catch (e) {
      const fallo = errorDe(e);
      if (fallo.tipo === "validacion") {
        const mayuscula = (t: string) => t.charAt(0).toUpperCase() + t.slice(1);
        errorNombre = mayuscula(fallo.errores.find((c) => c.campo === "representante_nombre")?.mensaje ?? "") || undefined;
        errorNif = mayuscula(fallo.errores.find((c) => c.campo === "representante_nif")?.mensaje ?? "") || undefined;
        if (!errorNombre && !errorNif) error = mensajeError(e);
      } else {
        error = mensajeError(e);
      }
    } finally {
      guardando = false;
    }
  }
</script>

<section class="u-tarjeta flex flex-col gap-3" data-tutorial="envio-representante">
  <Casilla
    id="envio-representante-activo"
    etiqueta="Represento a esta empresa (envío con mi certificado)"
    bind:checked={activo}
    deshabilitado={guardando}
    descripcion="Para gestorías y asesores: los registros se envían con el certificado del representante y el mensaje lo declara como tal. La empresa no necesita certificado propio."
  />
  {#if activo}
    <div class="grid grid-cols-[1fr_12rem] gap-3">
      <Campo id="envio-representante-nombre" etiqueta="Nombre o razón social del representante" error={errorNombre}>
        <input id="envio-representante-nombre" class="entrada" type="text" autocomplete="off" maxlength="120" bind:value={nombre}
          aria-invalid={errorNombre ? "true" : undefined} aria-describedby={errorNombre ? "envio-representante-nombre-mensaje" : undefined} />
      </Campo>
      <Campo id="envio-representante-nif" etiqueta="NIF del representante" error={errorNif}>
        <input id="envio-representante-nif" class="entrada" type="text" autocomplete="off" spellcheck="false" bind:value={nif}
          aria-invalid={errorNif ? "true" : undefined} aria-describedby={errorNif ? "envio-representante-nif-mensaje" : undefined} />
      </Campo>
    </div>
  {/if}
  <p class="flex items-start gap-2 rounded-md bg-fondo px-3 py-2 text-[12px] text-texto-2" data-tutorial="envio-representante-aviso">
    <Icono nombre="alerta" clase="mt-px shrink-0" />
    <span>
      Hace falta que la empresa te haya dado <strong class="text-texto">apoderamiento o representación</strong> ante la AEAT
      (colaboración social o un apoderamiento registrado). Sin él, la AEAT rechazará los envíos.
      El certificado que elijas para esta empresa tiene que ser el del representante.
    </span>
  </p>
  {#if error}
    <p role="alert" class="flex items-center gap-2 text-[13px] text-peligro"><Icono nombre="alerta" />{error}</p>
  {/if}
  {#if hayCambios}
    <div class="flex justify-end">
      <button type="button" class="boton boton-primario" disabled={guardando || !completo} onclick={guardar} data-tutorial="envio-representante-guardar">
        {guardando ? "Guardando…" : activo ? "Guardar representante" : "Quitar representante"}
      </button>
    </div>
  {/if}
</section>
