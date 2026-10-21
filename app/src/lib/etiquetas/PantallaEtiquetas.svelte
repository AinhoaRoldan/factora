<script lang="ts">
  import { onMount } from "svelte";
  import "../utilidades/utilidades.css";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import {
    formatoHojaPorOmision,
    type Agente,
    type FormatoHoja,
    type OrigenEtiquetas,
    type Proveedor,
    type Seleccion,
    type Simbologia,
  } from "../tipos";
  import BarraAtajos from "../componentes/BarraAtajos.svelte";
  import Campo from "../componentes/Campo.svelte";
  import CampoNumero from "../componentes/CampoNumero.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";
  import HojaEtiquetas from "./HojaEtiquetas.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEtiquetas } from "./tutorial";

  // Otros → Etiquetas de correspondencia y de artículos. Se busca, se ajustan las etiquetas de
  // cada elemento y se genera el PDF sobre la hoja de etiquetas elegida.

  type Tipo = "correspondencia" | "articulos";
  interface Fila {
    id: number;
    /** Combinación de las etiquetas por talla y color (vacías si no). */
    talla: string;
    color: string;
    codigo: string;
    texto: string;
    detalle: string;
    aviso: string | null;
    incluir: boolean;
    copias: string;
  }

  const FORMATOS: { valor: string; etiqueta: string; formato: Partial<FormatoHoja> }[] = [
    { valor: "3x8", etiqueta: "3 × 8 · 70 × 37 mm", formato: { filas: 8, columnas: 3, margen_superior: 0.5, margen_inferior: 0.5, margen_izquierdo: 0, margen_derecho: 0 } },
    { valor: "3x7", etiqueta: "3 × 7 · 70 × 42,3 mm", formato: { filas: 7, columnas: 3, margen_superior: 0.4, margen_inferior: 0.5, margen_izquierdo: 0, margen_derecho: 0 } },
    { valor: "2x7", etiqueta: "2 × 7 · 99,1 × 38,1 mm", formato: { filas: 7, columnas: 2, margen_superior: 15.1, margen_inferior: 15.1, margen_izquierdo: 4.65, margen_derecho: 4.65, separacion_horizontal: 2.5 } },
    { valor: "4x11", etiqueta: "4 × 11 · 48,5 × 25,4 mm", formato: { filas: 11, columnas: 4, margen_superior: 8.8, margen_inferior: 8.8, margen_izquierdo: 8, margen_derecho: 8 } },
    { valor: "propio", etiqueta: "Personalizado", formato: {} },
  ];
  const MEDIDAS = [
    ["margen_superior", "Margen superior"],
    ["margen_inferior", "Margen inferior"],
    ["margen_izquierdo", "Margen izquierdo"],
    ["margen_derecho", "Margen derecho"],
    ["separacion_horizontal", "Entre columnas"],
    ["separacion_vertical", "Entre filas"],
  ] as const;
  const SIMBOLOGIAS: { valor: Simbologia; etiqueta: string }[] = [
    { valor: "ean13", etiqueta: "EAN-13" },
    { valor: "code39", etiqueta: "Code39" },
    { valor: "optima", etiqueta: "Óptima" },
    { valor: "ean8", etiqueta: "EAN-8" },
  ];

  usarTutorial(tutorialEtiquetas);

  let tipo = $state<Tipo>("correspondencia");
  let origen = $state<OrigenEtiquetas>("clientes");
  let texto = $state("");
  let codigoPostal = $state("");
  let agenteId = $state<number | null>(null);
  let ruta = $state("");
  let familia = $state("");
  let proveedorId = $state<number | null>(null);
  let tarifa = $state(1);
  let conIva = $state(true);
  let simbologia = $state<Simbologia>("ean13");
  let copias = $state("1");
  // Etiquetas por talla y color: solo si la empresa usa tallas o colores.
  let usaVariantes = $state(false);
  let porVariantes = $state(false);

  let plantilla = $state("3x8");
  let hoja = $state<Record<keyof FormatoHoja, string>>(aTexto(formatoHojaPorOmision()));

  let agentes = $state<Agente[]>([]);
  let proveedores = $state<Proveedor[]>([]);
  let familias = $state<string[]>([]);
  let rutas = $state<string[]>([]);
  let filas = $state<Fila[]>([]);
  let buscando = $state(false);
  let ocupado = $state(false);
  let resultado = $state<{ ok: boolean; texto: string } | null>(null);

  const formato = $derived(aFormato(hoja));
  const incluidas = $derived(filas.filter((f) => f.incluir));
  const totalEtiquetas = $derived(incluidas.reduce((n, f) => n + Math.max(1, Number(f.copias) || 0), 0));

  const opcionesAgente = $derived([{ valor: null as number | null, etiqueta: "(todos)" }, ...agentes.map((a) => ({ valor: a.id as number | null, etiqueta: a.nombre }))]);
  const opcionesProveedor = $derived([{ valor: null as number | null, etiqueta: "(todos)" }, ...proveedores.map((p) => ({ valor: p.id as number | null, etiqueta: p.nombre }))]);
  const opcionesFamilia = $derived([{ valor: "", etiqueta: "(todas)" }, ...familias.map((f) => ({ valor: f, etiqueta: f }))]);
  const opcionesRuta = $derived([{ valor: "", etiqueta: "(todas)" }, ...rutas.map((r) => ({ valor: r, etiqueta: r }))]);

  function aTexto(f: FormatoHoja): Record<keyof FormatoHoja, string> {
    return Object.fromEntries(Object.entries(f).map(([k, v]) => [k, String(v)])) as Record<keyof FormatoHoja, string>;
  }

  function aFormato(h: Record<keyof FormatoHoja, string>): FormatoHoja {
    return Object.fromEntries(Object.entries(h).map(([k, v]) => [k, Number(v) || 0])) as unknown as FormatoHoja;
  }

  function elegirPlantilla(valor: string) {
    const elegido = FORMATOS.find((f) => f.valor === valor);
    if (!elegido || valor === "propio") return;
    hoja = aTexto({ ...formatoHojaPorOmision(), separacion_horizontal: 0, separacion_vertical: 0, ...elegido.formato, primera: Number(hoja.primera) || 1 });
  }

  onMount(async () => {
    try {
      [agentes, proveedores, familias, rutas] = await Promise.all([
        api.agentes.listar(""),
        api.proveedores.listar(""),
        api.listas.obtener("familias"),
        api.listas.obtener("rutas"),
      ]);
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
    api.variantes
      .configuracion()
      .then((c) => (usaVariantes = c.usar_tallas || c.usar_colores))
      .catch(() => {});
    await buscar();
  });

  function solicitudCorrespondencia(seleccion: { id: number; copias: number }[]) {
    return {
      origen,
      seleccion,
      texto,
      codigo_postal: codigoPostal,
      agente_id: origen === "clientes" ? agenteId : null,
      ruta: origen === "clientes" && ruta ? ruta : null,
      copias: Number(copias) || 1,
      formato,
    };
  }

  function solicitudArticulos(seleccion: Seleccion[]) {
    return {
      seleccion,
      texto,
      familia: familia || null,
      proveedor_id: proveedorId,
      copias: Number(copias) || 1,
      tarifa,
      con_iva: conIva,
      simbologia,
      por_variantes: usaVariantes && porVariantes,
      formato,
    };
  }

  async function buscar() {
    buscando = true;
    resultado = null;
    try {
      if (tipo === "correspondencia") {
        const lista = await api.etiquetas.correspondencia(solicitudCorrespondencia([]));
        filas = lista.map((e) => ({ id: e.id, talla: "", color: "", codigo: e.codigo, texto: e.lineas[0] ?? "", detalle: e.lineas.slice(1).join(" · "), aviso: null, incluir: true, copias: String(e.copias) }));
      } else {
        const lista = await api.etiquetas.articulos(solicitudArticulos([]));
        filas = lista.map((e) => ({
          id: e.articulo_id,
          talla: e.talla ?? "",
          color: e.color ?? "",
          codigo: e.codigo,
          texto: e.descripcion,
          detalle: [variante(e.talla ?? "", e.color ?? ""), e.precio, e.codigo_barras ?? ""].filter(Boolean).join(" · "),
          aviso: e.aviso,
          incluir: true,
          copias: String(e.copias),
        }));
      }
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
      filas = [];
    } finally {
      buscando = false;
    }
  }

  async function generar() {
    if (ocupado) return;
    if (incluidas.length === 0) {
      resultado = { ok: false, texto: "Marca al menos una etiqueta." };
      return;
    }
    ocupado = true;
    const seleccion = incluidas.map((f) => ({ id: f.id, copias: Math.max(1, Number(f.copias) || 0), talla: f.talla, color: f.color }));
    try {
      if (tipo === "correspondencia") await api.etiquetas.imprimirCorrespondencia(solicitudCorrespondencia(seleccion), true);
      else await api.etiquetas.imprimirArticulos(solicitudArticulos(seleccion), true);
      resultado = { ok: true, texto: `Abierto el PDF con ${totalEtiquetas} etiquetas.` };
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    } finally {
      ocupado = false;
    }
  }

  /** «Talla 40 · Granate». */
  function variante(talla: string, color: string): string {
    return [talla && `Talla ${talla}`, color].filter(Boolean).join(" · ");
  }

  function cambiarTipo() {
    filas = [];
    texto = "";
    buscar();
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if (e.key === "F5") {
      e.preventDefault();
      buscar();
    } else if (e.ctrlKey && e.key.toLowerCase() === "p") {
      e.preventDefault();
      generar();
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex min-h-0 flex-1 flex-col">
  <header class="flex items-end gap-4 px-6 pt-5">
    <div>
      <h1 class="text-xl font-semibold tracking-tight">Etiquetas</h1>
      <p class="mt-0.5 text-[13px] text-texto-2">Direcciones de clientes y proveedores, o precio y código de barras de artículos, sobre hojas A4 de etiquetas.</p>
    </div>
    <div class="ml-auto" data-tutorial="etiquetas-tipo">
      <Segmentado etiqueta="Tipo de etiqueta" opciones={[{ valor: "correspondencia" as Tipo, etiqueta: "Correspondencia" }, { valor: "articulos" as Tipo, etiqueta: "Artículos" }]} bind:valor={tipo} oncambio={cambiarTipo} />
    </div>
  </header>

  <div class="min-h-0 flex-1 overflow-y-auto px-6 py-4">
    <div class="grid grid-cols-12 gap-4">
      <div class="col-span-8 flex min-w-0 flex-col gap-4">
        <section class="u-tarjeta">
          <form class="grid grid-cols-12 items-end gap-3" onsubmit={(e) => { e.preventDefault(); buscar(); }}>
            {#if tipo === "correspondencia"}
              <div class="col-span-12" data-tutorial="etiquetas-fichero">
                <Segmentado etiqueta="Fichero" opciones={[{ valor: "clientes" as OrigenEtiquetas, etiqueta: "Clientes" }, { valor: "proveedores" as OrigenEtiquetas, etiqueta: "Proveedores" }]} bind:valor={origen} oncambio={() => buscar()} />
              </div>
              <Campo id="etq-texto" etiqueta="Código, nombre o NIF" clase="col-span-4">
                <input id="etq-texto" class="entrada" autocomplete="off" spellcheck="false" bind:value={texto} />
              </Campo>
              <Campo id="etq-cp" etiqueta="C. P. (inicio)" clase="col-span-2">
                <input id="etq-cp" class="entrada tabular-nums" maxlength="5" inputmode="numeric" autocomplete="off" bind:value={codigoPostal} />
              </Campo>
              {#if origen === "clientes"}
                <Campo id="etq-agente" etiqueta="Agente" clase="col-span-3">
                  <Selector id="etq-agente" opciones={opcionesAgente} bind:valor={agenteId} />
                </Campo>
                <Campo id="etq-ruta" etiqueta="Ruta" clase="col-span-3">
                  <Selector id="etq-ruta" opciones={opcionesRuta} bind:valor={ruta} />
                </Campo>
              {/if}
            {:else}
              <Campo id="etq-texto" etiqueta="Código o descripción" clase="col-span-4">
                <input id="etq-texto" class="entrada" autocomplete="off" spellcheck="false" bind:value={texto} />
              </Campo>
              <Campo id="etq-familia" etiqueta="Familia" clase="col-span-4">
                <Selector id="etq-familia" opciones={opcionesFamilia} bind:valor={familia} />
              </Campo>
              <Campo id="etq-proveedor" etiqueta="Proveedor" clase="col-span-4">
                <Selector id="etq-proveedor" opciones={opcionesProveedor} bind:valor={proveedorId} />
              </Campo>
              <Campo id="etq-tarifa" etiqueta="Precio de la tarifa" clase="col-span-3">
                <Selector id="etq-tarifa" opciones={[1, 2, 3].map((n) => ({ valor: n, etiqueta: `Tarifa ${n}` }))} bind:valor={tarifa} oncambio={() => buscar()} />
              </Campo>
              <Campo id="etq-simbologia" etiqueta="Código de barras" clase="col-span-3">
                <Selector id="etq-simbologia" opciones={SIMBOLOGIAS} bind:valor={simbologia} oncambio={() => buscar()} />
              </Campo>
              <div class="col-span-3 pb-1.5">
                <Casilla id="etq-iva" etiqueta="Precio con IVA" bind:checked={conIva} oncambio={() => buscar()} />
              </div>
              {#if usaVariantes}
                <div class="col-span-3 pb-1.5">
                  <Casilla id="etq-variantes" etiqueta="Una por talla y color" bind:checked={porVariantes} oncambio={() => buscar()} />
                </div>
              {/if}
            {/if}
            <Campo id="etq-copias" etiqueta="Etiquetas de cada uno" clase={tipo === "articulos" && !usaVariantes ? "col-span-3" : "col-span-3 col-start-1"}>
              <CampoNumero id="etq-copias" decimales={0} bind:valor={copias} />
            </Campo>
            <div class="col-span-3 col-end-13 flex justify-end">
              <button type="submit" class="boton boton-primario" disabled={buscando} data-tutorial="etiquetas-buscar"><Icono nombre="buscar" /> Buscar <kbd>F5</kbd></button>
            </div>
          </form>
        </section>

        {#if resultado}
          <p role="status" class={["u-resultado", resultado.ok ? "u-ok" : "u-error"]}>
            <Icono nombre={resultado.ok ? "hecho" : "alerta"} clase={["mt-px", resultado.ok && "text-estado-cobrada"].filter(Boolean).join(" ")} />
            <span class="seleccionable min-w-0">{resultado.texto}</span>
          </p>
        {/if}

        <section class="u-tarjeta p-0!" data-tutorial="etiquetas-lista">
          <header class="flex items-center gap-2 px-4 py-2.5">
            <h2 class="u-titulo">{tipo === "correspondencia" ? "Destinatarios" : "Artículos"}</h2>
            <span class="text-[12px] text-texto-2 tabular-nums">{incluidas.length} de {filas.length} · {totalEtiquetas} etiquetas</span>
            <div class="ml-auto flex gap-1.5" data-tutorial="etiquetas-marcar">
              <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" onclick={() => filas.forEach((f) => (f.incluir = true))}>Todos</button>
              <button type="button" class="boton boton-secundario h-7 px-2 text-[12px]" onclick={() => filas.forEach((f) => (f.incluir = false))}>Ninguno</button>
            </div>
          </header>
          <div class="max-h-[26rem] overflow-y-auto border-t border-borde">
            <table class="u-listado" aria-label="Etiquetas">
              <colgroup><col class="w-10" /><col class="w-28" /><col class="w-56" /><col /><col class="w-28" /></colgroup>
              <thead>
                <tr><th></th><th>Código</th><th>{tipo === "correspondencia" ? "Nombre" : "Descripción"}</th><th>{tipo === "correspondencia" ? "Dirección" : "Precio y código"}</th><th class="text-right!">Etiquetas</th></tr>
              </thead>
              <tbody>
                {#each filas as f, i (`${f.id}|${f.talla}|${f.color}`)}
                  <tr>
                    <td><input type="checkbox" class="casilla" aria-label="Incluir {f.texto} {variante(f.talla, f.color)}" bind:checked={filas[i].incluir} /></td>
                    <td class="tabular-nums">{f.codigo}</td>
                    <td title={f.texto}>{f.texto}</td>
                    <td class="text-texto-2" title={f.aviso ?? f.detalle}>
                      {#if f.aviso}<span class="inline-flex items-center gap-1 text-peligro"><Icono nombre="alerta" tamano={13} /> Sin barras ·</span>{/if}
                      {f.detalle}
                    </td>
                    <td class="py-0.5!"><CampoNumero etiqueta="Etiquetas de {f.texto}" decimales={0} clase="h-7" bind:valor={filas[i].copias} /></td>
                  </tr>
                {/each}
              </tbody>
            </table>
            {#if filas.length === 0}
              <p class="px-4 py-8 text-center text-[13px] text-texto-2">{buscando ? "Buscando…" : "No hay nada que etiquetar con estos criterios."}</p>
            {/if}
          </div>
        </section>
      </div>

      <aside class="col-span-4 flex flex-col gap-4">
        <section class="u-tarjeta flex flex-col gap-3">
          <h2 class="u-titulo">Hoja de etiquetas</h2>
          <Campo id="etq-plantilla" etiqueta="Formato">
            <Selector id="etq-plantilla" opciones={FORMATOS} bind:valor={plantilla} oncambio={elegirPlantilla} />
          </Campo>
          <div class="grid grid-cols-3 gap-2">
            <Campo id="etq-filas" etiqueta="Filas">
              <CampoNumero id="etq-filas" decimales={0} bind:valor={hoja.filas} oncambio={() => (plantilla = "propio")} />
            </Campo>
            <Campo id="etq-columnas" etiqueta="Columnas">
              <CampoNumero id="etq-columnas" decimales={0} bind:valor={hoja.columnas} oncambio={() => (plantilla = "propio")} />
            </Campo>
            <Campo id="etq-primera" etiqueta="Empezar en">
              <CampoNumero id="etq-primera" decimales={0} bind:valor={hoja.primera} />
            </Campo>
          </div>
          <div class="grid grid-cols-2 gap-2">
            {#each MEDIDAS as [campo, etiqueta] (campo)}
              <Campo id="etq-{campo}" etiqueta={etiqueta}>
                <CampoNumero id="etq-{campo}" sufijo="mm" bind:valor={hoja[campo]} oncambio={() => (plantilla = "propio")} />
              </Campo>
            {/each}
          </div>
          <div data-tutorial="etiquetas-vista"><HojaEtiquetas {formato} usadas={totalEtiquetas} /></div>
        </section>
        <button type="button" class="boton boton-primario h-10 justify-center" data-tutorial="etiquetas-generar" disabled={ocupado || incluidas.length === 0} onclick={generar}>
          <Icono nombre="etiquetas" /> {ocupado ? "Generando…" : "Generar PDF"} <kbd>Ctrl+P</kbd>
        </button>
      </aside>
    </div>
  </div>
</div>

<BarraAtajos
  atajos={[
    { teclas: ["F5"], accion: "Buscar" },
    { teclas: ["Ctrl+P"], accion: "Generar PDF" },
    { teclas: ["F9"], accion: "Calculadora" },
  ]}
/>
