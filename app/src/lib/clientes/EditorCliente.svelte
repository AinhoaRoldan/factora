<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fade, fly } from "svelte/transition";
  import * as api from "../api";
  import { atraparFoco, enfocables } from "../acciones";
  import { capitalizar, errorDe, mensajeError } from "../errores";
  import { datosClienteVacios, type CampoCliente, type Cliente, type DatosCliente } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";

  const TARIFAS = [1, 2, 3].map((n) => ({ valor: n, etiqueta: `Tarifa ${n}` }));

  /** `id` nulo = alta de un cliente nuevo. */
  let {
    id,
    onguardado,
    oncerrar,
  }: { id: number | null; onguardado: (cliente: Cliente) => void; oncerrar: () => void } = $props();

  let datos = $state<DatosCliente>(datosClienteVacios());
  let errores = $state<Partial<Record<CampoCliente, string>>>({});
  let errorGeneral = $state<string | null>(null);
  let cargando = $state(true);
  let guardando = $state(false);
  let formulario: HTMLFormElement;

  const titulo = $derived(id === null ? "Nuevo cliente" : "Editar cliente");

  onMount(async () => {
    try {
      if (id === null) {
        const codigo = await api.clientes.siguienteCodigo();
        if (!datos.codigo) datos.codigo = codigo;
      } else {
        const { id: _, ...guardados } = await api.clientes.obtener(id);
        datos = guardados;
      }
    } catch (e) {
      errorGeneral = mensajeError(e);
    } finally {
      cargando = false;
    }
    await tick();
    enfocar("nombre");
  });

  function enfocar(campo: CampoCliente) {
    document.getElementById(`cliente-${campo}`)?.focus();
  }

  function esCampo(campo: string): campo is CampoCliente {
    return campo in datos;
  }

  function limpiar(campo: CampoCliente) {
    if (errores[campo]) delete errores[campo];
  }

  function esCampoDeDatos(elemento: Element) {
    return ["INPUT", "TEXTAREA"].includes(elemento.tagName) || elemento.getAttribute("role") === "combobox";
  }

  function aria(campo: CampoCliente, conAyuda = false) {
    return {
      "aria-invalid": errores[campo] ? ("true" as const) : undefined,
      "aria-describedby": errores[campo] || conAyuda ? `cliente-${campo}-mensaje` : undefined,
    };
  }

  async function guardar() {
    if (guardando || cargando) return;
    guardando = true;
    errores = {};
    errorGeneral = null;
    try {
      const enviados = $state.snapshot(datos);
      onguardado(id === null ? await api.clientes.crear(enviados) : await api.clientes.actualizar(id, enviados));
    } catch (e) {
      const error = errorDe(e);
      const nuevos: Partial<Record<CampoCliente, string>> = {};
      const sueltos: string[] = [];
      if (error.tipo === "validacion") {
        for (const { campo, mensaje } of error.errores) {
          if (!esCampo(campo)) sueltos.push(capitalizar(mensaje));
          else nuevos[campo] = nuevos[campo] ? `${nuevos[campo]}. ${mensaje}` : capitalizar(mensaje);
        }
      } else if (error.tipo === "duplicado" && esCampo(error.campo)) {
        nuevos[error.campo] = `Ya lo usa otro ${error.entidad}`;
      } else {
        sueltos.push(mensajeError(error));
      }
      errores = nuevos;
      const cuantos = Object.keys(nuevos).length;
      errorGeneral =
        sueltos.join(" ") ||
        (cuantos === 1 ? "Revisa el campo marcado." : `Revisa los ${cuantos} campos marcados.`);
      await tick();
      const primero = enfocables(formulario).find((e) => e.getAttribute("aria-invalid") === "true");
      primero?.focus();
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
    } else if (e.key === "Enter" && !e.shiftKey && !e.altKey && e.target instanceof HTMLElement) {
      // Como en FactuCont, Intro pasa al campo siguiente.
      if (!esCampoDeDatos(e.target) || e.target.tagName === "TEXTAREA") return;
      e.preventDefault();
      const campos = enfocables(formulario).filter(esCampoDeDatos);
      campos[campos.indexOf(e.target) + 1]?.focus();
    }
  }
</script>

<div class="fixed inset-0 z-30 bg-velo" transition:fade={{ duration: 150 }} aria-hidden="true" onclick={oncerrar}></div>

<div
  role="dialog"
  aria-modal="true"
  aria-labelledby="editor-titulo"
  tabindex="-1"
  onkeydown={teclado}
  use:atraparFoco
  transition:fly={{ x: 48, duration: 180 }}
  class="fixed inset-y-0 right-0 z-30 flex w-[min(600px,100%)] flex-col border-l border-borde bg-superficie shadow-panel"
>
  <header class="flex h-14 shrink-0 items-center gap-3 border-b border-borde px-5">
    <h2 id="editor-titulo" class="text-[15px] font-semibold">{titulo}</h2>
    {#if id !== null && datos.codigo}
      <span class="tabular-nums text-[13px] text-texto-2">{datos.codigo}</span>
    {/if}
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
    <div class="flex-1 overflow-y-auto px-5 py-4" aria-busy={cargando}>
      {#if errorGeneral}
        <div
          role="alert"
          class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro"
        >
          <Icono nombre="alerta" clase="mt-px" />
          <span>{errorGeneral}</span>
        </div>
      {/if}

      <fieldset class="seccion">
        <legend>Identificación</legend>
        <div class="grid grid-cols-6 gap-x-3 gap-y-3">
          <Campo id="cliente-codigo" etiqueta="Código" error={errores.codigo} clase="col-span-2">
            <input
              id="cliente-codigo"
              class="entrada tabular-nums"
              maxlength="20"
              autocomplete="off"
              bind:value={datos.codigo}
              oninput={() => limpiar("codigo")}
              {...aria("codigo")}
            />
          </Campo>
          <Campo id="cliente-nombre" etiqueta="Nombre" error={errores.nombre} clase="col-span-4">
            <input
              id="cliente-nombre"
              class="entrada"
              autocomplete="off"
              bind:value={datos.nombre}
              oninput={() => limpiar("nombre")}
              {...aria("nombre")}
            />
          </Campo>
          <Campo
            id="cliente-nombre_fiscal"
            etiqueta="Nombre fiscal"
            error={errores.nombre_fiscal}
            ayuda="Razón social que figura en las facturas; si se deja vacío se usa el nombre."
            clase="col-span-6"
          >
            <input
              id="cliente-nombre_fiscal"
              class="entrada"
              autocomplete="off"
              bind:value={datos.nombre_fiscal}
              oninput={() => limpiar("nombre_fiscal")}
              {...aria("nombre_fiscal", true)}
            />
          </Campo>
          <Campo id="cliente-nif" etiqueta="NIF" error={errores.nif} clase="col-span-3">
            <input
              id="cliente-nif"
              class="entrada uppercase tabular-nums"
              maxlength="20"
              autocomplete="off"
              spellcheck="false"
              bind:value={datos.nif}
              oninput={() => limpiar("nif")}
              {...aria("nif")}
            />
          </Campo>
          <Campo id="cliente-pais" etiqueta="País" error={errores.pais} ayuda="Código ISO: ES, PT, FR…" clase="col-span-3">
            <input
              id="cliente-pais"
              class="entrada uppercase"
              maxlength="2"
              autocomplete="off"
              spellcheck="false"
              bind:value={datos.pais}
              oninput={() => limpiar("pais")}
              {...aria("pais", true)}
            />
          </Campo>
        </div>
      </fieldset>

      <fieldset class="seccion">
        <legend>Dirección</legend>
        <div class="grid grid-cols-6 gap-x-3 gap-y-3">
          <Campo id="cliente-direccion" etiqueta="Dirección" error={errores.direccion} clase="col-span-6">
            <input
              id="cliente-direccion"
              class="entrada"
              autocomplete="off"
              bind:value={datos.direccion}
              oninput={() => limpiar("direccion")}
              {...aria("direccion")}
            />
          </Campo>
          <Campo id="cliente-codigo_postal" etiqueta="Código postal" error={errores.codigo_postal} clase="col-span-2">
            <input
              id="cliente-codigo_postal"
              class="entrada tabular-nums"
              maxlength="10"
              inputmode="numeric"
              autocomplete="off"
              bind:value={datos.codigo_postal}
              oninput={() => limpiar("codigo_postal")}
              {...aria("codigo_postal")}
            />
          </Campo>
          <Campo id="cliente-poblacion" etiqueta="Población" error={errores.poblacion} clase="col-span-4">
            <input
              id="cliente-poblacion"
              class="entrada"
              autocomplete="off"
              bind:value={datos.poblacion}
              oninput={() => limpiar("poblacion")}
              {...aria("poblacion")}
            />
          </Campo>
          <Campo id="cliente-provincia" etiqueta="Provincia" error={errores.provincia} clase="col-span-4">
            <input
              id="cliente-provincia"
              class="entrada"
              autocomplete="off"
              bind:value={datos.provincia}
              oninput={() => limpiar("provincia")}
              {...aria("provincia")}
            />
          </Campo>
        </div>
      </fieldset>

      <fieldset class="seccion">
        <legend>Contacto</legend>
        <div class="grid grid-cols-6 gap-x-3 gap-y-3">
          <Campo id="cliente-telefono" etiqueta="Teléfono" error={errores.telefono} clase="col-span-2">
            <input
              id="cliente-telefono"
              class="entrada"
              type="tel"
              autocomplete="off"
              bind:value={datos.telefono}
              oninput={() => limpiar("telefono")}
              {...aria("telefono")}
            />
          </Campo>
          <Campo id="cliente-email" etiqueta="Correo electrónico" error={errores.email} clase="col-span-4">
            <input
              id="cliente-email"
              class="entrada"
              type="email"
              autocomplete="off"
              spellcheck="false"
              bind:value={datos.email}
              oninput={() => limpiar("email")}
              {...aria("email")}
            />
          </Campo>
        </div>
      </fieldset>

      <fieldset class="seccion">
        <legend>Condiciones</legend>
        <div class="grid grid-cols-6 gap-x-3 gap-y-3">
          <Campo id="cliente-tarifa" etiqueta="Tarifa" error={errores.tarifa} clase="col-span-2">
            <Selector
              id="cliente-tarifa"
              opciones={TARIFAS}
              bind:valor={datos.tarifa}
              invalido={Boolean(errores.tarifa)}
              describedby={aria("tarifa")["aria-describedby"]}
              oncambio={() => limpiar("tarifa")}
            />
          </Campo>
          <div class="col-span-4 flex flex-col gap-2.5 pt-1">
            <Casilla
              id="cliente-recargo_equivalencia"
              etiqueta="Recargo de equivalencia"
              descripcion="Comerciante minorista sujeto a recargo."
              error={errores.recargo_equivalencia}
              bind:checked={datos.recargo_equivalencia}
              oncambio={() => limpiar("recargo_equivalencia")}
            />
            <Casilla
              id="cliente-retiene"
              etiqueta="Retiene IRPF"
              descripcion="El cliente practica retención en sus pagos."
              error={errores.retiene}
              bind:checked={datos.retiene}
              oncambio={() => limpiar("retiene")}
            />
            <Casilla
              id="cliente-exento_iva"
              etiqueta="Exento de IVA"
              error={errores.exento_iva}
              bind:checked={datos.exento_iva}
              oncambio={() => {
                limpiar("exento_iva");
                limpiar("recargo_equivalencia");
              }}
            />
          </div>
        </div>
      </fieldset>

      <fieldset class="seccion">
        <legend>Notas</legend>
        <Campo id="cliente-notas" etiqueta="Observaciones internas" error={errores.notas}>
          <textarea
            id="cliente-notas"
            class="entrada"
            rows="3"
            bind:value={datos.notas}
            oninput={() => limpiar("notas")}
            {...aria("notas")}
          ></textarea>
        </Campo>
      </fieldset>
    </div>

    <footer class="flex h-14 shrink-0 items-center justify-end gap-2 border-t border-borde px-5">
      <button type="button" class="boton boton-secundario" onclick={oncerrar}>
        Cancelar <kbd>Esc</kbd>
      </button>
      <button type="submit" class="boton boton-primario" disabled={guardando || cargando}>
        {guardando ? "Guardando…" : "Guardar"}
        <kbd>Ctrl+Intro</kbd>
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
