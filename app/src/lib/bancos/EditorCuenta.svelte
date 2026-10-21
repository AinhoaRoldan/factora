<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { erroresFormulario } from "../formularios";
  import { datosCuentaVacios, type Cuenta, type DatosCuenta } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoImporte from "../componentes/CampoImporte.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Dialogo from "../componentes/DialogoModal.svelte";
  import Icono from "../componentes/Icono.svelte";
  import SelectorFecha from "../componentes/SelectorFecha.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEditorCuenta } from "./tutorial";

  usarTutorial(tutorialEditorCuenta);

  const CAMPOS = ["nombre", "iban", "bic", "saldo_inicial", "fecha_saldo_inicial", "activa", "notas"] as const;

  /** `cuenta` nula = alta. */
  let { cuenta, onguardada, oncerrar }: { cuenta: Cuenta | null; onguardada: (c: Cuenta) => void; oncerrar: () => void } =
    $props();

  let datos = $state<DatosCuenta>(datosCuentaVacios());
  let errores = $state<Record<string, string>>({});
  let general = $state<string | null>(null);
  let guardando = $state(false);

  onMount(() => {
    if (cuenta) {
      const { id: _, ...guardados } = cuenta;
      datos = { ...datosCuentaVacios(), ...guardados };
    }
  });

  function aria(campo: string) {
    return { invalido: Boolean(errores[campo]), describedby: errores[campo] ? `cuenta-${campo}-mensaje` : undefined };
  }

  async function guardar() {
    if (guardando) return;
    guardando = true;
    general = null;
    errores = {};
    try {
      const enviados = $state.snapshot(datos);
      onguardada(cuenta ? await api.bancos.actualizarCuenta(cuenta.id, enviados) : await api.bancos.crearCuenta(enviados));
    } catch (e) {
      const r = erroresFormulario(e, CAMPOS);
      errores = r.campos;
      general = r.general;
    } finally {
      guardando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      guardar();
    }
  }
</script>

<Dialogo id="editor-cuenta" titulo={cuenta ? "Editar cuenta" : "Nueva cuenta bancaria"} ancho="max-w-lg" {oncerrar} onteclado={teclado}>
  {#if general}
    <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" clase="mt-px" />
      <span>{general}</span>
    </div>
  {/if}
  <div class="grid grid-cols-6 gap-x-3 gap-y-3">
    <Campo id="cuenta-nombre" etiqueta="Nombre" error={errores.nombre} ayuda="Entidad, número de cuenta, «Caja»…" clase="col-span-6">
      <input id="cuenta-nombre" class="entrada" autocomplete="off" maxlength="60" bind:value={datos.nombre}
        aria-invalid={errores.nombre ? "true" : undefined} aria-describedby="cuenta-nombre-mensaje" />
    </Campo>
    <Campo id="cuenta-iban" etiqueta="IBAN" error={errores.iban} ayuda="Vacío en cuentas de caja." clase="col-span-4">
      <input id="cuenta-iban" class="entrada uppercase tabular-nums" autocomplete="off" spellcheck="false" maxlength="42"
        bind:value={datos.iban} aria-invalid={errores.iban ? "true" : undefined} aria-describedby="cuenta-iban-mensaje" />
    </Campo>
    <Campo id="cuenta-bic" etiqueta="BIC" error={errores.bic} clase="col-span-2">
      <input id="cuenta-bic" class="entrada uppercase" autocomplete="off" spellcheck="false" maxlength="11"
        bind:value={datos.bic} aria-invalid={errores.bic ? "true" : undefined} aria-describedby="cuenta-bic-mensaje" />
    </Campo>
    <Campo id="cuenta-saldo_inicial" etiqueta="Saldo inicial" error={errores.saldo_inicial} clase="col-span-3">
      <CampoImporte id="cuenta-saldo_inicial" etiqueta="Saldo inicial" bind:valor={datos.saldo_inicial} {...aria("saldo_inicial")} />
    </Campo>
    <Campo id="cuenta-fecha_saldo_inicial" etiqueta="Fecha del saldo inicial" error={errores.fecha_saldo_inicial}
      ayuda="Los apuntes no pueden ser anteriores." clase="col-span-3">
      <SelectorFecha id="cuenta-fecha_saldo_inicial" vacio bind:valor={datos.fecha_saldo_inicial} {...aria("fecha_saldo_inicial")} />
    </Campo>
    <div class="col-span-6 pt-1">
      <Casilla id="cuenta-activa" etiqueta="Cuenta activa" descripcion="Las inactivas conservan sus apuntes pero no se ofrecen para cobrar."
        bind:checked={datos.activa} />
    </div>
    <Campo id="cuenta-notas" etiqueta="Notas" error={errores.notas} clase="col-span-6">
      <textarea id="cuenta-notas" class="entrada" rows="2" bind:value={datos.notas}></textarea>
    </Campo>
  </div>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar} data-tutorial="bancos-cuenta-cancelar">Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={guardando} onclick={guardar} data-tutorial="bancos-cuenta-guardar">
      {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
