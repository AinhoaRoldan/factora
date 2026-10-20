<script lang="ts">
  import * as api from "../api";
  import { avisos } from "../avisos.svelte";
  import { mensajeError } from "../errores";
  import { navegacion } from "../navegacion.svelte";
  import type { QrVerifactu } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import MenuAcciones from "../componentes/MenuAcciones.svelte";
  import DialogoEnviarDocumento from "./DialogoEnviarDocumento.svelte";
  import DialogoImprimir from "./DialogoImprimir.svelte";
  import DialogoQr from "./DialogoQr.svelte";

  // Salida de un documento: Imprimir (Ctrl+P, con nº de ejemplares), Reimprimir (un ejemplar al
  // momento), Enviar por correo y el indicador del QR de Veri*factu de facturas y tiques emitidos.

  let {
    id,
    descripcion,
    fiscal = false,
    desactivado = false,
    idBase = "salida",
    arriba = false,
    etiqueta = "Imprimir",
    abierto = $bindable(false),
  }: {
    /** Documento guardado; `null` = no hay ninguno (botones deshabilitados). */
    id: number | null;
    /** «la factura 2600007». */
    descripcion: string;
    /** Factura o tique: puede tener QR de Veri*factu. */
    fiscal?: boolean;
    /** Otro diálogo encima: no atiende a Ctrl+P. */
    desactivado?: boolean;
    idBase?: string;
    /** Menú hacia arriba (cuando los botones van al pie). */
    arriba?: boolean;
    /** Texto del botón de imprimir. */
    etiqueta?: string;
    /** Hay un diálogo de salida abierto (la pantalla no debe atender sus atajos). */
    abierto?: boolean;
  } = $props();

  let dialogo = $state<"imprimir" | "correo" | "qr" | null>(null);
  let qr = $state<QrVerifactu | null>(null);
  let reimprimiendo = $state(false);

  $effect(() => {
    abierto = dialogo !== null;
  });

  // Solo los documentos fiscales emitidos tienen registro de Veri*factu (y, por tanto, QR).
  let peticion = 0;
  $effect(() => {
    const doc = id;
    qr = null;
    if (doc === null || !fiscal) return;
    const numero = ++peticion;
    api.verifactu
      .qr(doc)
      .then((r) => {
        if (numero === peticion) qr = r;
      })
      .catch(() => {});
  });

  async function reimprimir() {
    if (id === null || reimprimiendo) return;
    reimprimiendo = true;
    try {
      await api.impresion.imprimir(id, 1);
      avisos.avisar(`Abierto el PDF de ${descripcion}`);
    } catch (e) {
      avisos.avisar(mensajeError(e), 6000);
    } finally {
      reimprimiendo = false;
    }
  }

  function teclado(e: KeyboardEvent) {
    if (desactivado || dialogo || id === null || e.defaultPrevented) return;
    if (e.ctrlKey && !e.altKey && e.key.toLowerCase() === "p") {
      e.preventDefault();
      dialogo = e.shiftKey ? null : "imprimir";
      if (e.shiftKey) reimprimir();
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex items-center gap-2">
  {#if qr}
    <button
      type="button"
      class="chip-qr"
      title="Registrado en Veri*factu: ver el código QR"
      onclick={() => (dialogo = "qr")}
    >
      <Icono nombre="qr" tamano={14} /> Veri*factu
    </button>
  {/if}
  <button type="button" class="boton boton-secundario" disabled={id === null} title="Imprimir (Ctrl+P)" onclick={() => (dialogo = "imprimir")}>
    <Icono nombre="imprimir" /> {etiqueta}
  </button>
  {#if id !== null}
    <MenuAcciones
      id="{idBase}-menu"
      etiqueta="Salida"
      {arriba}
      opciones={[
        { etiqueta: "Reimprimir", descripcion: "Un ejemplar al momento (Ctrl+Mayús+P)", accion: reimprimir },
        { etiqueta: "Enviar por correo…", descripcion: "Prepara el mensaje con el PDF en la bandeja", accion: () => (dialogo = "correo") },
        ...(qr ? [{ etiqueta: "Ver el QR de Veri*factu", accion: () => (dialogo = "qr") }] : []),
      ]}
    />
  {/if}
</div>

{#if dialogo === "imprimir" && id !== null}
  <DialogoImprimir
    {id}
    {descripcion}
    oncerrar={() => (dialogo = null)}
    onhecho={() => {
      dialogo = null;
      avisos.avisar(`Abierto el PDF de ${descripcion}`);
    }}
  />
{/if}

{#if dialogo === "correo" && id !== null}
  <DialogoEnviarDocumento
    {id}
    {descripcion}
    oncerrar={() => (dialogo = null)}
    onhecho={(m) => {
      dialogo = null;
      avisos.avisar(`Mensaje para ${m.para.join(", ")} en la bandeja de salida`, 4000);
      navegacion.ir("correo");
    }}
  />
{/if}

{#if dialogo === "qr" && qr}
  <DialogoQr {qr} {descripcion} oncerrar={() => (dialogo = null)} />
{/if}

<style>
  .chip-qr {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    height: 1.5rem;
    padding: 0 0.5rem;
    border: 1px solid color-mix(in srgb, var(--estado-cobrada) 45%, var(--borde));
    border-radius: 999px;
    background: color-mix(in srgb, var(--estado-cobrada) 10%, var(--superficie));
    color: var(--estado-cobrada);
    font-size: 11px;
    font-weight: 600;
  }
</style>
