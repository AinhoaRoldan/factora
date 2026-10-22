<script lang="ts">
    import { formatearFecha, formatearImporte, sumarImportes } from "../numeros";
  import type { ReciboPendiente } from "../tipos";
  import Icono, { type NombreIcono } from "../componentes/Icono.svelte";

  // Lista de recibos con marcas (Disponibles o Seleccionados). Clic o Espacio marca la fila;
  // la tecla de la acción (Intro o Supr) o el botón la aplican a las marcadas (o a la activa).

  let {
    id,
    titulo,
    vacio,
    recibos,
    accion,
    iconoAccion,
    tecla,
    onaccion,
  }: {
    id: string;
    titulo: string;
    vacio: string;
    recibos: ReciboPendiente[];
    accion: string;
    iconoAccion: NombreIcono;
    tecla: "Intro" | "Supr";
    onaccion: (recibos: ReciboPendiente[]) => void;
  } = $props();

  let marcados = $state(new Set<string>());
  let activo = $state(0);

  const marcadosVisibles = $derived(recibos.filter((r) => marcados.has(r.numero)));
  const total = $derived(sumarImportes(recibos.map((r) => r.importe)));

  function alternar(r: ReciboPendiente) {
    const nuevos = new Set(marcados);
    if (nuevos.has(r.numero)) nuevos.delete(r.numero);
    else nuevos.add(r.numero);
    marcados = nuevos;
  }

  function aplicar(todos = false) {
    const elegidos = todos ? recibos : marcadosVisibles.length > 0 ? marcadosVisibles : recibos.slice(activo, activo + 1);
    if (elegidos.length === 0) return;
    onaccion(elegidos);
    marcados = new Set();
    activo = Math.min(activo, Math.max(0, recibos.length - elegidos.length - 1));
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      activo = Math.max(0, Math.min(recibos.length - 1, activo + (e.key === "ArrowDown" ? 1 : -1)));
      document.getElementById(`${id}-${activo}`)?.scrollIntoView({ block: "nearest" });
    } else if (e.key === " " && recibos[activo]) {
      e.preventDefault();
      alternar(recibos[activo]);
    } else if ((tecla === "Intro" && e.key === "Enter") || (tecla === "Supr" && e.key === "Delete")) {
      e.preventDefault();
      aplicar();
    }
  }
</script>

<section class="u-tarjeta flex min-h-0 flex-col p-0!">
  <header class="flex items-center gap-2 px-4 py-2.5">
    <h2 class="u-titulo">{titulo}</h2>
    <span class="text-[12px] text-texto-2 tabular-nums">{recibos.length} · {formatearImporte(total)}</span>
    <div class="ml-auto flex gap-1.5">
      <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" disabled={recibos.length === 0} onclick={() => aplicar(true)}>
        {accion} todos
      </button>
      <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" disabled={recibos.length === 0} onclick={() => aplicar()}
        title="{accion} los marcados ({tecla})">
        {#if iconoAccion === "izquierda"}<Icono nombre={iconoAccion} tamano={14} />{/if}
        {accion}
        {#if iconoAccion !== "izquierda"}<Icono nombre={iconoAccion} tamano={14} />{/if}
      </button>
    </div>
  </header>
  <div class="h-72 overflow-y-auto border-t border-borde">
    <table class="u-listado" role="grid" aria-label={titulo} aria-multiselectable="true" tabindex="0" onkeydown={teclado}
      aria-activedescendant={recibos.length ? `${id}-${activo}` : undefined}>
      <colgroup><col class="w-9" /><col class="w-28" /><col class="w-28" /><col /><col class="w-24" /><col class="w-9" /></colgroup>
      <thead>
        <tr><th></th><th>Vence</th><th>Recibo</th><th>Cliente</th><th class="text-right!">Importe</th><th></th></tr>
      </thead>
      <tbody>
        {#each recibos as r, i (r.numero)}
          <tr id="{id}-{i}" aria-selected={marcados.has(r.numero)} class={[i === activo && "fila-activa"]}
            onclick={() => { activo = i; alternar(r); }} ondblclick={() => onaccion([r])}>
            <td>
              <span class={["marca", marcados.has(r.numero) && "marcada"]} aria-hidden="true">
                {#if marcados.has(r.numero)}<Icono nombre="hecho" tamano={12} />{/if}
              </span>
            </td>
            <td class="tabular-nums">{formatearFecha(r.vencimiento)}</td>
            <td class="tabular-nums" title={r.concepto}>{r.numero}</td>
            <td title={r.cliente}>{r.cliente || "—"}</td>
            <td class="text-right tabular-nums">{formatearImporte(r.importe)}</td>
            <td title={r.motivo ?? "Domiciliable: tiene IBAN y mandato SEPA"}>
              {#if r.domiciliable}
                <Icono nombre="bancos" tamano={14} clase="text-estado-cobrada" />
              {:else}
                <Icono nombre="alerta" tamano={14} clase="text-texto-2" />
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if recibos.length === 0}
      <p class="px-4 py-8 text-center text-[13px] text-texto-2">{vacio}</p>
    {/if}
  </div>
</section>

<style>
  .marca {
    display: grid;
    width: 15px;
    height: 15px;
    place-items: center;
    border: 1px solid var(--borde);
    border-radius: 3px;
    background: var(--superficie);
  }
  .marcada {
    border-color: var(--acento);
    background: var(--acento);
    color: var(--sobre-acento);
  }
  .fila-activa td:first-child {
    box-shadow: inset 2px 0 0 var(--borde);
  }
</style>
