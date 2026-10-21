<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { avisos } from "../avisos.svelte";
  import { errorDe, mensajeError } from "../errores";
  import type { ResumenDocumento, TipoDocumento } from "../tipos";
  import BarraAtajos from "../componentes/BarraAtajos.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { TIPOS } from "../documentos/configuracion";
  import EditorCodigo from "./EditorCodigo.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialFormatos } from "./tutorial";

  // Editor de formatos: la plantilla Typst con que se imprime cada tipo de documento. La vista
  // previa genera el PDF (con un documento real o de ejemplo) sin guardar; al guardar, el backend
  // comprueba que la plantilla compila.

  const EJEMPLO = 0;
  const TIPOS_IMPRIMIBLES: TipoDocumento[] = ["factura", "tique", "albaran", "presupuesto", "pedido_proveedor"];

  let tipo = $state<TipoDocumento>("factura");
  let contenido = $state("");
  let guardado = $state("");
  let documentos = $state<ResumenDocumento[]>([]);
  let documento = $state<number>(EJEMPLO);
  let error = $state<string | null>(null);
  let ocupado = $state(false);
  let pendiente = $state<{ accion: "cambiar"; destino: TipoDocumento } | { accion: "restablecer" } | null>(null);

  const modificado = $derived(contenido !== guardado);

  usarTutorial(tutorialFormatos);
  const opcionesDocumento = $derived([
    { valor: EJEMPLO, etiqueta: "Documento de ejemplo" },
    ...documentos.map((d) => ({ valor: d.id, etiqueta: `${d.numero_visible || "Borrador"} · ${d.tercero || "sin cliente"}` })),
  ]);

  // Talla, color y lote solo se explican si la empresa los usa.
  let usaVariantes = $state(false);

  onMount(() => {
    api.variantes
      .configuracion()
      .then((c) => (usaVariantes = c.usar_tallas || c.usar_colores || c.usar_trazabilidad))
      .catch(() => {});
    cargar(tipo);
  });

  async function cargar(t: TipoDocumento) {
    tipo = t;
    error = null;
    documento = EJEMPLO;
    try {
      const [plantilla, lista] = await Promise.all([api.impresion.plantilla(t), api.documentos.listar({ tipo: t })]);
      contenido = guardado = plantilla;
      documentos = lista.slice(0, 30);
    } catch (e) {
      error = mensajeError(e);
    }
  }

  function cambiarTipo(t: TipoDocumento) {
    if (t === tipo) return;
    if (modificado) pendiente = { accion: "cambiar", destino: t };
    else cargar(t);
  }

  /** Mensaje del compilador de Typst (viene en el error de validación del campo «plantilla»). */
  function mostrarError(e: unknown) {
    const fallo = errorDe(e);
    error = fallo.tipo === "validacion" ? fallo.errores.map((c) => c.mensaje).join("\n") : mensajeError(e);
  }

  async function vistaPrevia() {
    if (ocupado) return;
    ocupado = true;
    try {
      await api.impresion.vistaPrevia(tipo, contenido, documento === EJEMPLO ? null : documento);
      error = null;
      avisos.avisar("Vista previa abierta en el visor de PDF");
    } catch (e) {
      mostrarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function guardar() {
    if (ocupado || !modificado) return;
    ocupado = true;
    try {
      await api.impresion.guardarPlantilla(tipo, contenido);
      guardado = contenido;
      error = null;
      avisos.avisar(`Guardado el formato de ${TIPOS[tipo].titulo.toLowerCase()}`);
    } catch (e) {
      mostrarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function restablecer() {
    pendiente = null;
    ocupado = true;
    try {
      await api.impresion.restablecerPlantilla(tipo);
      avisos.avisar(`Restablecido el formato incorporado de ${TIPOS[tipo].titulo.toLowerCase()}`);
      ocupado = false;
      await cargar(tipo);
    } catch (e) {
      mostrarError(e);
    } finally {
      ocupado = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (pendiente || e.defaultPrevented) return;
    if (e.key === "F5") {
      e.preventDefault();
      vistaPrevia();
    } else if (e.ctrlKey && (e.key.toLowerCase() === "g" || e.key.toLowerCase() === "s")) {
      e.preventDefault();
      guardar();
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col gap-3 px-6 pt-5 pb-4">
  <header class="flex items-center gap-3">
    <h1 class="text-xl font-semibold tracking-tight">Editor de formatos</h1>
    {#if modificado}<span class="rounded-full bg-fondo px-2 py-0.5 text-[11px] font-medium text-estado-pendiente ring-1 ring-borde">Sin guardar</span>{/if}
    <div class="ml-auto flex items-center gap-2">
      <button type="button" class="boton boton-secundario" disabled={ocupado} data-tutorial="formatos-restablecer" onclick={() => (pendiente = { accion: "restablecer" })}>
        <Icono nombre="restaurar" /> Restablecer
      </button>
      <button type="button" class="boton boton-secundario" disabled={ocupado} title="Vista previa (F5)" data-tutorial="formatos-vista-previa" onclick={vistaPrevia}>
        <Icono nombre="abrir" /> Vista previa <kbd>F5</kbd>
      </button>
      <button type="button" class="boton boton-primario" disabled={ocupado || !modificado} title="Guardar (Ctrl+G)" data-tutorial="formatos-guardar" onclick={guardar}>
        <Icono nombre="guardar" /> Guardar <kbd>Ctrl+G</kbd>
      </button>
    </div>
  </header>

  <div class="flex min-h-0 flex-1 gap-4">
    <nav class="flex w-56 shrink-0 flex-col gap-3" aria-label="Formatos">
      <ul class="flex flex-col gap-0.5 rounded-lg border border-borde bg-superficie p-1.5" data-tutorial="formatos-tipos">
        {#each TIPOS_IMPRIMIBLES as t (t)}
          <li>
            <button
              type="button"
              aria-pressed={t === tipo}
              class={[
                "flex h-8 w-full items-center gap-2 rounded-md px-2.5 text-[13px]",
                t === tipo ? "bg-acento-suave font-medium text-texto" : "text-texto-2 hover:bg-fondo hover:text-texto",
              ]}
              onclick={() => cambiarTipo(t)}
            >
              <Icono nombre={TIPOS[t].icono} clase={t === tipo ? "text-acento" : ""} />
              {TIPOS[t].titulo}
            </button>
          </li>
        {/each}
      </ul>
      <div class="flex flex-col gap-1">
        <span id="formato-documento-etiqueta" class="text-[12px] font-medium text-texto-2">Datos de la vista previa</span>
        <Selector id="formato-documento" opciones={opcionesDocumento} bind:valor={documento} describedby="formato-documento-etiqueta" />
      </div>
      <div class="rounded-lg border border-borde bg-superficie p-3 text-[12px] leading-5 text-texto-2" data-tutorial="formatos-ayuda">
        <p class="font-medium text-texto">Cómo funciona</p>
        <p class="mt-1">
          La plantilla es código <strong class="font-semibold">Typst</strong> y recibe los datos del documento en
          <code class="font-mono text-[11px] text-texto">sys.inputs.datos</code> (titulo, numero, fecha, empresa, tercero, lineas, grupos, total,
          ejemplares, qr_svg…), con los importes ya formateados.
        </p>
        {#if usaVariantes}
          <p class="mt-1">
            Cada línea trae también <code class="font-mono text-[11px] text-texto">talla</code>, <code class="font-mono text-[11px] text-texto">color</code>,
            <code class="font-mono text-[11px] text-texto">lote</code> y <code class="font-mono text-[11px] text-texto">caducidad</code>; hay_tallas, hay_colores y
            hay_lotes indican si algún documento los lleva.
          </p>
        {/if}
        <p class="mt-1">Restablecer vuelve al formato incorporado.</p>
      </div>
    </nav>

    <section class="flex min-w-0 flex-1 flex-col gap-2" aria-label="Plantilla de {TIPOS[tipo].titulo.toLowerCase()}">
      <EditorCodigo id="formato-codigo" etiqueta="Plantilla de {TIPOS[tipo].titulo.toLowerCase()}" bind:valor={contenido} invalido={error !== null} oncambio={() => (error = null)} />
      {#if error}
        <div role="alert" class="flex max-h-40 items-start gap-2 overflow-auto rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[12px] text-peligro">
          <Icono nombre="alerta" clase="mt-px" />
          <pre class="seleccionable font-mono whitespace-pre-wrap">{error}</pre>
        </div>
      {/if}
    </section>
  </div>
</div>

<BarraAtajos
  atajos={[
    { teclas: ["F5"], accion: "Vista previa" },
    { teclas: ["Ctrl+G"], accion: "Guardar" },
    { teclas: ["Tab", "Mayús+Tab"], accion: "Sangría" },
  ]}
/>

{#if pendiente?.accion === "cambiar"}
  {@const destino = pendiente.destino}
  <Confirmacion
    titulo="¿Descartar los cambios?"
    mensaje="El formato de {TIPOS[tipo].titulo.toLowerCase()} tiene cambios sin guardar. Si cambias de formato se perderán."
    textoConfirmar="Descartar"
    onconfirmar={() => {
      pendiente = null;
      cargar(destino);
    }}
    oncancelar={() => (pendiente = null)}
  />
{:else if pendiente?.accion === "restablecer"}
  <Confirmacion
    titulo="¿Restablecer el formato?"
    mensaje="Se borrará el formato personalizado de {TIPOS[tipo].titulo.toLowerCase()} y se volverá a usar el incorporado."
    textoConfirmar="Restablecer"
    onconfirmar={restablecer}
    oncancelar={() => (pendiente = null)}
  />
{/if}
