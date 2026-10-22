<script lang="ts">
  import { formatearFecha, formatearImporte, hoyIso } from "../numeros";
  import { onMount } from "svelte";
  import * as api from "../api";
    import { erroresFormulario } from "../formularios";
  import type { ClaseDevolucion, Devolucion, DevolucionDetallada, ReciboRemesado, ResumenRemesa } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDevolucion } from "./tutorial";

  // Devolución registrada a mano: el banco no ha cobrado (o ha devuelto) un recibo de la remesa.
  // El recibo vuelve a quedar pendiente y, si la remesa apuntó su abono en una cuenta, se apunta
  // allí el cargo.

  usarTutorial(tutorialDevolucion);

  const CAMPOS = ["numero", "motivo", "fecha"] as const;

  let {
    remesa,
    devoluciones,
    onregistrada,
    oncerrar,
  }: {
    remesa: ResumenRemesa;
    /** Devoluciones ya registradas (de cualquier remesa). */
    devoluciones: DevolucionDetallada[];
    onregistrada: (d: Devolucion) => void;
    oncerrar: () => void;
  } = $props();

  let recibos = $state<ReciboRemesado[]>([]);
  let motivos = $state<[string, string][]>([]);
  let numero = $state<string | null>(null);
  let motivo = $state<string | null>("AM04");
  let clase = $state<ClaseDevolucion>("devolucion");
  let fecha = $state<string | null>(hoyIso());
  let errores = $state<Record<string, string>>({});
  let general = $state<string | null>(null);
  let guardando = $state(false);

  const devueltos = $derived(new Set(devoluciones.filter((d) => d.remesa_id === remesa.id).map((d) => d.recibo.numero)));
  const opcionesRecibo = $derived([
    { valor: null as string | null, etiqueta: "(elige el recibo)" },
    ...recibos
      .filter((r) => !devueltos.has(r.numero))
      .map((r) => ({ valor: r.numero as string | null, etiqueta: `${r.numero} · ${r.cliente} · ${formatearImporte(r.importe)} · cobro ${formatearFecha(r.fecha_cobro)}` })),
  ]);
  const opcionesMotivo = $derived(motivos.map(([c, d]) => ({ valor: c as string | null, etiqueta: `${c} · ${d}` })));

  onMount(async () => {
    try {
      const [r, m] = await Promise.all([api.remesas.obtener(remesa.id), api.remesas.motivosDevolucion()]);
      recibos = r.recibos;
      motivos = m;
    } catch (e) {
      general = erroresFormulario(e, CAMPOS).general;
    }
  });

  async function guardar() {
    if (guardando) return;
    guardando = true;
    general = null;
    errores = {};
    try {
      if (!numero) {
        errores = { numero: "Elige el recibo devuelto" };
        return;
      }
      onregistrada(await api.remesas.registrarDevolucion({ remesa_id: remesa.id, numero, motivo: motivo ?? "", fecha, clase }));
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

<Dialogo id="devolucion" titulo="Registrar devolución" subtitulo={`Remesa ${remesa.identificador}`} ancho="max-w-xl" {oncerrar} onteclado={teclado}>
  {#if general}
    <div role="alert" class="mb-4 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" clase="mt-px" />
      <span>{general}</span>
    </div>
  {/if}
  <div class="grid grid-cols-6 gap-x-3 gap-y-3">
    <Campo id="devolucion-recibo" etiqueta="Recibo devuelto" error={errores.numero} clase="col-span-6">
      <Selector id="devolucion-recibo" opciones={opcionesRecibo} bind:valor={numero} invalido={Boolean(errores.numero)}
        describedby={errores.numero ? "devolucion-recibo-mensaje" : undefined} />
    </Campo>
    <Campo id="devolucion-motivo" etiqueta="Motivo" error={errores.motivo} ayuda="El código que da el banco (en el extracto o en el aviso de devolución)." clase="col-span-6">
      <Selector id="devolucion-motivo" opciones={opcionesMotivo} bind:valor={motivo} invalido={Boolean(errores.motivo)} describedby="devolucion-motivo-mensaje" />
    </Campo>
    <Campo id="devolucion-fecha" etiqueta="Fecha del cargo" error={errores.fecha} clase="col-span-2">
      <CampoFecha id="devolucion-fecha" bind:valor={fecha} invalido={Boolean(errores.fecha)} describedby={errores.fecha ? "devolucion-fecha-mensaje" : undefined} />
    </Campo>
    <div class="col-span-4 flex flex-col gap-1" data-tutorial="recibos-devolucion-clase">
      <span id="devolucion-clase" class="text-[12px] font-medium text-texto-2">Tipo</span>
      <div role="radiogroup" aria-labelledby="devolucion-clase" class="flex h-8 rounded-md border border-borde bg-fondo p-0.5">
        {#each [{ v: "devolucion" as ClaseDevolucion, t: "Devolución" }, { v: "rechazo" as ClaseDevolucion, t: "Rechazo" }] as opcion (opcion.v)}
          <button
            type="button"
            role="radio"
            aria-checked={clase === opcion.v}
            onclick={() => (clase = opcion.v)}
            class={["flex-1 rounded text-[13px] font-medium", clase === opcion.v ? "bg-superficie shadow-sm ring-1 ring-borde" : "text-texto-2 hover:text-texto"]}
          >
            {opcion.t}
          </button>
        {/each}
      </div>
    </div>
    {#if remesa.cuenta_id}
      <p class="col-span-6 text-[12px] text-texto-2">La remesa apuntó su abono en el banco: se apuntará también el cargo del recibo devuelto.</p>
    {/if}
  </div>

  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={guardando} onclick={guardar} data-tutorial="recibos-devolucion-guardar">
      {guardando ? "Registrando…" : "Registrar"} <kbd>Ctrl+Intro</kbd>
    </button>
  {/snippet}
</Dialogo>
