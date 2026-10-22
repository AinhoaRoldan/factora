
<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { sesion } from "../sesion.svelte";
  import type { ElementoConfiguracion, EstadoCopiaConfiguracion, InformeCopiaConfiguracion, ResumenEmpresa } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import BarraAvance from "../multiempresa/BarraAvance.svelte";
  import ElegirEmpresas from "../multiempresa/ElegirEmpresas.svelte";
  import { seguirAvance } from "../multiempresa/avance.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialCopiarConfiguracion } from "./tutorial";

  // «Copiar la configuración a otras empresas»: la de la empresa abierta es el origen. Se elige qué
  // copiar y a qué empresas, se ve qué cambiaría en cada una y solo después de confirmar se aplica.
  // Las listas solo reciben lo que les falta: lo que ya tienen no se pisa.

  let { oncerrar }: { oncerrar: () => void } = $props();

  usarTutorial(tutorialCopiarConfiguracion);

  const ELEMENTOS: { valor: ElementoConfiguracion; etiqueta: string; ayuda: string }[] = [
    { valor: "tipos_iva", etiqueta: "Tipos de IVA", ayuda: "Añade los que no tenga la empresa." },
    { valor: "epigrafes", etiqueta: "Epígrafes de gasto", ayuda: "Añade los que no tenga." },
    { valor: "formas_pago", etiqueta: "Formas de pago", ayuda: "Añade las que no tenga, por nombre." },
    { valor: "familias", etiqueta: "Familias de artículos", ayuda: "Añade las que no tenga." },
    { valor: "rutas", etiqueta: "Rutas", ayuda: "Añade las que no tenga." },
    { valor: "conceptos_bancarios", etiqueta: "Conceptos bancarios", ayuda: "Añade los que no tenga." },
    { valor: "funcionamiento", etiqueta: "Opciones de funcionamiento", ayuda: "Resumir artículos, descuentos, avisos, límite de tiques… Se igualan a las de esta empresa." },
    { valor: "textos", etiqueta: "Textos COPIA y DUPLICADO", ayuda: "Se igualan a los de esta empresa." },
  ];
  const ESTADOS: Record<EstadoCopiaConfiguracion, { texto: string; clase: string }> = {
    cambiaria: { texto: "Cambiaría", clase: "text-estado-emitida" },
    aplicada: { texto: "Copiada", clase: "text-estado-cobrada" },
    sin_cambios: { texto: "Ya la tiene", clase: "text-texto-2" },
    fallida: { texto: "Error", clase: "text-peligro" },
  };

  const avance = seguirAvance("configuracion");

  let empresas = $state<ResumenEmpresa[]>([]);
  let elegidas = $state<string[]>([]);
  let marcados = $state<Record<ElementoConfiguracion, boolean>>({
    tipos_iva: true,
    epigrafes: false,
    formas_pago: true,
    familias: false,
    rutas: false,
    conceptos_bancarios: false,
    funcionamiento: false,
    textos: false,
  });
  let actualizarFormas = $state(false);
  let informe = $state<InformeCopiaConfiguracion | null>(null);
  let simuladaCon = $state("");
  let confirmando = $state(false);
  let ocupado = $state(false);
  let botonSimular = $state<HTMLButtonElement>();
  let error = $state<string | null>(null);

  const elementos = $derived(ELEMENTOS.filter((e) => marcados[e.valor]).map((e) => e.valor));
  const origen = $derived(sesion.empresa?.codigo ?? "");
  const destinos = $derived(empresas.filter((e) => e.codigo !== origen));
  const peticion = $derived(`${elementos.join(",")}|${actualizarFormas}|${[...elegidas].sort().join(",")}`);
  const aplicables = $derived(
    informe?.simulado && simuladaCon === peticion ? informe.empresas.filter((e) => e.estado === "cambiaria").length : 0,
  );

  onMount(async () => {
    try {
      empresas = await api.empresas.listar();
    } catch (e) {
      error = mensajeError(e);
    }
  });

  async function ejecutar(confirmar: boolean) {
    if (ocupado || elegidas.length === 0 || elementos.length === 0) return;
    ocupado = true;
    error = null;
    avance.reiniciar();
    try {
      const pedida = peticion;
      informe = await api.multiempresa.copiarConfiguracion({
        origen,
        destinos: elegidas,
        elementos,
        actualizar_formas_pago: actualizarFormas,
        confirmar,
      });
      simuladaCon = confirmar ? "" : pedida;
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
      confirmando = false;
      // Con el botón pulsado deshabilitado el foco caía al fondo y Esc dejaba de cerrar la ventana.
      await tick();
      botonSimular?.focus();
    }
  }
</script>

<Dialogo id="copiar-config" titulo="Copiar la configuración a otras empresas" subtitulo="Origen: {sesion.empresa?.nombre ?? ''}" ancho="max-w-3xl" {error} {oncerrar}>
  <div class="flex flex-col gap-4">
    <fieldset class="flex flex-col gap-2" data-tutorial="copiar-config-elementos">
      <legend class="mb-1 text-[12px] font-medium text-texto-2">Qué copiar</legend>
      <div class="grid grid-cols-1 gap-x-6 gap-y-2 sm:grid-cols-2">
        {#each ELEMENTOS as el (el.valor)}
          <Casilla id="copiar-config-{el.valor}" etiqueta={el.etiqueta} descripcion={el.ayuda} bind:checked={marcados[el.valor]} />
        {/each}
      </div>
      <div data-tutorial="copiar-config-formas">
        <Casilla
          id="copiar-config-actualizar-formas"
          etiqueta="Cambiar también las formas de pago que ya existen con el mismo nombre"
          descripcion="Sin marcar, las que ya tiene la empresa no se tocan."
          bind:checked={actualizarFormas}
        />
      </div>
    </fieldset>

    <ElegirEmpresas id="copiar-config-empresas" etiqueta="Empresas a las que copiar" empresas={destinos} bind:elegidas altura="max-h-44" />

    {#if ocupado}<BarraAvance avance={avance.actual} texto={confirmando ? "Copiando" : "Comprobando"} />{/if}

    {#if informe}
      <section class="flex flex-col gap-2" aria-live="polite" data-tutorial="copiar-config-informe">
        <h3 class="text-[13px] font-semibold">
          {informe.simulado
            ? "Esto cambiaría (todavía no se ha tocado ninguna empresa)"
            : `Resultado: ${informe.aplicadas} copiadas, ${informe.sin_cambios} ya la tenían${informe.fallidas ? `, ${informe.fallidas} con error` : ""}`}
        </h3>
        <div class="max-h-56 overflow-y-auto rounded-md border border-borde">
          <table class="u-listado" aria-label="Resultado por empresa">
            <colgroup><col class="w-52" /><col class="w-28" /><col /></colgroup>
            <thead><tr><th>Empresa</th><th>Estado</th><th>Cambios</th></tr></thead>
            <tbody>
              {#each informe.empresas as r (r.empresa.codigo)}
                {@const detalle = r.error ?? r.cambios.map((c) => c.detalle).join(" · ")}
                <tr>
                  <td class="truncate" title={r.empresa.nombre}><span class="text-texto-2 tabular-nums">{r.empresa.codigo}</span> · {r.empresa.nombre}</td>
                  <td class={ESTADOS[r.estado].clase}>{ESTADOS[r.estado].texto}</td>
                  <td class="truncate text-texto-2" title={detalle}>{detalle}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {/if}
  </div>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>{informe && !informe.simulado ? "Cerrar" : "Cancelar"} <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-secundario" disabled={ocupado || elegidas.length === 0 || elementos.length === 0} onclick={() => ejecutar(false)} data-tutorial="copiar-config-simular" bind:this={botonSimular}>
      <Icono nombre="buscar" /> Ver qué cambiaría
    </button>
    <button type="button" class="boton boton-primario" disabled={ocupado || aplicables === 0} onclick={() => (confirmando = true)} data-tutorial="copiar-config-copiar">
      <Icono nombre="exportar" /> Copiar{aplicables ? ` a ${aplicables}` : ""}…
    </button>
  {/snippet}
</Dialogo>

{#if confirmando}
  <Confirmacion
    titulo="¿Copiar la configuración a {aplicables} {aplicables === 1 ? 'empresa' : 'empresas'}?"
    mensaje="Se añadirá lo que les falta y se igualarán las opciones y textos elegidos. Lo que ya tienen en las listas no se borra. Haz antes una copia de seguridad si tienes dudas."
    textoConfirmar={ocupado ? "Copiando…" : "Copiar"}
    {ocupado}
    {error}
    onconfirmar={() => ejecutar(true)}
    oncancelar={() => (confirmando = false)}
  />
{/if}
