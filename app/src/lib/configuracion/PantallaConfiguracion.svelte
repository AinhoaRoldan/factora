<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import * as api from "../api";
  import { erroresFormulario } from "../formularios";
  import type { Configuracion } from "../tipos";
  import BarraAtajos, { type Atajo } from "../componentes/BarraAtajos.svelte";
  import Campo from "../componentes/Campo.svelte";
  import CampoImporte from "../componentes/CampoImporte.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import DialogoCopiarConfiguracion from "./DialogoCopiarConfiguracion.svelte";
  import { tutorialConfiguracion } from "./tutorial";

  usarTutorial(tutorialConfiguracion);

  // Otros → Configurar → Funcionamiento (empresa) y Listas → Conceptos bancarios.
  const CAMPOS = ["limite_tique", "dias_aviso_albaranes", "sufijo_recibos", "conceptos_bancarios", "texto_copia", "texto_duplicado"];
  const DESTINOS_DESCUENTO = [
    { valor: "general" as const, etiqueta: "Descuento general del documento" },
    { valor: "lineas" as const, etiqueta: "Descuento de cada línea" },
  ];

  let config = $state<Configuracion | null>(null);
  let guardada = $state("");
  let conceptos = $state("");
  let dias = $state("");
  let errores = $state<Record<string, string>>({});
  let general = $state<string | null>(null);
  let guardando = $state(false);
  let aviso = $state<string | null>(null);
  let restablecer = $state(false);
  let copiando = $state(false);

  const atajos: Atajo[] = [
    { teclas: ["Ctrl+Intro"], accion: "Guardar" },
    { teclas: ["Esc"], accion: "Descartar cambios" },
    { teclas: ["F9"], accion: "Calculadora" },
  ];

  const enviada = $derived.by(() => {
    if (!config) return null;
    const lista = conceptos.split("\n").map((c) => c.trim()).filter(Boolean);
    const n = Number.parseInt(dias, 10);
    return { ...config, conceptos_bancarios: lista, dias_aviso_albaranes: Number.isFinite(n) && n >= 0 ? n : 999 };
  });
  const cambiada = $derived(enviada !== null && JSON.stringify(enviada) !== guardada);

  onMount(cargar);

  function mostrar(c: Configuracion) {
    config = c;
    conceptos = c.conceptos_bancarios.join("\n");
    dias = String(c.dias_aviso_albaranes);
    guardada = JSON.stringify({ ...c });
    errores = {};
    general = null;
  }

  async function cargar() {
    try {
      mostrar(await api.configuracion.obtener());
    } catch (e) {
      general = erroresFormulario(e, []).general;
    }
  }

  function avisar(texto: string) {
    aviso = texto;
    setTimeout(() => (aviso = null), 2500);
  }

  async function guardar() {
    if (!enviada || guardando) return;
    guardando = true;
    try {
      const c = await api.configuracion.actualizar($state.snapshot(enviada) as Configuracion);
      mostrar(c);
      avisar("Configuración guardada");
    } catch (e) {
      const r = erroresFormulario(e, CAMPOS);
      errores = r.campos;
      general = r.general;
    } finally {
      guardando = false;
    }
  }

  async function volverAPorOmision() {
    restablecer = false;
    try {
      mostrar(await api.configuracion.restablecer());
      avisar("Restablecidos los valores por omisión");
    } catch (e) {
      general = erroresFormulario(e, []).general;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (restablecer || e.defaultPrevented) return;
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      guardar();
    } else if (e.key === "Escape" && cambiada) {
      e.preventDefault();
      cargar();
    }
  }

  function ayuda(campo: string) {
    return errores[campo] ? `config-${campo}-mensaje` : undefined;
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col">
  <header class="flex items-center gap-3 px-6 pt-5 pb-3">
    <div>
      <h1 class="text-xl font-semibold tracking-tight">Configuración</h1>
      <p class="text-[12px] text-texto-2">Funcionamiento de la empresa abierta</p>
    </div>
    <div class="ml-auto flex items-center gap-2">
      {#if cambiada}<span class="text-[12px] text-estado-pendiente">Cambios sin guardar</span>{/if}
      <button type="button" class="boton boton-secundario" onclick={() => (restablecer = true)} data-tutorial="config-omision">Valores por omisión</button>
      <button type="button" class="boton boton-secundario" disabled={!cambiada} onclick={cargar} data-tutorial="config-descartar">Descartar <kbd>Esc</kbd></button>
      <button type="button" class="boton boton-primario" disabled={!cambiada || guardando} onclick={guardar} data-tutorial="config-guardar">
        {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
      </button>
    </div>
  </header>

  <div class="min-h-0 flex-1 overflow-y-auto px-6 pb-6">
    {#if general}
      <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" clase="mt-px" />
        <span>{general}</span>
      </div>
    {/if}

    {#if config}
      <div class="grid grid-cols-2 gap-4">
        <section class="tarjeta" data-tutorial="config-documentos">
          <h2 class="titulo">Documentos</h2>
          <div class="flex flex-col gap-3">
            <Casilla id="config-resumir" etiqueta="Resumir artículos repetidos" bind:checked={config.resumir_articulos}
              descripcion="Al añadir un artículo que ya está en el documento, suma la cantidad en lugar de otra línea." />
            <Casilla id="config-existencias" etiqueta="Avisar de existencias insuficientes" bind:checked={config.aviso_existencias}
              descripcion="Aviso (sin impedirlo) al vender más unidades de las disponibles." />
            <Casilla id="config-precio-compra" etiqueta="Actualizar el precio de compra" bind:checked={config.actualizar_precio_compra}
              descripcion="Al guardar un gasto o recibir un pedido, sus líneas fijan el precio de compra del artículo (con su descuento, sin IVA) y las tarifas con margen lo siguen." />
            <Casilla id="config-concatenar" etiqueta="Concatenar comentarios al imprimir" bind:checked={config.concatenar_comentarios}
              descripcion="Al imprimir, el texto de cada línea de comentario se une a la línea siguiente en un solo renglón." />
            <Campo id="config-descuento" etiqueta="Descuento habitual del cliente">
              <Selector id="config-descuento" opciones={DESTINOS_DESCUENTO} bind:valor={config.descuento_cliente} />
            </Campo>
          </div>
        </section>

        <section class="tarjeta" data-tutorial="config-tiques">
          <h2 class="titulo">Ventas en mostrador (tiques)</h2>
          <div class="flex flex-col gap-3">
            <Casilla id="config-limitar" etiqueta="Limitar el importe de los tiques" bind:checked={config.limitar_tiques}
              descripcion="Una factura simplificada no puede superar el límite: hay que emitir factura completa." />
            <Campo id="config-limite_tique" etiqueta="Importe máximo (IVA incluido)" error={errores.limite_tique}
              ayuda="400 € es el límite general; 3.000 € en ciertos sectores (hostelería, comercio minorista…)." clase="w-64">
              <CampoImporte id="config-limite_tique" etiqueta="Importe máximo de los tiques" negativos={false}
                bind:valor={config.limite_tique} invalido={Boolean(errores.limite_tique)} describedby={ayuda("limite_tique")} />
            </Campo>
            <Casilla id="config-ajustar" etiqueta="Ajustar el IVA de los tiques con IVA incluido" bind:checked={config.ajustar_iva_tiques}
              descripcion="La cuota se calcula como total − base para que cuadre el total tecleado; sin marcar, base × tipo (puede variar un céntimo)." />
          </div>
        </section>

        <section class="tarjeta" data-tutorial="config-cobros">
          <h2 class="titulo">Cobros y albaranes</h2>
          <div class="flex flex-col gap-3">
            <Casilla id="config-borrar-plazos" etiqueta="Borrar los plazos al cobrar el último" bind:checked={config.borrar_plazos_pagados}
              descripcion="También al cobrar desde Bancos o en una remesa. Se pierde el historial de plazos pagados; no se recomienda." />
            <div class="flex items-end gap-3">
              <Casilla id="config-aviso-albaranes" etiqueta="Avisar de albaranes sin facturar" bind:checked={config.aviso_albaranes}
                descripcion="Al abrir la empresa, los que tengan que facturarse (antes del día 16 del mes siguiente) en estos días o menos." />
              <Campo id="config-dias_aviso_albaranes" etiqueta="Días" error={errores.dias_aviso_albaranes} clase="w-20 shrink-0">
                <input id="config-dias_aviso_albaranes" class="entrada text-right tabular-nums" inputmode="numeric" maxlength="2"
                  bind:value={dias} disabled={!config.aviso_albaranes}
                  aria-invalid={errores.dias_aviso_albaranes ? "true" : undefined} aria-describedby={ayuda("dias_aviso_albaranes")} />
              </Campo>
            </div>
            <Campo id="config-sufijo_recibos" etiqueta="Sufijo de recibos bancarios" error={errores.sufijo_recibos}
              ayuda="Va en el identificador de acreedor de las remesas SEPA; cámbialo solo si lo pide el banco." clase="w-64">
              <input id="config-sufijo_recibos" class="entrada uppercase tabular-nums" maxlength="3" bind:value={config.sufijo_recibos}
                aria-invalid={errores.sufijo_recibos ? "true" : undefined} aria-describedby="config-sufijo_recibos-mensaje" />
            </Campo>
          </div>
        </section>

        <section class="tarjeta" data-tutorial="config-impresion">
          <h2 class="titulo">Impresión</h2>
          <div class="grid grid-cols-2 gap-3">
            <Campo id="config-texto_copia" etiqueta="Texto de COPIA" error={errores.texto_copia}>
              <input id="config-texto_copia" class="entrada" bind:value={config.texto_copia} />
            </Campo>
            <Campo id="config-texto_duplicado" etiqueta="Texto de DUPLICADO" error={errores.texto_duplicado}>
              <input id="config-texto_duplicado" class="entrada" bind:value={config.texto_duplicado} />
            </Campo>
            <p class="col-span-2 text-[12px] text-texto-2">El primer ejemplar sale como ORIGINAL; los demás, con el texto de copia. Al volver a imprimir o enviar por correo un documento ya impreso sale el de duplicado.</p>
          </div>
        </section>

        <section class="tarjeta col-span-2">
          <h2 class="titulo">Conceptos bancarios</h2>
          <Campo id="config-conceptos_bancarios" etiqueta="Un concepto por línea" error={errores.conceptos_bancarios}
            ayuda="Se sugieren al registrar apuntes; también se puede escribir cualquier otro.">
            <textarea id="config-conceptos_bancarios" class="entrada tabular-nums" rows="7" bind:value={conceptos}
              aria-invalid={errores.conceptos_bancarios ? "true" : undefined} aria-describedby="config-conceptos_bancarios-mensaje"></textarea>
          </Campo>
        </section>

        <section class="tarjeta col-span-2 flex items-center gap-4" data-tutorial="config-copiar">
          <div class="min-w-0">
            <h2 class="titulo mb-1!">Copiar a otras empresas</h2>
            <p class="text-[13px] text-texto-2">
              Para no repetir el mismo cambio en cada empresa: copia los tipos de IVA, las formas de pago, las listas y estas opciones
              a las empresas que elijas. {cambiada ? "Guarda antes los cambios: se copia lo guardado." : ""}
            </p>
          </div>
          <button type="button" class="boton boton-secundario ml-auto shrink-0" disabled={cambiada} onclick={() => (copiando = true)} data-tutorial="config-copiar-boton">
            <Icono nombre="exportar" /> Copiar a otras empresas…
          </button>
        </section>
      </div>
    {/if}
  </div>
</div>

<BarraAtajos {atajos} />

{#if copiando}
  <DialogoCopiarConfiguracion oncerrar={() => (copiando = false)} />
{/if}

{#if restablecer}
  <Confirmacion
    titulo="¿Volver a los valores por omisión?"
    mensaje="Se perderán las opciones y los conceptos bancarios que hayas cambiado."
    textoConfirmar="Restablecer"
    onconfirmar={volverAPorOmision}
    oncancelar={() => (restablecer = false)}
  />
{/if}

{#if aviso}
  <div role="status" transition:fly={{ y: 8, duration: 150 }}
    class="fixed right-6 bottom-12 z-20 flex items-center gap-2 rounded-md border border-borde bg-superficie px-3 py-2 text-[13px] shadow-panel">
    <Icono nombre="hecho" clase="text-acento" />
    {aviso}
  </div>
{/if}

<style>
  .tarjeta {
    border: 1px solid var(--borde);
    border-radius: 0.5rem;
    background: var(--superficie);
    padding: 0.875rem 1rem 1rem;
    min-width: 0;
  }
  .titulo {
    margin-bottom: 0.75rem;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--texto-secundario);
  }
</style>
