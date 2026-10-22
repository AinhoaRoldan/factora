<script lang="ts">
  import { formatearImporte, hoyIso, sumarImportes } from "../numeros";
  import { onMount } from "svelte";
  import * as api from "../api";
  import { elegirDestinoRemesa } from "../dialogos";
  import { mensajeError } from "../errores";
    import type { CuentaConSaldo, ReciboPendiente } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialDialogoRemesa } from "./tutorial";

  // «A disco» de FactuCont: genera el XML SEPA (pain.008, CORE) de los recibos, lo guarda donde
  // elija el usuario y marca los recibos como cobrados (se puede deshacer).

  usarTutorial(tutorialDialogoRemesa);

  let {
    recibos,
    ongenerada,
    oncerrar,
  }: {
    recibos: ReciboPendiente[];
    ongenerada: (texto: string, incluidos: Set<string>) => void;
    oncerrar: () => void;
  } = $props();

  const noDomiciliables = $derived(recibos.filter((r) => !r.domiciliable));
  const domiciliables = $derived(recibos.filter((r) => r.domiciliable));
  const total = $derived(sumarImportes(domiciliables.map((r) => r.importe)));

  let fechaCobro = $state<string | null>(null);
  let omitir = $state(true);
  let cuentas = $state<CuentaConSaldo[]>([]);
  let cuentaId = $state<number | null>(null);

  const opcionesCuenta = $derived([
    { valor: null as number | null, etiqueta: "(no apuntar en el banco)" },
    ...cuentas.filter((c) => c.activa).map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre })),
  ]);

  onMount(async () => {
    try {
      cuentas = await api.bancos.listarCuentas();
    } catch {
      cuentas = [];
    }
  });
  let error = $state<string | null>(null);
  let ocupado = $state(false);

  async function generar() {
    if (ocupado) return;
    error = null;
    const ruta = await elegirDestinoRemesa(`remesa-${hoyIso()}.xml`);
    if (!ruta) return;
    ocupado = true;
    try {
      const r = await api.remesas.generar(
        { plazos: recibos.map((x) => x.plazo), fecha_cobro: fechaCobro, omitir_no_domiciliables: omitir, cuenta_id: cuentaId },
        ruta,
      );
      const omitidos = new Set(r.omitidos.map((o) => o.numero));
      const incluidos = new Set(recibos.map((x) => x.numero).filter((n) => !omitidos.has(n)));
      let texto = `Remesa ${r.remesa.identificador}: ${r.remesa.recibos} recibos por ${formatearImporte(r.remesa.total)}, guardada en ${ruta}. Los recibos quedan cobrados.`;
      if (r.remesa.cuenta_id) texto += " El abono queda apuntado en el banco.";
      if (r.omitidos.length > 0) {
        texto += `\nNo incluidos: ${r.omitidos.map((o) => `${o.numero} (${o.cliente}: ${o.motivo})`).join("; ")}.`;
      }
      ongenerada(texto, incluidos);
    } catch (e) {
      error = mensajeError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo titulo="Generar remesa SEPA" descripcion="Adeudos directos SEPA CORE · fichero XML pain.008.001.02" ancho={560} {error} {oncerrar}>
  <div class="flex flex-col gap-4">
    <dl class="grid grid-cols-[11rem_1fr] gap-y-1 text-[13px]" data-tutorial="recibos-remesa-resumen">
      <dt class="text-texto-2">Recibos domiciliables</dt>
      <dd class="tabular-nums"><strong>{domiciliables.length}</strong> · {formatearImporte(total)}</dd>
      {#if noDomiciliables.length > 0}
        <dt class="text-texto-2">Sin IBAN o mandato</dt>
        <dd>
          <span class="tabular-nums">{noDomiciliables.length}</span>:
          {noDomiciliables.slice(0, 4).map((r) => `${r.numero} (${r.cliente})`).join(", ")}{noDomiciliables.length > 4 ? "…" : ""}
        </dd>
      {/if}
    </dl>
    <Campo id="remesa-fecha" etiqueta="Fecha de cobro" ayuda="Vacía: el vencimiento de cada recibo (como pronto, mañana).">
      <div class="w-40"><CampoFecha id="remesa-fecha" opcional bind:valor={fechaCobro} describedby="remesa-fecha-mensaje" /></div>
    </Campo>
    {#if cuentas.length > 0}
      <Campo id="remesa-cuenta" etiqueta="Apuntar el abono en" ayuda="Opcional: apunta el total en esa cuenta (Bancos). Las devoluciones apuntarán allí su cargo.">
        <Selector id="remesa-cuenta" opciones={opcionesCuenta} bind:valor={cuentaId} describedby="remesa-cuenta-mensaje" />
      </Campo>
    {/if}
    {#if noDomiciliables.length > 0}
      <Casilla
        id="remesa-omitir"
        etiqueta="Dejar fuera los recibos que no se pueden domiciliar"
        descripcion="Si no, la remesa no se genera hasta completar el IBAN y el mandato de esos clientes."
        bind:checked={omitir}
      />
    {/if}
  </div>
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar</button>
    <button type="button" class="boton boton-primario" disabled={ocupado || domiciliables.length === 0} onclick={generar} data-tutorial="recibos-generar">
      {ocupado ? "Generando…" : "Generar y guardar…"}
    </button>
  {/snippet}
</Dialogo>
