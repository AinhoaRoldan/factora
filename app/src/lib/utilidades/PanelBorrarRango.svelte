<script lang="ts">
  import { formatearFecha, formatearImporte } from "../numeros";
  import * as api from "../api";
    import { erroresFormulario } from "../formularios";
  import type { InformeBorrado, RangoDocumentos, TipoDocumento } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import Selector from "../componentes/Selector.svelte";

  // Editar → Borrar un rango de documentos. Primero se previsualiza; luego se borra.
  const TIPOS: { valor: TipoDocumento; etiqueta: string }[] = [
    { valor: "factura", etiqueta: "Facturas de ingresos" },
    { valor: "albaran", etiqueta: "Albaranes" },
    { valor: "presupuesto", etiqueta: "Presupuestos" },
    { valor: "tique", etiqueta: "Ventas en mostrador" },
    { valor: "gasto", etiqueta: "Gastos" },
    { valor: "pedido_proveedor", etiqueta: "Pedidos a proveedores" },
  ];
  const CAMPOS = ["rango", "ejercicio", "hasta_numero", "hasta"];

  let tipo = $state<TipoDocumento>("albaran");
  let serie = $state("");
  let ejercicio = $state(String(new Date().getFullYear()));
  let desdeNumero = $state("");
  let hastaNumero = $state("");
  let desde = $state<string | null>(null);
  let hasta = $state<string | null>(null);
  let informe = $state<InformeBorrado | null>(null);
  let errores = $state<Record<string, string>>({});
  let general = $state<string | null>(null);
  let confirmar = $state(false);
  let ocupado = $state(false);

  function numero(texto: string): number | null {
    const n = Number.parseInt(texto.trim(), 10);
    return Number.isFinite(n) && n >= 0 ? n : null;
  }

  function rango(simular: boolean): RangoDocumentos {
    return {
      tipo,
      serie,
      ejercicio: numero(ejercicio),
      desde_numero: numero(desdeNumero),
      hasta_numero: numero(hastaNumero),
      desde,
      hasta,
      simular,
    };
  }

  async function ejecutar(simular: boolean) {
    if (ocupado) return;
    ocupado = true;
    errores = {};
    general = null;
    try {
      informe = await api.utilidades.borrarRango(rango(simular));
    } catch (e) {
      const r = erroresFormulario(e, CAMPOS);
      errores = r.campos;
      general = errores.rango ?? r.general;
      informe = null;
    } finally {
      ocupado = false;
      confirmar = false;
    }
  }

  function invalidar() {
    if (informe?.simulado) informe = null;
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.defaultPrevented && (e.target as HTMLElement).tagName === "INPUT") {
      e.preventDefault();
      ejecutar(true);
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="flex max-w-5xl flex-col gap-4" onkeydown={teclado}>
  <section class="u-tarjeta" data-tutorial="utilidades-borrar">
    <h2 class="u-titulo">Borrar un rango de documentos</h2>
    <p class="u-texto">
      Borra los documentos de una serie entre dos números o fechas. Nunca se borran las facturas ni los tiques emitidos
      (se anulan o rectifican), los documentos ya convertidos en otro ni los de ejercicios archivados: se listan como omitidos.
      Las existencias se recalculan solas.
    </p>
    <div class="mt-4 grid grid-cols-12 gap-x-3 gap-y-3">
      <Campo id="rango-tipo" etiqueta="Documentos" clase="col-span-4">
        <Selector id="rango-tipo" opciones={TIPOS} bind:valor={tipo} oncambio={invalidar} />
      </Campo>
      <Campo id="rango-serie" etiqueta="Serie" ayuda="Vacía = general" clase="col-span-2">
        <input id="rango-serie" class="entrada uppercase" maxlength="3" bind:value={serie} oninput={invalidar} />
      </Campo>
      <Campo id="rango-ejercicio" etiqueta="Ejercicio" error={errores.ejercicio} clase="col-span-2">
        <input id="rango-ejercicio" class="entrada tabular-nums" inputmode="numeric" maxlength="4" bind:value={ejercicio} oninput={invalidar}
          aria-invalid={errores.ejercicio ? "true" : undefined} aria-describedby="rango-ejercicio-mensaje" />
      </Campo>
      <Campo id="rango-desde-numero" etiqueta="Desde el nº" clase="col-span-2">
        <input id="rango-desde-numero" class="entrada text-right tabular-nums" inputmode="numeric" bind:value={desdeNumero} oninput={invalidar} />
      </Campo>
      <Campo id="rango-hasta-numero" etiqueta="Hasta el nº" error={errores.hasta_numero} clase="col-span-2">
        <input id="rango-hasta-numero" class="entrada text-right tabular-nums" inputmode="numeric" bind:value={hastaNumero} oninput={invalidar}
          aria-invalid={errores.hasta_numero ? "true" : undefined} aria-describedby="rango-hasta-numero-mensaje" />
      </Campo>
      <Campo id="rango-desde" etiqueta="Desde la fecha" clase="col-span-3">
        <CampoFecha id="rango-desde" opcional placeholder="Cualquiera" bind:valor={desde} oncambio={invalidar} />
      </Campo>
      <Campo id="rango-hasta" etiqueta="Hasta la fecha" error={errores.hasta} clase="col-span-3">
        <CampoFecha id="rango-hasta" opcional placeholder="Cualquiera" bind:valor={hasta} oncambio={invalidar} invalido={Boolean(errores.hasta)} />
      </Campo>
      <div class="col-span-6 flex items-end justify-end gap-2">
        <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={() => ejecutar(true)} data-tutorial="utilidades-previsualizar">
          <Icono nombre="buscar" /> Previsualizar <kbd>Intro</kbd>
        </button>
        <button type="button" class="boton boton-peligro" disabled={ocupado || !informe?.simulado || informe.borrados.length === 0} data-tutorial="utilidades-borrar-rango"
          onclick={() => (confirmar = true)}>
          <Icono nombre="borrar" /> Borrar {informe?.simulado && informe.borrados.length ? informe.borrados.length : ""}
        </button>
      </div>
    </div>
    {#if general}
      <p role="alert" class="u-resultado u-error mt-3"><Icono nombre="alerta" clase="mt-px" />{general}</p>
    {/if}
  </section>

  {#if informe}
    <section class="u-tarjeta p-0!" aria-live="polite">
      <header class="flex items-center gap-2 px-4 py-3">
        <Icono nombre={informe.simulado ? "buscar" : "hecho"} clase={informe.simulado ? "text-texto-2" : "text-estado-cobrada"} />
        <h2 class="u-titulo">
          {#if informe.simulado}
            Se borrarían {informe.borrados.length} {informe.borrados.length === 1 ? "documento" : "documentos"}
          {:else}
            Borrados {informe.borrados.length} {informe.borrados.length === 1 ? "documento" : "documentos"}
          {/if}
          {#if informe.omitidos.length}· {informe.omitidos.length} omitidos{/if}
        </h2>
      </header>
      {#if informe.borrados.length || informe.omitidos.length}
        <table class="u-listado border-t border-borde" aria-label="Documentos del rango">
          <colgroup><col class="w-32" /><col class="w-28" /><col /><col class="w-32" /><col class="w-[38%]" /></colgroup>
          <thead><tr><th>Número</th><th>Fecha</th><th>Tercero</th><th class="text-right!">Total</th><th>Resultado</th></tr></thead>
          <tbody>
            {#each informe.borrados as d (d.id)}
              <tr>
                <td class="tabular-nums">{d.numero_visible}</td>
                <td class="tabular-nums">{formatearFecha(d.fecha)}</td>
                <td>{d.tercero}</td>
                <td class="text-right tabular-nums">{formatearImporte(d.total)}</td>
                <td class="text-peligro">{informe.simulado ? "Se borrará" : "Borrado"}</td>
              </tr>
            {/each}
            {#each informe.omitidos as d (d.id)}
              <tr>
                <td class="tabular-nums">{d.numero_visible}</td>
                <td class="tabular-nums">{formatearFecha(d.fecha)}</td>
                <td>{d.tercero}</td>
                <td class="text-right tabular-nums">{formatearImporte(d.total)}</td>
                <td class="text-texto-2" title={d.motivo}>Se conserva: {d.motivo}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="border-t border-borde px-4 py-6 text-center text-[13px] text-texto-2">Ningún documento en ese rango.</p>
      {/if}
    </section>
  {/if}
</div>

{#if confirmar && informe}
  <Confirmacion
    titulo="¿Borrar {informe.borrados.length} {informe.borrados.length === 1 ? 'documento' : 'documentos'}?"
    mensaje="Se borrarán con sus líneas y plazos. Esta acción no se puede deshacer: haz antes una copia si tienes dudas."
    textoConfirmar={ocupado ? "Borrando…" : "Borrar"}
    ocupado={ocupado}
    onconfirmar={() => ejecutar(false)}
    oncancelar={() => (confirmar = false)}
  />
{/if}
