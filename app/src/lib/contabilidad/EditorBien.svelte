<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fade, fly } from "svelte/transition";
  import * as api from "../api";
  import { atraparFoco, enfocables } from "../acciones";
  import { capitalizar, errorDe } from "../errores";
  import { datosBienVacios, type Bien, type DatosBien, type GastoResumido } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import Segmentos from "./Segmentos.svelte";
  import { fecha, importe, textoError } from "./formato";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEditorBien } from "./tutorial";

  usarTutorial(tutorialEditorBien);

  type CampoBien = keyof DatosBien;

  /** `bien` nulo = alta. */
  let {
    bien,
    ejercicio,
    onguardado,
    oncerrar,
  }: { bien: Bien | null; ejercicio: number; onguardado: (bien: Bien) => void; oncerrar: () => void } = $props();

  /** Hoy si se trabaja en el ejercicio en curso; si no, el 1 de enero del ejercicio elegido. */
  function fechaPropuesta(): string {
    const hoy = new Date();
    return ejercicio === hoy.getFullYear() ? hoy.toISOString().slice(0, 10) : `${ejercicio}-01-01`;
  }

  let datos = $state<DatosBien>(datosBienVacios(""));
  let modo = $state<"porcentaje" | "anios">("porcentaje");
  let anios = $state("");
  let errores = $state<Partial<Record<CampoBien, string>>>({});
  let errorGeneral = $state<string | null>(null);
  let guardando = $state(false);
  let gastos = $state<GastoResumido[]>([]);
  let formulario: HTMLFormElement;

  const IVAS = ["21", "10", "4", "0"].map((v) => ({ valor: v, etiqueta: `${v} %` }));
  const opcionesGasto = $derived([
    { valor: 0, etiqueta: "Ninguno (el IVA se toma del bien)" },
    ...gastos.map((g) => ({
      valor: g.id,
      etiqueta: `${g.numero_visible} · ${fecha(g.fecha)} · ${g.tercero} · ${importe(g.base_imponible)} €`,
    })),
  ]);
  let gastoElegido = $state(0);
  let adquisicion = $state<string | null>(null);

  /** Admite «1.234,56», «1234,56» y «1234.56». */
  function decimal(texto: string): string {
    const limpio = texto.trim();
    if (!limpio) return "0";
    return limpio.includes(",") ? limpio.replace(/\./g, "").replace(",", ".") : limpio;
  }

  onMount(async () => {
    if (!bien) adquisicion = fechaPropuesta();
    if (bien) {
      const { id: _, ...guardados } = bien;
      datos = guardados;
      adquisicion = guardados.fecha_adquisicion;
      gastoElegido = bien.gasto_id ?? 0;
      if (bien.anios) {
        modo = "anios";
        anios = String(bien.anios);
      }
    }
    try {
      const anioGasto = Number((adquisicion || fechaPropuesta()).slice(0, 4));
      gastos = await api.bienes.gastos(anioGasto);
    } catch {
      gastos = [];
    }
    await tick();
    document.getElementById("bien-descripcion")?.focus();
  });

  function limpiar(campo: CampoBien) {
    if (errores[campo]) delete errores[campo];
  }

  function aria(campo: CampoBien) {
    return {
      "aria-invalid": errores[campo] ? ("true" as const) : undefined,
      "aria-describedby": errores[campo] ? `bien-${campo}-mensaje` : undefined,
    };
  }

  async function guardar() {
    if (guardando) return;
    guardando = true;
    errores = {};
    errorGeneral = null;
    const enviados: DatosBien = {
      ...$state.snapshot(datos),
      fecha_adquisicion: adquisicion ?? "",
      porcentaje_anual: modo === "porcentaje" ? decimal(datos.porcentaje_anual) : "0",
      anios: modo === "anios" && anios.trim() ? Number(anios) : null,
      valor_adquisicion: decimal(datos.valor_adquisicion),
      importe_venta: decimal(datos.importe_venta),
      gasto_id: gastoElegido || null,
    };
    if (!adquisicion) {
      errores = { fecha_adquisicion: "Es obligatoria" };
      errorGeneral = "Revisa los campos marcados.";
      guardando = false;
      return;
    }
    try {
      onguardado(bien ? await api.bienes.actualizar(bien.id, enviados) : await api.bienes.crear(enviados));
    } catch (e) {
      const error = errorDe(e) as { tipo: string; errores?: { campo: string; mensaje: string }[] };
      if (error.tipo === "validacion" && error.errores) {
        const nuevos: Partial<Record<CampoBien, string>> = {};
        for (const { campo, mensaje } of error.errores) {
          const clave = (campo === "anios" ? "porcentaje_anual" : campo) as CampoBien;
          nuevos[clave] = capitalizar(mensaje);
        }
        errores = nuevos;
        errorGeneral = "Revisa los campos marcados.";
        await tick();
        enfocables(formulario).find((el) => el.getAttribute("aria-invalid") === "true")?.focus();
      } else {
        errorGeneral = textoError(e);
      }
    } finally {
      guardando = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if (e.key === "Escape") {
      e.preventDefault();
      oncerrar();
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      guardar();
    }
  }
</script>

<div class="fixed inset-0 z-30 bg-velo" transition:fade={{ duration: 150 }} aria-hidden="true" onclick={oncerrar}></div>

<div
  role="dialog"
  aria-modal="true"
  aria-labelledby="bien-titulo"
  tabindex="-1"
  onkeydown={teclado}
  use:atraparFoco
  transition:fly={{ x: 48, duration: 180 }}
  class="fixed inset-y-0 right-0 z-30 flex w-[min(600px,100%)] flex-col border-l border-borde bg-superficie shadow-panel"
>
  <header class="flex h-14 shrink-0 items-center gap-3 border-b border-borde px-5">
    <h2 id="bien-titulo" class="text-[15px] font-semibold">{bien ? "Editar bien de inversión" : "Nuevo bien de inversión"}</h2>
    <button
      type="button"
      class="ml-auto grid size-8 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-texto"
      title="Cerrar (Esc)"
      aria-label="Cerrar"
      onclick={oncerrar}
    >
      <Icono nombre="cerrar" />
    </button>
  </header>

  <form
    bind:this={formulario}
    class="flex min-h-0 flex-1 flex-col"
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      guardar();
    }}
  >
    <div class="flex-1 overflow-y-auto px-5 py-4">
      {#if errorGeneral}
        <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
          <Icono nombre="alerta" clase="mt-px" /><span>{errorGeneral}</span>
        </div>
      {/if}

      <fieldset class="seccion">
        <legend>Bien</legend>
        <div class="grid grid-cols-6 gap-3">
          <Campo id="bien-descripcion" etiqueta="Descripción" error={errores.descripcion} clase="col-span-6">
            <input id="bien-descripcion" class="entrada" autocomplete="off" bind:value={datos.descripcion} oninput={() => limpiar("descripcion")} {...aria("descripcion")} />
          </Campo>
          <Campo id="bien-fecha_adquisicion" etiqueta="Fecha de adquisición" error={errores.fecha_adquisicion} clase="col-span-3">
            <CampoFecha id="bien-fecha_adquisicion" opcional bind:valor={adquisicion} invalido={Boolean(errores.fecha_adquisicion)} />
          </Campo>
          <Campo
            id="bien-fecha_inicio_uso"
            etiqueta="Inicio de uso"
            error={errores.fecha_inicio_uso}
            ayuda="Si se deja vacío, la de adquisición."
            clase="col-span-3"
          >
            <CampoFecha id="bien-fecha_inicio_uso" opcional bind:valor={datos.fecha_inicio_uso} invalido={Boolean(errores.fecha_inicio_uso)} describedby="bien-fecha_inicio_uso-mensaje" />
          </Campo>
          <Campo
            id="bien-valor_adquisicion"
            etiqueta="Valor de adquisición (€)"
            error={errores.valor_adquisicion}
            ayuda="Base imponible más transporte, instalación…"
            clase="col-span-3"
          >
            <input id="bien-valor_adquisicion" class="entrada text-right tabular-nums" inputmode="decimal" autocomplete="off" bind:value={datos.valor_adquisicion} oninput={() => limpiar("valor_adquisicion")} {...aria("valor_adquisicion")} aria-describedby="bien-valor_adquisicion-mensaje" />
          </Campo>
          <Campo id="bien-iva" etiqueta="IVA soportado" error={errores.iva} clase="col-span-3">
            <Selector id="bien-iva" opciones={IVAS} bind:valor={datos.iva} invalido={Boolean(errores.iva)} />
          </Campo>
        </div>
      </fieldset>

      <fieldset class="seccion">
        <legend>Amortización lineal</legend>
        <div class="grid grid-cols-6 items-end gap-3">
          <div class="col-span-3 flex flex-col gap-1">
            <span class="text-[12px] font-medium text-texto-2">Se indica con</span>
            <Segmentos
              id="bien-modo"
              etiqueta="Forma de indicar la amortización"
              opciones={[
                { valor: "porcentaje", etiqueta: "% anual" },
                { valor: "anios", etiqueta: "Años de vida útil" },
              ]}
              bind:valor={modo}
            />
          </div>
          {#if modo === "porcentaje"}
            <Campo id="bien-porcentaje_anual" etiqueta="% anual" error={errores.porcentaje_anual} clase="col-span-3">
              <input id="bien-porcentaje_anual" class="entrada text-right tabular-nums" inputmode="decimal" autocomplete="off" bind:value={datos.porcentaje_anual} oninput={() => limpiar("porcentaje_anual")} {...aria("porcentaje_anual")} />
            </Campo>
          {:else}
            <Campo id="bien-anios" etiqueta="Años" error={errores.porcentaje_anual} clase="col-span-3">
              <input id="bien-anios" class="entrada text-right tabular-nums" inputmode="numeric" autocomplete="off" bind:value={anios} oninput={() => limpiar("porcentaje_anual")} {...aria("porcentaje_anual")} />
            </Campo>
          {/if}
          <p class="col-span-6 text-[12px] text-texto-2">
            El primer y el último año se prorratean por días de uso. El porcentaje debe estar dentro de las tablas
            oficiales de coeficientes.
          </p>
        </div>
      </fieldset>

      <fieldset class="seccion">
        <legend>Origen</legend>
        <div class="grid grid-cols-6 gap-3">
          <Campo id="bien-gasto" etiqueta="Factura recibida (gasto) de origen" error={errores.gasto_id} ayuda="Su IVA va a la línea de bienes de inversión del 303 y su base deja de contar como gasto en el 130." clase="col-span-6">
            <Selector id="bien-gasto" opciones={opcionesGasto} bind:valor={gastoElegido} invalido={Boolean(errores.gasto_id)} describedby="bien-gasto-mensaje" />
          </Campo>
          <Campo id="bien-proveedor" etiqueta="Proveedor" error={errores.proveedor} clase="col-span-4">
            <input id="bien-proveedor" class="entrada" autocomplete="off" bind:value={datos.proveedor} {...aria("proveedor")} />
          </Campo>
          <Campo id="bien-referencia_factura" etiqueta="Nº de factura" error={errores.referencia_factura} clase="col-span-2">
            <input id="bien-referencia_factura" class="entrada" autocomplete="off" bind:value={datos.referencia_factura} {...aria("referencia_factura")} />
          </Campo>
        </div>
      </fieldset>

      <fieldset class="seccion">
        <legend>Baja</legend>
        <div class="grid grid-cols-6 gap-3">
          <Campo id="bien-fecha_baja" etiqueta="Fecha de baja" error={errores.fecha_baja} clase="col-span-2">
            <CampoFecha id="bien-fecha_baja" opcional bind:valor={datos.fecha_baja} invalido={Boolean(errores.fecha_baja)} />
          </Campo>
          <Campo id="bien-importe_venta" etiqueta="Importe de venta (€)" error={errores.importe_venta} clase="col-span-2">
            <input id="bien-importe_venta" class="entrada text-right tabular-nums" inputmode="decimal" autocomplete="off" bind:value={datos.importe_venta} oninput={() => limpiar("importe_venta")} {...aria("importe_venta")} />
          </Campo>
          <Campo id="bien-motivo_baja" etiqueta="Motivo" error={errores.motivo_baja} clase="col-span-2">
            <input id="bien-motivo_baja" class="entrada" autocomplete="off" bind:value={datos.motivo_baja} {...aria("motivo_baja")} />
          </Campo>
        </div>
      </fieldset>
    </div>

    <footer class="flex h-14 shrink-0 items-center justify-end gap-2 border-t border-borde px-5">
      <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
      <button type="submit" class="boton boton-primario" disabled={guardando}>
        {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
      </button>
    </footer>
  </form>
</div>

<style>
  .seccion + .seccion {
    margin-top: 1.25rem;
    padding-top: 1rem;
    border-top: 1px solid var(--borde);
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
  .boton-primario kbd {
    background: transparent;
    border-color: color-mix(in srgb, var(--sobre-acento) 45%, transparent);
    color: inherit;
  }
</style>
