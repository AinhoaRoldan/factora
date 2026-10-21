<script lang="ts">
  import { onMount, tick } from "svelte";
  import { capitalizar, errorDe, mensajeError } from "../errores";
  import { sesion } from "../sesion.svelte";
  import { datosEmpresaVacios, type CampoEmpresa, type DatosEmpresa } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoNumero from "../componentes/CampoNumero.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import ListaTiposIva from "./ListaTiposIva.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialAsistenteEmpresa } from "./tutorial";

  usarTutorial(tutorialAsistenteEmpresa);

  // Alta de empresa en tres pasos con los datos mínimos (nombre, NIF, ejercicio, impuestos) y los
  // opcionales de dirección y banco. La validación es la del backend; un error lleva a su paso.

  let { oncancelar }: { oncancelar?: () => void } = $props();

  const PASOS = ["Identificación", "Impuestos", "Dirección y banco"] as const;
  const CAMPOS_POR_PASO: CampoEmpresa[][] = [
    ["nombre", "nombre_fiscal", "nif", "ejercicio"],
    ["tipos_iva", "retencion", "recargo_equivalencia"],
    ["direccion", "codigo_postal", "poblacion", "provincia", "telefono", "email", "iban", "bic"],
  ];

  let paso = $state(0);
  let datos = $state<DatosEmpresa>(datosEmpresaVacios(new Date().getFullYear()));
  let ejercicio = $state(String(new Date().getFullYear()));
  let errores = $state<Partial<Record<CampoEmpresa, string>>>({});
  let errorGeneral = $state<string | null>(null);
  let creando = $state(false);
  let contenedor: HTMLDivElement;

  onMount(enfocarPaso);

  async function enfocarPaso() {
    await tick();
    contenedor.querySelector<HTMLElement>("[data-paso] input, [data-paso] button[role=combobox]")?.focus();
  }

  function limpiar(campo: CampoEmpresa) {
    if (errores[campo]) delete errores[campo];
  }

  function aria(campo: CampoEmpresa) {
    return {
      "aria-invalid": errores[campo] ? ("true" as const) : undefined,
      "aria-describedby": errores[campo] ? `empresa-${campo}-mensaje` : undefined,
    };
  }

  function ir(nuevo: number) {
    paso = Math.max(0, Math.min(PASOS.length - 1, nuevo));
    enfocarPaso();
  }

  async function crear() {
    if (creando) return;
    creando = true;
    errores = {};
    errorGeneral = null;
    try {
      await sesion.crear({ ...$state.snapshot(datos), ejercicio: Number(ejercicio) || 0 });
    } catch (e) {
      const error = errorDe(e);
      if (error.tipo === "validacion") {
        const nuevos: Partial<Record<CampoEmpresa, string>> = {};
        for (const { campo, mensaje } of error.errores) nuevos[campo as CampoEmpresa] = capitalizar(mensaje);
        errores = nuevos;
        const primero = CAMPOS_POR_PASO.findIndex((campos) => campos.some((c) => c in nuevos));
        if (primero >= 0) paso = primero;
        errorGeneral = "Revisa los datos marcados.";
        await tick();
        contenedor.querySelector<HTMLElement>("[aria-invalid=true]")?.focus();
      } else {
        errorGeneral = mensajeError(e);
      }
    } finally {
      creando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      crear();
    } else if (e.key === "Enter" && e.target instanceof HTMLInputElement) {
      e.preventDefault();
      const campos = [...contenedor.querySelectorAll<HTMLElement>("[data-paso] input:not([type=checkbox])")];
      const siguiente = campos[campos.indexOf(e.target) + 1];
      if (siguiente) siguiente.focus();
      else if (paso < PASOS.length - 1) ir(paso + 1);
      else crear();
    } else if (e.key === "Escape" && oncancelar) {
      e.preventDefault();
      e.stopPropagation();
      oncancelar();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div bind:this={contenedor} onkeydown={teclado} class="flex flex-col" data-tutorial="asistente">
  <ol class="mb-5 flex items-center gap-2 text-[12px]" aria-label="Pasos" data-tutorial="asistente-pasos">
    {#each PASOS as nombre, i (nombre)}
      <li class="flex items-center gap-2">
        <button
          type="button"
          class={["flex items-center gap-1.5 rounded-full px-2.5 py-1 font-medium", i === paso ? "bg-acento-suave text-texto" : "text-texto-2 hover:text-texto"]}
          aria-current={i === paso ? "step" : undefined}
          onclick={() => ir(i)}
        >
          <span class={["grid size-5 place-items-center rounded-full text-[11px]", i <= paso ? "bg-acento text-sobre-acento" : "bg-fondo"]}>{i + 1}</span>
          {nombre}
          {#if CAMPOS_POR_PASO[i].some((c) => errores[c])}<Icono nombre="alerta" tamano={13} clase="text-peligro" />{/if}
        </button>
      </li>
      {#if i < PASOS.length - 1}<li aria-hidden="true" class="h-px w-6 bg-borde"></li>{/if}
    {/each}
  </ol>

  {#if errorGeneral}
    <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" clase="mt-px" />{errorGeneral}
    </div>
  {/if}

  <div data-paso class="min-h-64">
    {#if paso === 0}
      <div class="grid grid-cols-6 gap-3">
        <Campo id="empresa-nombre" etiqueta="Nombre de la empresa" error={errores.nombre} clase="col-span-6">
          <input id="empresa-nombre" class="entrada" autocomplete="off" bind:value={datos.nombre} oninput={() => limpiar("nombre")} {...aria("nombre")} />
        </Campo>
        <Campo id="empresa-nombre_fiscal" etiqueta="Razón social" ayuda="Si se deja vacía se usa el nombre." error={errores.nombre_fiscal} clase="col-span-6">
          <input id="empresa-nombre_fiscal" class="entrada" autocomplete="off" bind:value={datos.nombre_fiscal} aria-describedby="empresa-nombre_fiscal-mensaje" />
        </Campo>
        <Campo id="empresa-nif" etiqueta="NIF" error={errores.nif} clase="col-span-3">
          <input id="empresa-nif" class="entrada uppercase tabular-nums" autocomplete="off" spellcheck="false" bind:value={datos.nif} oninput={() => limpiar("nif")} {...aria("nif")} />
        </Campo>
        <Campo id="empresa-ejercicio" etiqueta="Ejercicio en curso" error={errores.ejercicio} clase="col-span-3">
          <input id="empresa-ejercicio" class="entrada tabular-nums" inputmode="numeric" maxlength="4" autocomplete="off" bind:value={ejercicio} oninput={() => limpiar("ejercicio")} {...aria("ejercicio")} />
        </Campo>
      </div>
    {:else if paso === 1}
      <div class="flex flex-col gap-4">
        <Campo id="empresa-tipos_iva" etiqueta="Tipos de IVA" error={errores.tipos_iva} ayuda="El primero es el que se propone en las líneas.">
          <ListaTiposIva id="empresa-tipos_iva" bind:tipos={datos.tipos_iva} invalido={Boolean(errores.tipos_iva)} describedby="empresa-tipos_iva-mensaje" oncambio={() => limpiar("tipos_iva")} />
        </Campo>
        <Campo id="empresa-retencion" etiqueta="Retención de IRPF" error={errores.retencion} ayuda="La que aplican los clientes que retienen (profesionales: 15 %)." clase="w-56">
          <CampoNumero id="empresa-retencion" sufijo="%" bind:valor={datos.retencion} invalido={Boolean(errores.retencion)} describedby="empresa-retencion-mensaje" oncambio={() => limpiar("retencion")} />
        </Campo>
        <Casilla id="empresa-recargo" etiqueta="La empresa está en recargo de equivalencia" descripcion="Comercio minorista: sus proveedores le repercuten recargo." bind:checked={datos.recargo_equivalencia} />
      </div>
    {:else}
      <div class="grid grid-cols-6 gap-3">
        <Campo id="empresa-direccion" etiqueta="Dirección" clase="col-span-6">
          <input id="empresa-direccion" class="entrada" autocomplete="off" bind:value={datos.direccion} />
        </Campo>
        <Campo id="empresa-codigo_postal" etiqueta="C. postal" error={errores.codigo_postal} clase="col-span-2">
          <input id="empresa-codigo_postal" class="entrada tabular-nums" autocomplete="off" bind:value={datos.codigo_postal} oninput={() => limpiar("codigo_postal")} {...aria("codigo_postal")} />
        </Campo>
        <Campo id="empresa-poblacion" etiqueta="Población" clase="col-span-2">
          <input id="empresa-poblacion" class="entrada" autocomplete="off" bind:value={datos.poblacion} />
        </Campo>
        <Campo id="empresa-provincia" etiqueta="Provincia" clase="col-span-2">
          <input id="empresa-provincia" class="entrada" autocomplete="off" bind:value={datos.provincia} />
        </Campo>
        <Campo id="empresa-telefono" etiqueta="Teléfono" clase="col-span-2">
          <input id="empresa-telefono" class="entrada" autocomplete="off" bind:value={datos.telefono} />
        </Campo>
        <Campo id="empresa-email" etiqueta="Correo electrónico" error={errores.email} clase="col-span-4">
          <input id="empresa-email" class="entrada" autocomplete="off" spellcheck="false" bind:value={datos.email} oninput={() => limpiar("email")} {...aria("email")} />
        </Campo>
        <Campo id="empresa-iban" etiqueta="IBAN" error={errores.iban} clase="col-span-6">
          <input id="empresa-iban" class="entrada uppercase tabular-nums" autocomplete="off" spellcheck="false" bind:value={datos.iban} oninput={() => limpiar("iban")} {...aria("iban")} />
        </Campo>
      </div>
    {/if}
  </div>

  <footer class="mt-6 flex items-center gap-2 border-t border-borde pt-4">
    {#if oncancelar}
      <button type="button" class="boton boton-secundario" onclick={oncancelar} data-tutorial="asistente-cancelar">Cancelar <kbd>Esc</kbd></button>
    {/if}
    <div class="ml-auto flex gap-2">
      {#if paso > 0}
        <button type="button" class="boton boton-secundario" onclick={() => ir(paso - 1)} data-tutorial="asistente-atras"><Icono nombre="izquierda" /> Atrás</button>
      {/if}
      {#if paso < PASOS.length - 1}
        <button type="button" class="boton boton-secundario" onclick={() => ir(paso + 1)} data-tutorial="asistente-siguiente">Siguiente <Icono nombre="derecha" /></button>
      {/if}
      <button type="button" class="boton boton-primario" disabled={creando} onclick={crear} data-tutorial="asistente-crear">
        {creando ? "Creando…" : "Crear empresa"} <kbd>Ctrl+Intro</kbd>
      </button>
    </div>
  </footer>
</div>
