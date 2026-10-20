<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { formatear } from "../decimal";
  import { mensajeError } from "../errores";
  import { ariaCampo, enfocarPrimerError, repartirErrores } from "../formulario";
  import { datosArticuloVacios, type Articulo, type CampoArticulo, type DatosArticulo, type Proveedor } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoDecimal from "../componentes/CampoDecimal.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import PanelEditor from "../componentes/PanelEditor.svelte";
  import Selector from "../componentes/Selector.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import type { ConfiguracionVariantes } from "../tipos";
  import PestanaLotes from "./PestanaLotes.svelte";
  import PestanaVariantes from "./PestanaVariantes.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEditorArticulo } from "./tutorial";

  /** `id` nulo = alta de un artículo nuevo. */
  let {
    id,
    onguardado,
    oncerrar,
  }: { id: number | null; onguardado: (articulo: Articulo) => void; oncerrar: () => void } = $props();

  usarTutorial(tutorialEditorArticulo);

  let datos = $state<DatosArticulo>(datosArticuloVacios());
  let existencias = $state<string | null>(null);
  let tiposIva = $state<string[]>([]);
  let familias = $state<string[]>([]);
  let proveedores = $state<Proveedor[]>([]);
  let errores = $state<Partial<Record<CampoArticulo, string>>>({});
  let errorGeneral = $state<string | null>(null);
  let cargando = $state(true);
  let guardando = $state(false);
  let formulario = $state<HTMLFormElement>();
  // Pestañas de tallas y colores y de lotes (solo si la empresa los usa y el artículo ya existe).
  let configVariantes = $state<ConfiguracionVariantes | null>(null);
  let pestana = $state<"ficha" | "variantes" | "lotes">("ficha");
  let pestanaVariantes = $state<ReturnType<typeof PestanaVariantes>>();
  let conVariantes = $state(false);
  const pestanas = $derived([
    { valor: "ficha" as const, etiqueta: "Ficha" },
    ...(configVariantes && (configVariantes.usar_tallas || configVariantes.usar_colores)
      ? [{ valor: "variantes" as const, etiqueta: "Tallas y colores" }]
      : []),
    ...(configVariantes?.usar_trazabilidad ? [{ valor: "lotes" as const, etiqueta: "Lotes" }] : []),
  ]);

  const opcionesIva = $derived(tiposIva.map((t) => ({ valor: t, etiqueta: `${formatear(t)} %` })));
  const opcionesFamilia = $derived([
    { valor: "", etiqueta: "(sin familia)" },
    ...[...new Set([...familias, datos.familia].filter(Boolean))].map((f) => ({ valor: f, etiqueta: f })),
  ]);
  const opcionesProveedor = $derived([
    { valor: null as number | null, etiqueta: "(ninguno)" },
    ...proveedores.map((p) => ({ valor: p.id as number | null, etiqueta: `${p.codigo} · ${p.nombre}` })),
  ]);

  onMount(async () => {
    try {
      const [empresa, listaFamilias, listaProveedores] = await Promise.all([
        api.empresa.actual(),
        api.listas.obtener("familias"),
        api.proveedores.listar(""),
      ]);
      tiposIva = empresa?.tipos_iva ?? ["21"];
      configVariantes = await api.variantes.configuracion().catch(() => null);
      familias = listaFamilias;
      proveedores = listaProveedores;
      if (id === null) {
        datos = datosArticuloVacios(tiposIva[0]);
      } else {
        const { id: _, existencias: actuales, ...guardados } = await api.articulos.obtener(id);
        datos = guardados;
        existencias = actuales;
        // El IVA guardado se muestra con el mismo texto que el tipo de la empresa ("21" y "21.0").
        datos.iva = tiposIva.find((t) => Number(t) === Number(guardados.iva)) ?? guardados.iva;
        if (!tiposIva.includes(datos.iva)) tiposIva = [...tiposIva, datos.iva];
      }
    } catch (e) {
      errorGeneral = mensajeError(e);
    } finally {
      cargando = false;
    }
    await tick();
    document.getElementById(id === null ? "articulo-codigo" : "articulo-descripcion")?.focus();
  });

  function esCampo(campo: string): campo is CampoArticulo {
    return campo in datos;
  }

  function limpiar(campo: CampoArticulo) {
    if (errores[campo]) delete errores[campo];
  }

  const aria = (campo: CampoArticulo, conAyuda = false) => ariaCampo("articulo", campo, errores[campo], conAyuda);

  /** Las tarifas con margen siguen a la compra; si se escribe el precio de una, se ajusta su margen. */
  async function recalcular(tarifaEditada: number | null) {
    limpiar("tarifas");
    limpiar("precio_compra");
    try {
      const recalculados = await api.articulos.recalcular($state.snapshot(datos), tarifaEditada);
      datos.tarifas = recalculados.tarifas;
    } catch (e) {
      errorGeneral = mensajeError(e);
    }
  }

  async function guardar() {
    if (guardando || cargando) return;
    guardando = true;
    errores = {};
    errorGeneral = null;
    try {
      const enviados = $state.snapshot(datos);
      const guardado = id === null ? await api.articulos.crear(enviados) : await api.articulos.actualizar(id, enviados);
      if (pestanaVariantes?.cambiada()) {
        // Las combinaciones fijan las existencias iniciales y mínimas del artículo.
        await pestanaVariantes.guardar();
        onguardado(await api.articulos.obtener(guardado.id));
      } else {
        onguardado(guardado);
      }
    } catch (e) {
      const { campos, general } = repartirErrores(e, esCampo);
      errores = campos;
      errorGeneral = general;
      await enfocarPrimerError(formulario);
    } finally {
      guardando = false;
    }
  }
</script>

<PanelEditor
  titulo={id === null ? "Nuevo artículo" : "Editar artículo"}
  subtitulo={id !== null ? datos.codigo : undefined}
  ancho={660}
  {errorGeneral}
  {cargando}
  {guardando}
  bind:formulario
  onguardar={guardar}
  {oncerrar}
>
  {#if id !== null && pestanas.length > 1}
    <div class="mb-4" data-tutorial="articulo-pestanas">
      <Segmentado etiqueta="Pestaña del artículo" opciones={pestanas} bind:valor={pestana} />
    </div>
  {/if}
  {#if id !== null && configVariantes}
    <div hidden={pestana !== "variantes"}>
      {#if configVariantes.usar_tallas || configVariantes.usar_colores}
        <PestanaVariantes bind:this={pestanaVariantes} articuloId={id} config={configVariantes} bind:activas={conVariantes} />
      {/if}
    </div>
    {#if pestana === "lotes"}
      <PestanaLotes articuloId={id} onexistencias={async () => (existencias = (await api.articulos.obtener(id)).existencias)} />
    {/if}
  {/if}
  <div hidden={pestana !== "ficha"}>
  <fieldset class="seccion">
    <legend>Identificación</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="articulo-codigo" etiqueta="Código" error={errores.codigo} clase="col-span-2">
        <input id="articulo-codigo" class="entrada tabular-nums" maxlength="20" autocomplete="off" spellcheck="false" bind:value={datos.codigo} oninput={() => limpiar("codigo")} {...aria("codigo")} />
      </Campo>
      <Campo id="articulo-descripcion" etiqueta="Descripción" error={errores.descripcion} clase="col-span-4">
        <input id="articulo-descripcion" class="entrada" maxlength="100" autocomplete="off" bind:value={datos.descripcion} oninput={() => limpiar("descripcion")} {...aria("descripcion")} />
      </Campo>
      <Campo id="articulo-familia" etiqueta="Familia" error={errores.familia} clase="col-span-3">
        <Selector id="articulo-familia" opciones={opcionesFamilia} bind:valor={datos.familia} invalido={Boolean(errores.familia)} oncambio={() => limpiar("familia")} />
      </Campo>
      <Campo id="articulo-codigo_barras" etiqueta="Código de barras" error={errores.codigo_barras} ayuda="EAN-13: se comprueba el dígito de control." clase="col-span-3">
        <input id="articulo-codigo_barras" class="entrada tabular-nums" autocomplete="off" spellcheck="false" bind:value={datos.codigo_barras} oninput={() => limpiar("codigo_barras")} {...aria("codigo_barras", true)} />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Proveedor</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="articulo-proveedor_id" etiqueta="Proveedor habitual" error={errores.proveedor_id} clase="col-span-4">
        <Selector id="articulo-proveedor_id" opciones={opcionesProveedor} bind:valor={datos.proveedor_id} invalido={Boolean(errores.proveedor_id)} oncambio={() => limpiar("proveedor_id")} />
      </Campo>
      <Campo id="articulo-referencia_proveedor" etiqueta="Referencia del proveedor" error={errores.referencia_proveedor} clase="col-span-2">
        <input id="articulo-referencia_proveedor" class="entrada" autocomplete="off" spellcheck="false" bind:value={datos.referencia_proveedor} oninput={() => limpiar("referencia_proveedor")} {...aria("referencia_proveedor")} />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Precios</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="articulo-precio_compra" etiqueta="Precio de compra" error={errores.precio_compra} ayuda="Sus decimales fijan los de los precios con margen." clase="col-span-2">
        <CampoDecimal
          id="articulo-precio_compra"
          bind:valor={datos.precio_compra}
          decimales={2}
          sufijo="€"
          invalido={Boolean(errores.precio_compra)}
          describedby={aria("precio_compra", true)["aria-describedby"]}
          oncambio={() => recalcular(null)}
        />
      </Campo>
      <Campo id="articulo-iva" etiqueta="IVA" error={errores.iva} clase="col-span-2">
        <Selector id="articulo-iva" opciones={opcionesIva} bind:valor={datos.iva} invalido={Boolean(errores.iva)} oncambio={() => limpiar("iva")} />
      </Campo>
      <div class="col-span-2 pt-6">
        <Casilla id="articulo-iva_incluido" etiqueta="Precios con IVA incluido" bind:checked={datos.iva_incluido} />
      </div>
    </div>

    <table class="tarifas mt-4 w-full text-[13px]" aria-describedby="articulo-tarifas-mensaje" data-tutorial="articulo-tarifas">
      <thead>
        <tr>
          <th scope="col" class="w-24"></th>
          <th scope="col">Margen sobre compra</th>
          <th scope="col">Precio de venta</th>
        </tr>
      </thead>
      <tbody>
        {#each datos.tarifas as tarifa, i (i)}
          <tr>
            <th scope="row" class="text-left font-medium">Tarifa {i + 1}</th>
            <td>
              <CampoDecimal
                id="articulo-margen-{i}"
                etiquetaAccesible="Margen de la tarifa {i + 1}"
                bind:valor={() => tarifa.margen ?? "", (v) => (datos.tarifas[i].margen = v === "" ? null : v)}
                opcional
                decimales={2}
                sufijo="%"
                invalido={Boolean(errores.tarifas)}
                oncambio={() => recalcular(null)}
              />
            </td>
            <td>
              <CampoDecimal
                id="articulo-precio-{i}"
                etiquetaAccesible="Precio de la tarifa {i + 1}"
                bind:valor={datos.tarifas[i].precio}
                decimales={2}
                sufijo="€"
                invalido={Boolean(errores.tarifas)}
                oncambio={() => recalcular(i)}
              />
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p id="articulo-tarifas-mensaje" class={["mt-1.5 text-[12px] leading-4", errores.tarifas ? "text-peligro" : "text-texto-2"]}>
      {errores.tarifas ?? "Con margen, el precio se calcula y sigue a la compra; sin margen, el precio es fijo."}
    </p>
  </fieldset>

  <fieldset class="seccion">
    <legend>Descuento y comisión</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="articulo-descuento" etiqueta="Descuento" error={errores.descuento} clase="col-span-2">
        <CampoDecimal id="articulo-descuento" bind:valor={datos.descuento} sufijo="%" invalido={Boolean(errores.descuento)} oncambio={() => limpiar("descuento")} />
      </Campo>
      <Campo id="articulo-comision" etiqueta="Comisión" error={errores.comision} clase="col-span-2">
        <CampoDecimal id="articulo-comision" bind:valor={datos.comision} sufijo="%" invalido={Boolean(errores.comision)} oncambio={() => limpiar("comision")} />
      </Campo>
      <div class="col-span-2 pt-6">
        <Casilla id="articulo-sin_descuento" etiqueta="Siempre sin descuento" descripcion="No se le aplica el del cliente." bind:checked={datos.sin_descuento} />
      </div>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Existencias</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="articulo-existencias_iniciales" etiqueta="Iniciales" error={errores.existencias_iniciales} clase="col-span-2">
        <CampoDecimal id="articulo-existencias_iniciales" bind:valor={datos.existencias_iniciales} soloLectura={conVariantes} oncambio={() => limpiar("existencias_iniciales")} />
      </Campo>
      <Campo id="articulo-existencias_minimas" etiqueta="Mínimas" error={errores.existencias_minimas} clase="col-span-2">
        <CampoDecimal id="articulo-existencias_minimas" bind:valor={datos.existencias_minimas} soloLectura={conVariantes} invalido={Boolean(errores.existencias_minimas)} oncambio={() => limpiar("existencias_minimas")} />
      </Campo>
      <Campo id="articulo-existencias" etiqueta="Actuales" ayuda="Iniciales más entradas menos salidas de los documentos." clase="col-span-2">
        <CampoDecimal id="articulo-existencias" valor={existencias ?? datos.existencias_iniciales} soloLectura describedby="articulo-existencias-mensaje" />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Notas</legend>
    <Campo id="articulo-notas" etiqueta="Observaciones internas" error={errores.notas}>
      <textarea id="articulo-notas" class="entrada" rows="3" bind:value={datos.notas} {...aria("notas")}></textarea>
    </Campo>
  </fieldset>
  </div>
</PanelEditor>

<style>
  .tarifas th {
    padding: 0 0.5rem 0.375rem 0;
    font-size: 12px;
    font-weight: 500;
    color: var(--texto-secundario);
    text-align: left;
  }
  .tarifas tbody th {
    color: var(--texto);
    font-size: 13px;
  }
  .tarifas td {
    padding: 0 0.75rem 0.5rem 0;
  }
</style>
