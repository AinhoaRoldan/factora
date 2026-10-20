<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { ariaCampo, enfocarPrimerError, repartirErrores } from "../formulario";
  import { datosProveedorVacios, type CampoProveedor, type DatosProveedor, type Proveedor } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoDecimal from "../componentes/CampoDecimal.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import PanelEditor from "../componentes/PanelEditor.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEditorProveedor } from "./tutorial";

  /** `id` nulo = alta de un proveedor nuevo. */
  let {
    id,
    onguardado,
    oncerrar,
  }: { id: number | null; onguardado: (proveedor: Proveedor) => void; oncerrar: () => void } = $props();

  usarTutorial(tutorialEditorProveedor);

  let datos = $state<DatosProveedor>(datosProveedorVacios());
  let epigrafes = $state<string[]>([]);
  let errores = $state<Partial<Record<CampoProveedor, string>>>({});
  let errorGeneral = $state<string | null>(null);
  let cargando = $state(true);
  let guardando = $state(false);
  let formulario = $state<HTMLFormElement>();

  const opcionesEpigrafe = $derived([
    { valor: null as number | null, etiqueta: "(ninguno)" },
    ...epigrafes.map((e, i) => ({ valor: i as number | null, etiqueta: `${i + 1}. ${e}` })),
  ]);

  onMount(async () => {
    try {
      epigrafes = (await api.empresa.actual())?.epigrafes_gasto ?? [];
      if (id === null) {
        const codigo = await api.proveedores.siguienteCodigo();
        if (!datos.codigo) datos.codigo = codigo;
      } else {
        const { id: _, ...guardados } = await api.proveedores.obtener(id);
        datos = guardados;
      }
    } catch (e) {
      errorGeneral = mensajeError(e);
    } finally {
      cargando = false;
    }
    await tick();
    document.getElementById("proveedor-nombre")?.focus();
  });

  function esCampo(campo: string): campo is CampoProveedor {
    return campo in datos;
  }

  function limpiar(campo: CampoProveedor) {
    if (errores[campo]) delete errores[campo];
  }

  const aria = (campo: CampoProveedor, conAyuda = false) => ariaCampo("proveedor", campo, errores[campo], conAyuda);

  async function guardar() {
    if (guardando || cargando) return;
    guardando = true;
    errores = {};
    errorGeneral = null;
    try {
      const enviados = $state.snapshot(datos);
      onguardado(id === null ? await api.proveedores.crear(enviados) : await api.proveedores.actualizar(id, enviados));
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

{#snippet texto(campo: CampoProveedor, etiqueta: string, clase: string, extra: Record<string, unknown> = {}, ayuda?: string)}
  <Campo id="proveedor-{campo}" {etiqueta} error={errores[campo]} {ayuda} {clase}>
    <input
      id="proveedor-{campo}"
      class="entrada"
      autocomplete="off"
      bind:value={() => String(datos[campo] ?? ""), (v) => ((datos as unknown as Record<string, string>)[campo] = v)}
      oninput={() => limpiar(campo)}
      {...aria(campo, Boolean(ayuda))}
      {...extra}
    />
  </Campo>
{/snippet}

<PanelEditor
  titulo={id === null ? "Nuevo proveedor" : "Editar proveedor"}
  subtitulo={id !== null ? datos.codigo : undefined}
  {errorGeneral}
  {cargando}
  {guardando}
  bind:formulario
  onguardar={guardar}
  {oncerrar}
>
  <fieldset class="seccion">
    <legend>Identificación</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      {@render texto("codigo", "Código", "col-span-2", { maxlength: 20 })}
      {@render texto("nombre", "Nombre", "col-span-4")}
      {@render texto("nombre_fiscal", "Nombre fiscal", "col-span-6", {}, "Razón social que figura en sus facturas; si se deja vacío se usa el nombre.")}
      {@render texto("nif", "NIF", "col-span-3", { spellcheck: "false", class: "entrada uppercase tabular-nums" })}
      {@render texto("pais", "País", "col-span-3", { maxlength: 2, class: "entrada uppercase" }, "Código ISO: ES, PT, FR…")}
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Dirección</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      {@render texto("direccion", "Dirección", "col-span-6")}
      {@render texto("codigo_postal", "Código postal", "col-span-2", { inputmode: "numeric", class: "entrada tabular-nums" })}
      {@render texto("poblacion", "Población", "col-span-4")}
      {@render texto("provincia", "Provincia", "col-span-4")}
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Contacto</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      {@render texto("contacto", "Persona de contacto", "col-span-3")}
      {@render texto("telefono", "Teléfono", "col-span-3", { type: "tel" })}
      {@render texto("email", "Correo electrónico", "col-span-3", { type: "email", spellcheck: "false" })}
      {@render texto("web", "Sitio web", "col-span-3", { spellcheck: "false" })}
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Pagos y condiciones</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      {@render texto("iban", "IBAN", "col-span-4", { spellcheck: "false", class: "entrada uppercase tabular-nums" }, "Se comprueban los dígitos de control.")}
      {@render texto("bic", "BIC", "col-span-2", { maxlength: 11, spellcheck: "false", class: "entrada uppercase" })}
      <Campo id="proveedor-epigrafe" etiqueta="Epígrafe de gasto habitual" error={errores.epigrafe} clase="col-span-4">
        <Selector id="proveedor-epigrafe" opciones={opcionesEpigrafe} bind:valor={datos.epigrafe} invalido={Boolean(errores.epigrafe)} oncambio={() => limpiar("epigrafe")} />
      </Campo>
      <Campo id="proveedor-retencion" etiqueta="Retención IRPF" error={errores.retencion} ayuda="Profesionales y alquileres." clase="col-span-2">
        <CampoDecimal
          id="proveedor-retencion"
          bind:valor={datos.retencion}
          sufijo="%"
          invalido={Boolean(errores.retencion)}
          describedby={aria("retencion", true)["aria-describedby"]}
          oncambio={() => limpiar("retencion")}
        />
      </Campo>
      <div class="col-span-6">
        <Casilla
          id="proveedor-exento_iva"
          etiqueta="Factura sin IVA"
          descripcion="Por ejemplo, compras en el extranjero."
          bind:checked={datos.exento_iva}
        />
      </div>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Notas</legend>
    <Campo id="proveedor-notas" etiqueta="Observaciones internas" error={errores.notas}>
      <textarea id="proveedor-notas" class="entrada" rows="3" bind:value={datos.notas} {...aria("notas")}></textarea>
    </Campo>
  </fieldset>
</PanelEditor>
