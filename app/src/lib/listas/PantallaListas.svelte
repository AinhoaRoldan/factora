<script lang="ts">
  import { onMount, tick } from "svelte";
  import { fly } from "svelte/transition";
  import * as api from "../api";
  import { esEditable } from "../acciones";
  import { mensajeError } from "../errores";
  import type { FormaPagoGuardada, Vencimiento } from "../tipos";
  import BarraAtajos, { type Atajo } from "../componentes/BarraAtajos.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import DialogoFormaPago from "./DialogoFormaPago.svelte";
  import EditorLista from "./EditorLista.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialListas } from "./tutorial";

  usarTutorial(tutorialListas);

  // Configurar › Listas de FactuCont: formas de pago, familias y rutas.

  type Pestana = "formas" | "familias" | "rutas";
  const PESTANAS: { id: Pestana; nombre: string }[] = [
    { id: "formas", nombre: "Formas de pago" },
    { id: "familias", nombre: "Familias" },
    { id: "rutas", nombre: "Rutas" },
  ];

  let pestana = $state<Pestana>("formas");
  let formas = $state<FormaPagoGuardada[]>([]);
  let seleccionada = $state<number | null>(null);
  let error = $state<string | null>(null);
  /** `undefined` = cerrado; `null` = alta. */
  let editando = $state<FormaPagoGuardada | null | undefined>(undefined);
  let aBorrar = $state<FormaPagoGuardada | null>(null);
  let errorBorrado = $state<string | null>(null);
  let aviso = $state<string | null>(null);
  let tabla = $state<HTMLTableElement>();
  let temporizadorAviso: ReturnType<typeof setTimeout> | undefined;

  const actual = $derived(formas.find((f) => f.id === seleccionada) ?? null);
  const atajos = $derived<Atajo[]>(
    pestana === "formas"
      ? [
          { teclas: ["Ctrl+Tab"], accion: "Cambiar de pestaña" },
          { teclas: ["Ins"], accion: "Nueva" },
          { teclas: ["Intro"], accion: "Editar" },
          { teclas: ["Supr"], accion: "Borrar" },
          { teclas: ["↑", "↓"], accion: "Moverse" },
        ]
      : [
          { teclas: ["Ctrl+Tab"], accion: "Cambiar de pestaña" },
          { teclas: ["Intro"], accion: "Añadir debajo" },
          { teclas: ["Ctrl+Intro"], accion: "Guardar" },
        ],
  );

  onMount(async () => {
    await cargar();
    tabla?.focus();
  });

  async function cargar(seleccionar: number | null = seleccionada) {
    try {
      formas = await api.formasPago.listar();
      seleccionada = formas.some((f) => f.id === seleccionar) ? seleccionar : (formas[0]?.id ?? null);
      error = null;
    } catch (e) {
      error = mensajeError(e);
    }
  }

  function avisar(texto: string) {
    aviso = texto;
    clearTimeout(temporizadorAviso);
    temporizadorAviso = setTimeout(() => (aviso = null), 2500);
  }

  /** «1, 2 y 3 meses», «15 y 45 días», «a la vista». */
  function describir(vencimientos: Vencimiento[]): string {
    if (vencimientos.length === 0 || vencimientos.every((v) => v.cantidad === 0)) return "En la fecha del documento";
    const grupos = vencimientos.map((v) => `${v.cantidad} ${v.unidad === "meses" ? (v.cantidad === 1 ? "mes" : "meses") : v.cantidad === 1 ? "día" : "días"}`);
    return grupos.length === 1 ? `A ${grupos[0]}` : `A ${grupos.slice(0, -1).join(", ")} y ${grupos.at(-1)}`;
  }

  async function cambiarPestana(nueva: Pestana) {
    pestana = nueva;
    await tick();
    if (nueva === "formas") tabla?.focus();
    else document.getElementById(`pestana-${nueva}`)?.focus();
  }

  async function cerrarEditor(guardada?: FormaPagoGuardada) {
    const alta = editando === null;
    editando = undefined;
    if (guardada) {
      avisar(`${alta ? "Creada" : "Guardada"} la forma de pago «${guardada.nombre}»`);
      await cargar(guardada.id);
    }
    await tick();
    tabla?.focus();
  }

  async function borrar() {
    if (!aBorrar) return;
    const forma = aBorrar;
    try {
      await api.formasPago.borrar(forma.id);
      aBorrar = null;
      avisar(`Borrada la forma de pago «${forma.nombre}»`);
      await cargar(null);
      tabla?.focus();
    } catch (e) {
      errorBorrado = mensajeError(e);
    }
  }

  function teclado(e: KeyboardEvent) {
    if (editando !== undefined || aBorrar) return;
    if (e.ctrlKey && e.key === "Tab") {
      e.preventDefault();
      const i = PESTANAS.findIndex((p) => p.id === pestana);
      cambiarPestana(PESTANAS[(i + (e.shiftKey ? PESTANAS.length - 1 : 1)) % PESTANAS.length].id);
      return;
    }
    if (pestana !== "formas" || esEditable(e.target) || e.ctrlKey || e.altKey) return;
    if (e.target instanceof HTMLElement && e.target.closest("button, [role=tab]")) return;
    const i = formas.findIndex((f) => f.id === seleccionada);
    switch (e.key) {
      case "ArrowDown":
        seleccionada = formas[Math.min(i + 1, formas.length - 1)]?.id ?? null;
        break;
      case "ArrowUp":
        seleccionada = formas[Math.max(i - 1, 0)]?.id ?? null;
        break;
      case "Insert":
        editando = null;
        break;
      case "Enter":
        if (actual) editando = actual;
        break;
      case "Delete":
        if (actual) {
          errorBorrado = null;
          aBorrar = actual;
        }
        break;
      default:
        return;
    }
    e.preventDefault();
  }

  function teclaPestanas(e: KeyboardEvent) {
    const i = PESTANAS.findIndex((p) => p.id === pestana);
    if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
      e.preventDefault();
      const siguiente = PESTANAS[(i + (e.key === "ArrowRight" ? 1 : PESTANAS.length - 1)) % PESTANAS.length].id;
      pestana = siguiente;
      tick().then(() => document.getElementById(`pestana-boton-${siguiente}`)?.focus());
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col gap-4 px-6 pt-5 pb-4">
  <header class="flex items-center gap-3">
    <h1 class="text-xl font-semibold tracking-tight">Formas de pago y listas</h1>
  </header>

  <div role="tablist" aria-label="Listas" tabindex="-1" class="flex gap-1 border-b border-borde" onkeydown={teclaPestanas} data-tutorial="listas-pestanas">
    {#each PESTANAS as p (p.id)}
      <button
        id="pestana-boton-{p.id}"
        type="button"
        role="tab"
        aria-selected={pestana === p.id}
        aria-controls="pestana-{p.id}"
        tabindex={pestana === p.id ? 0 : -1}
        onclick={() => cambiarPestana(p.id)}
        class={[
          "-mb-px border-b-2 px-3 pb-2 text-[13px] font-medium",
          pestana === p.id ? "border-acento text-texto" : "border-transparent text-texto-2 hover:text-texto",
        ]}
      >
        {p.nombre}
      </button>
    {/each}
  </div>

  {#if pestana === "formas"}
    <div id="pestana-formas" role="tabpanel" aria-labelledby="pestana-boton-formas" class="flex min-h-0 flex-1 flex-col gap-3">
      <div class="flex items-center gap-2">
        <p class="text-[13px] text-texto-2">Se proponen en los documentos y generan sus plazos de cobro o pago.</p>
        <div class="ml-auto flex gap-2">
          <button type="button" class="boton boton-secundario" disabled={!actual} onclick={() => (editando = actual)} title="Editar (Intro)" data-tutorial="listas-editar">
            <Icono nombre="editar" /> Editar
          </button>
          <button
            type="button"
            class="boton boton-secundario"
            disabled={!actual}
            onclick={() => {
              errorBorrado = null;
              aBorrar = actual;
            }}
            title="Borrar (Supr)"
            data-tutorial="listas-borrar"
          >
            <Icono nombre="borrar" /> Borrar
          </button>
          <button type="button" class="boton boton-primario" onclick={() => (editando = null)} title="Nueva forma de pago (Ins)" data-tutorial="listas-nueva">
            <Icono nombre="mas" /> Nueva forma de pago
          </button>
        </div>
      </div>
      {#if error}
        <p role="alert" class="text-[13px] text-peligro">{error}</p>
      {/if}
      <div class="min-h-0 flex-1 overflow-auto rounded-lg border border-borde bg-superficie" data-tutorial="listas-formas">
        <table
          bind:this={tabla}
          role="grid"
          aria-label="Formas de pago"
          tabindex="0"
          aria-activedescendant={seleccionada !== null ? `forma-${seleccionada}` : undefined}
          class="tabla w-full table-fixed border-separate border-spacing-0 text-[13px]"
        >
          <colgroup><col class="w-72" /><col class="w-24" /><col /></colgroup>
          <thead>
            <tr><th scope="col">Nombre</th><th scope="col" class="text-right">Plazos</th><th scope="col">Vencimientos</th></tr>
          </thead>
          <tbody>
            {#each formas as forma (forma.id)}
              <tr
                id="forma-{forma.id}"
                aria-selected={forma.id === seleccionada}
                onclick={() => (seleccionada = forma.id)}
                ondblclick={() => (editando = forma)}
              >
                <td class="font-medium">{forma.nombre}</td>
                <td class="text-right tabular-nums">{forma.vencimientos.length}</td>
                <td class="text-texto-2">{describir(forma.vencimientos)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  {:else if pestana === "familias"}
    <div id="pestana-familias" role="tabpanel" aria-labelledby="pestana-boton-familias" tabindex="-1" class="flex min-h-0 flex-1 flex-col">
      <EditorLista lista="familias" titulo="Familias" ayuda="Familias de artículos: se eligen en la ficha y sirven para filtrar listados y operaciones en bloque." onaviso={avisar} />
    </div>
  {:else}
    <div id="pestana-rutas" role="tabpanel" aria-labelledby="pestana-boton-rutas" tabindex="-1" class="flex min-h-0 flex-1 flex-col">
      <EditorLista lista="rutas" titulo="Rutas" ayuda="Rutas comerciales: se asignan a clientes y agentes y permiten asignar agentes por rutas." onaviso={avisar} />
    </div>
  {/if}
</div>

<BarraAtajos {atajos} />

{#if editando !== undefined}
  <DialogoFormaPago forma={editando} oncerrar={cerrarEditor} />
{/if}

{#if aBorrar}
  <Confirmacion
    titulo="¿Borrar esta forma de pago?"
    mensaje="Se borrará «{aBorrar.nombre}». Los documentos que ya la usan conservan sus plazos."
    textoConfirmar="Borrar"
    error={errorBorrado}
    onconfirmar={borrar}
    oncancelar={async () => {
      aBorrar = null;
      await tick();
      tabla?.focus();
    }}
  />
{/if}

{#if aviso}
  <div
    role="status"
    transition:fly={{ y: 8, duration: 150 }}
    class="fixed right-6 bottom-12 z-20 flex items-center gap-2 rounded-md border border-borde bg-superficie px-3 py-2 text-[13px] shadow-panel"
  >
    <Icono nombre="hecho" clase="text-acento" />
    {aviso}
  </div>
{/if}

<style>
  .tabla th {
    position: sticky;
    top: 0;
    height: 2.25rem;
    padding: 0 0.75rem;
    background: var(--superficie);
    border-bottom: 1px solid var(--borde);
    color: var(--texto-secundario);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-align: left;
    text-transform: uppercase;
  }
  .tabla td {
    height: 2.125rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 70%, transparent);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tabla tbody tr[aria-selected="true"] td {
    background: var(--acento-suave);
  }
  .tabla:focus tbody tr[aria-selected="true"] td:first-child {
    box-shadow: inset 3px 0 0 var(--acento);
  }
  .tabla:focus {
    outline: none;
  }
</style>
