<script lang="ts">
  import { formatearFechaHora, formatearTamano, hoyIso } from "../numeros";
  import { onMount } from "svelte";
  import * as api from "../api";
  import { elegirCopia, elegirDestinoCopia } from "../dialogos";
  import { mensajeError } from "../errores";
    import type { InfoCopia } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import DialogoRestaurar from "./DialogoRestaurar.svelte";

  let copias = $state<InfoCopia[]>([]);
  let seleccionada = $state<string | null>(null);
  let ocupado = $state(false);
  let resultado = $state<{ ok: boolean; texto: string } | null>(null);
  let aRestaurar = $state<InfoCopia | null>(null);

  onMount(cargar);

  async function cargar() {
    try {
      copias = await api.utilidades.listarCopias(null);
      if (!copias.some((c) => c.ruta === seleccionada)) seleccionada = copias[0]?.ruta ?? null;
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
  }

  async function hacerCopia(elegir: boolean) {
    if (ocupado) return;
    let destino: string | null = null;
    if (elegir) {
      destino = await elegirDestinoCopia(`copia-${hoyIso()}.factora`);
      if (!destino) return;
    }
    ocupado = true;
    try {
      const copia = await api.utilidades.hacerCopia(destino);
      resultado = { ok: true, texto: `Copia guardada en ${copia.ruta} (${formatearTamano(copia.tamano)}).` };
      await cargar();
      seleccionada = copia.ruta;
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    } finally {
      ocupado = false;
    }
  }

  async function restaurarDeFichero() {
    const origen = await elegirCopia();
    if (!origen) return;
    try {
      aRestaurar = await api.utilidades.leerCopia(origen);
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
  }

  function restaurada(texto: string) {
    aRestaurar = null;
    resultado = { ok: true, texto };
    cargar();
  }

  function teclaTabla(e: KeyboardEvent) {
    const i = copias.findIndex((c) => c.ruta === seleccionada);
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const j = Math.max(0, Math.min(copias.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)));
      seleccionada = copias[j]?.ruta ?? null;
    } else if (e.key === "Enter" && i >= 0) {
      e.preventDefault();
      aRestaurar = copias[i];
    }
  }

  function nombreFichero(ruta: string) {
    return ruta.split(/[\\/]/).pop() ?? ruta;
  }
</script>

<div class="flex max-w-5xl flex-col gap-4">
  <section class="u-tarjeta flex items-center gap-4" data-tutorial="utilidades-copia">
    <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="guardar" tamano={20} /></div>
    <div class="min-w-0">
      <h2 class="u-titulo">Copia de la empresa abierta</h2>
      <p class="u-texto">Se hace en caliente, sin cerrar el programa: un fichero <strong>.factora</strong> con la base de datos y sus datos de identificación.</p>
    </div>
    <div class="ml-auto flex shrink-0 gap-2">
      <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={() => hacerCopia(true)} data-tutorial="utilidades-guardar-en">
        <Icono nombre="carpeta" /> Guardar en…
      </button>
      <button type="button" class="boton boton-primario" disabled={ocupado} onclick={() => hacerCopia(false)} data-tutorial="utilidades-hacer-copia">
        <Icono nombre="guardar" /> {ocupado ? "Copiando…" : "Hacer copia"}
      </button>
    </div>
  </section>

  {#if resultado}
    <p role="status" class={["u-resultado", resultado.ok ? "u-ok" : "u-error"]}>
      <Icono nombre={resultado.ok ? "hecho" : "alerta"} clase={["mt-px", resultado.ok && "text-estado-cobrada"].filter(Boolean).join(" ")} />
      <span class="seleccionable min-w-0 break-all">{resultado.texto}</span>
    </p>
  {/if}

  <section class="u-tarjeta p-0!" data-tutorial="utilidades-copias">
    <header class="flex items-center gap-3 px-4 py-3">
      <div>
        <h2 class="u-titulo">Copias guardadas</h2>
        <p class="text-[12px] text-texto-2">En la carpeta de copias, de la más reciente a la más antigua.</p>
      </div>
      <div class="ml-auto flex gap-2">
        <button type="button" class="boton boton-secundario" onclick={restaurarDeFichero} data-tutorial="utilidades-restaurar-fichero">
          <Icono nombre="carpeta" /> Restaurar otro fichero…
        </button>
        <button type="button" class="boton boton-secundario" disabled={!seleccionada} data-tutorial="utilidades-restaurar"
          onclick={() => (aRestaurar = copias.find((c) => c.ruta === seleccionada) ?? null)}>
          <Icono nombre="restaurar" /> Restaurar…
        </button>
      </div>
    </header>
    <div class="border-t border-borde">
      <table class="u-listado" role="grid" aria-label="Copias guardadas" tabindex="0" onkeydown={teclaTabla}
        aria-activedescendant={seleccionada ? `copia-${copias.findIndex((c) => c.ruta === seleccionada)}` : undefined}>
        <colgroup><col class="w-40" /><col class="w-56" /><col class="w-36" /><col class="w-24" /><col /></colgroup>
        <thead>
          <tr><th>Fecha</th><th>Empresa</th><th>Contenido</th><th class="text-right!">Tamaño</th><th>Fichero</th></tr>
        </thead>
        <tbody>
          {#each copias as c, i (c.ruta)}
            <tr id="copia-{i}" aria-selected={c.ruta === seleccionada} onclick={() => (seleccionada = c.ruta)}
              ondblclick={() => (aRestaurar = c)}>
              <td class="tabular-nums">{formatearFechaHora(c.manifiesto.creada)}</td>
              <td><span class="text-texto-2 tabular-nums">{c.manifiesto.empresa.codigo}</span> · {c.manifiesto.empresa.nombre}</td>
              <td>{c.manifiesto.ejercicio ? `Ejercicio ${c.manifiesto.ejercicio}` : "Completa"}</td>
              <td class="text-right tabular-nums">{formatearTamano(c.tamano)}</td>
              <td class="text-texto-2" title={c.ruta}>{nombreFichero(c.ruta)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if copias.length === 0}
        <p class="px-4 py-8 text-center text-[13px] text-texto-2">Todavía no hay copias en la carpeta de copias.</p>
      {/if}
    </div>
  </section>
</div>

{#if aRestaurar}
  <DialogoRestaurar copia={aRestaurar} onrestaurada={restaurada} oncerrar={() => (aRestaurar = null)} />
{/if}
