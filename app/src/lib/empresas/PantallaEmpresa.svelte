<script lang="ts">
  import { tick } from "svelte";
  import * as api from "../api";
  import { enfocables } from "../acciones";
  import { avisos } from "../avisos.svelte";
  import { capitalizar, errorDe, mensajeError } from "../errores";
  import { sesion } from "../sesion.svelte";
  import { datosEmpresaVacios, type CampoEmpresa, type DatosEmpresa } from "../tipos";
  import BarraAtajos from "../componentes/BarraAtajos.svelte";
  import Campo from "../componentes/Campo.svelte";
  import CampoNumero from "../componentes/CampoNumero.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import ListaTiposIva from "./ListaTiposIva.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEmpresa } from "./tutorial";

  usarTutorial(tutorialEmpresa);

  // Datos de la empresa abierta: identificación, dirección, banco, impuestos, ejercicio y los
  // diez epígrafes de gasto. Ctrl+Intro guarda.

  const vacia = datosEmpresaVacios(new Date().getFullYear());
  let datos = $state<DatosEmpresa>(structuredClone($state.snapshot(sesion.empresa) ?? vacia));
  let ejercicio = $state(String(sesion.empresa?.ejercicio ?? ""));
  let errores = $state<Partial<Record<CampoEmpresa, string>>>({});
  let errorGeneral = $state<string | null>(null);
  let guardando = $state(false);
  let formulario: HTMLFormElement;

  const cambiado = $derived(
    JSON.stringify({ ...datos, ejercicio: Number(ejercicio) }) !== JSON.stringify(sesion.empresa),
  );

  function limpiar(campo: CampoEmpresa) {
    if (errores[campo]) delete errores[campo];
  }

  function aria(campo: CampoEmpresa, conAyuda = false) {
    return {
      "aria-invalid": errores[campo] ? ("true" as const) : undefined,
      "aria-describedby": errores[campo] || conAyuda ? `datos-${campo}-mensaje` : undefined,
    };
  }

  function descartar() {
    datos = structuredClone($state.snapshot(sesion.empresa) ?? vacia);
    ejercicio = String(sesion.empresa?.ejercicio ?? "");
    errores = {};
    errorGeneral = null;
  }

  async function guardar() {
    if (guardando) return;
    guardando = true;
    errores = {};
    errorGeneral = null;
    try {
      const guardada = await api.empresas.actualizar({ ...$state.snapshot(datos), ejercicio: Number(ejercicio) || 0 });
      sesion.actualizada(guardada);
      datos = structuredClone(guardada);
      ejercicio = String(guardada.ejercicio);
      avisos.avisar("Guardados los datos de la empresa");
    } catch (e) {
      const error = errorDe(e);
      if (error.tipo === "validacion") {
        const nuevos: Partial<Record<CampoEmpresa, string>> = {};
        for (const { campo, mensaje } of error.errores) nuevos[campo as CampoEmpresa] = capitalizar(mensaje);
        errores = nuevos;
        const cuantos = Object.keys(nuevos).length;
        errorGeneral = cuantos === 1 ? "Revisa el dato marcado." : `Revisa los ${cuantos} datos marcados.`;
        await tick();
        enfocables(formulario).find((el) => el.getAttribute("aria-invalid") === "true")?.focus();
      } else {
        errorGeneral = mensajeError(e);
      }
    } finally {
      guardando = false;
    }
  }

  /** Propone el identificador de acreedor a partir del NIF (con el sufijo de recibos de la configuración). */
  async function calcularIdentificadorSepa() {
    try {
      datos.identificador_sepa = await api.remesas.identificadorAcreedor(datos.nif, "");
      limpiar("identificador_sepa");
    } catch (e) {
      errorGeneral = mensajeError(e);
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      guardar();
    } else if (e.key === "Enter" && e.target instanceof HTMLInputElement && e.target.type !== "checkbox") {
      e.preventDefault();
      const campos = enfocables(formulario).filter((el) => el.tagName === "INPUT" && (el as HTMLInputElement).type !== "checkbox");
      campos[campos.indexOf(e.target) + 1]?.focus();
    }
  }
</script>

<div class="flex min-h-0 flex-1 flex-col">
  <header class="flex items-center gap-3 px-6 pt-5 pb-3">
    <h1 class="text-xl font-semibold tracking-tight">Datos de la empresa</h1>
    <span class="text-[13px] text-texto-2 tabular-nums" data-tutorial="datos-empresa-codigo">{datos.codigo}</span>
    <div class="ml-auto flex items-center gap-2">
      <button type="button" class="boton boton-secundario" disabled={!cambiado || guardando} onclick={descartar} data-tutorial="datos-empresa-descartar">Descartar cambios</button>
      <button type="button" class="boton boton-primario" disabled={guardando} onclick={guardar} data-tutorial="datos-empresa-guardar">
        <Icono nombre="guardar" /> {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
      </button>
    </div>
  </header>

  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form
    bind:this={formulario}
    novalidate
    class="min-h-0 flex-1 overflow-y-auto px-6 pb-6"
    onkeydown={teclado}
    onsubmit={(e) => {
      e.preventDefault();
      guardar();
    }}
  >
    {#if errorGeneral}
      <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" clase="mt-px" />{errorGeneral}
      </div>
    {/if}

    <div class="grid max-w-5xl grid-cols-2 gap-4">
      <fieldset class="tarjeta">
        <legend>Identificación</legend>
        <div class="grid grid-cols-6 gap-3">
          <Campo id="datos-nombre" etiqueta="Nombre" error={errores.nombre} clase="col-span-6">
            <input id="datos-nombre" class="entrada" autocomplete="off" bind:value={datos.nombre} oninput={() => limpiar("nombre")} {...aria("nombre")} />
          </Campo>
          <Campo id="datos-nombre_fiscal" etiqueta="Razón social" ayuda="La que figura en las facturas; vacía = el nombre." clase="col-span-6">
            <input id="datos-nombre_fiscal" class="entrada" autocomplete="off" bind:value={datos.nombre_fiscal} {...aria("nombre_fiscal", true)} />
          </Campo>
          <Campo id="datos-nif" etiqueta="NIF" error={errores.nif} clase="col-span-3">
            <input id="datos-nif" class="entrada uppercase tabular-nums" autocomplete="off" spellcheck="false" bind:value={datos.nif} oninput={() => limpiar("nif")} {...aria("nif")} />
          </Campo>
          <Campo id="datos-ejercicio" etiqueta="Ejercicio en curso" error={errores.ejercicio} clase="col-span-3">
            <input id="datos-ejercicio" class="entrada tabular-nums" inputmode="numeric" maxlength="4" autocomplete="off" bind:value={ejercicio} oninput={() => limpiar("ejercicio")} {...aria("ejercicio")} />
          </Campo>
        </div>
      </fieldset>

      <fieldset class="tarjeta">
        <legend>Dirección y contacto</legend>
        <div class="grid grid-cols-6 gap-3">
          <Campo id="datos-direccion" etiqueta="Dirección" clase="col-span-6">
            <input id="datos-direccion" class="entrada" autocomplete="off" bind:value={datos.direccion} />
          </Campo>
          <Campo id="datos-codigo_postal" etiqueta="C. postal" error={errores.codigo_postal} clase="col-span-2">
            <input id="datos-codigo_postal" class="entrada tabular-nums" autocomplete="off" bind:value={datos.codigo_postal} oninput={() => limpiar("codigo_postal")} {...aria("codigo_postal")} />
          </Campo>
          <Campo id="datos-poblacion" etiqueta="Población" clase="col-span-2">
            <input id="datos-poblacion" class="entrada" autocomplete="off" bind:value={datos.poblacion} />
          </Campo>
          <Campo id="datos-provincia" etiqueta="Provincia" clase="col-span-2">
            <input id="datos-provincia" class="entrada" autocomplete="off" bind:value={datos.provincia} />
          </Campo>
          <Campo id="datos-telefono" etiqueta="Teléfono" clase="col-span-2">
            <input id="datos-telefono" class="entrada" autocomplete="off" bind:value={datos.telefono} />
          </Campo>
          <Campo id="datos-email" etiqueta="Correo electrónico" error={errores.email} clase="col-span-4">
            <input id="datos-email" class="entrada" autocomplete="off" spellcheck="false" bind:value={datos.email} oninput={() => limpiar("email")} {...aria("email")} />
          </Campo>
          <Campo id="datos-web" etiqueta="Web" clase="col-span-6">
            <input id="datos-web" class="entrada" autocomplete="off" spellcheck="false" bind:value={datos.web} />
          </Campo>
        </div>
      </fieldset>

      <fieldset class="tarjeta">
        <legend>Impuestos</legend>
        <div class="flex flex-col gap-4">
          <Campo id="datos-tipos_iva" etiqueta="Tipos de IVA" error={errores.tipos_iva} ayuda="El primero es el habitual; pulsa un tipo para hacerlo habitual.">
            <ListaTiposIva id="datos-tipos_iva" bind:tipos={datos.tipos_iva} invalido={Boolean(errores.tipos_iva)} describedby="datos-tipos_iva-mensaje" oncambio={() => limpiar("tipos_iva")} />
          </Campo>
          <Campo id="datos-retencion" etiqueta="Retención de IRPF" error={errores.retencion} ayuda="Se propone en los documentos de clientes que retienen." clase="w-60">
            <CampoNumero id="datos-retencion" sufijo="%" bind:valor={datos.retencion} invalido={Boolean(errores.retencion)} describedby="datos-retencion-mensaje" oncambio={() => limpiar("retencion")} />
          </Campo>
          <Casilla id="datos-recargo" etiqueta="Acogida al recargo de equivalencia" descripcion="Comercio minorista: sus compras llevan recargo." bind:checked={datos.recargo_equivalencia} />
        </div>
      </fieldset>

      <fieldset class="tarjeta">
        <legend>Banco</legend>
        <div class="grid grid-cols-6 gap-3">
          <Campo id="datos-iban" etiqueta="IBAN" error={errores.iban} ayuda="Para las remesas de recibos y para imprimir en las facturas." clase="col-span-6">
            <input id="datos-iban" class="entrada uppercase tabular-nums" autocomplete="off" spellcheck="false" bind:value={datos.iban} oninput={() => limpiar("iban")} {...aria("iban", true)} />
          </Campo>
          <Campo id="datos-bic" etiqueta="BIC" error={errores.bic} clase="col-span-3">
            <input id="datos-bic" class="entrada uppercase" maxlength="11" autocomplete="off" spellcheck="false" bind:value={datos.bic} oninput={() => limpiar("bic")} {...aria("bic")} />
          </Campo>
          <Campo id="datos-identificador_sepa" etiqueta="Identificador de acreedor SEPA" error={errores.identificador_sepa} ayuda="Para las remesas de adeudos; se calcula del NIF. El sufijo de las remesas es el de Configuración." clase="col-span-6">
            <div class="flex gap-2">
              <input id="datos-identificador_sepa" class="entrada uppercase tabular-nums" maxlength="35" autocomplete="off" spellcheck="false" bind:value={datos.identificador_sepa} oninput={() => limpiar("identificador_sepa")} {...aria("identificador_sepa", true)} />
              <button type="button" class="boton boton-secundario shrink-0" disabled={!datos.nif} onclick={calcularIdentificadorSepa} data-tutorial="datos-empresa-calcular-sepa">Calcular</button>
            </div>
          </Campo>
        </div>
      </fieldset>

      <fieldset class="tarjeta col-span-2" data-tutorial="datos-empresa-epigrafes">
        <legend>Epígrafes de gasto</legend>
        <p class="mb-3 text-[12px] text-texto-2">
          Los gastos guardan la posición del epígrafe: si cambias un nombre, se reclasifican todos los gastos de esa posición.
        </p>
        <ol class="grid grid-cols-2 gap-x-6 gap-y-2">
          {#each datos.epigrafes_gasto as _, i (i)}
            <li class="flex items-center gap-2">
              <label for="datos-epigrafe-{i}" class="w-6 text-right text-[12px] font-medium text-texto-2 tabular-nums">{i + 1}</label>
              <input id="datos-epigrafe-{i}" class="entrada" maxlength="40" autocomplete="off" bind:value={datos.epigrafes_gasto[i]} />
            </li>
          {/each}
        </ol>
      </fieldset>
    </div>
  </form>
</div>

<BarraAtajos
  atajos={[
    { teclas: ["Ctrl+Intro"], accion: "Guardar" },
    { teclas: ["Intro"], accion: "Campo siguiente" },
  ]}
/>

<style>
  .tarjeta {
    padding: 1rem;
    border: 1px solid var(--borde);
    border-radius: 0.5rem;
    background: var(--superficie);
  }
  legend {
    float: left;
    width: 100%;
    margin-bottom: 0.75rem;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--texto-secundario);
  }
  legend + :global(*) {
    clear: both;
  }
</style>
