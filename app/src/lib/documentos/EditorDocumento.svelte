<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { fade, fly } from "svelte/transition";
  import * as api from "../api";
  import { atraparFoco, enfocables } from "../acciones";
  import { capitalizar, errorDe, mensajeError } from "../errores";
  import { esCero, formatearFecha, formatearImporte, formatearNumero, formatearPorcentaje, hoyIso } from "../numeros";
  import { sesion } from "../sesion.svelte";
  import {
    datosDocumentoVacios,
    lineaVacia,
    type Acciones,
    type Agente,
    type Cliente,
    type Configuracion,
    type DatosDocumento,
    type Documento,
    type FormaPago,
    type Linea,
    type PropuestaTercero,
    type Proveedor,
    type ResumenDocumento,
    type TipoDocumento,
    type Totales,
  } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoFecha from "../componentes/CampoFechaCalendario.svelte";
  import CampoNumero from "../componentes/CampoNumero.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import ChipEstado from "../componentes/ChipEstado.svelte";
  import SalidaDocumento from "../salida/SalidaDocumento.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Dialogo from "../componentes/DialogoAccion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import BuscadorCliente from "./BuscadorCliente.svelte";
  import DialogoAnular from "./DialogoAnular.svelte";
  import DialogoRectificar from "./DialogoRectificar.svelte";
  import RejillaLineas, { type ColumnasVariantes } from "./RejillaLineas.svelte";
  import { TIPOS, numeroVisible, textoSituacion } from "./configuracion";
  import { avisosExistencias, datosDeArticulo } from "./lineaArticulo";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEditorDocumento } from "./tutorial";

  // Editor de un documento (presupuesto, albarán, factura, tique, gasto o pedido) en un panel
  // amplio con dos pestañas como en FactuCont: Datos generales y Datos comerciales (Ctrl+Tab).
  // Los totales se calculan en el backend mientras se escribe. Un documento que ya no se puede
  // modificar se abre en solo lectura con el motivo y las operaciones que sí admite.

  let {
    tipo,
    id,
    serie = "",
    resumen,
    onguardado,
    oncerrar,
  }: {
    tipo: TipoDocumento;
    /** `null` = alta. */
    id: number | null;
    /** Serie del documento nuevo. */
    serie?: string;
    /** Fila de la lista, para mostrar su situación. */
    resumen?: ResumenDocumento;
    onguardado: (doc: Documento, aviso: string) => void;
    /** `cambios` = se ha modificado algo (plazos cobrados…) aunque no se haya guardado. */
    oncerrar: (cambios: boolean) => void;
  } = $props();

  const config = $derived(TIPOS[tipo]);
  const empresa = $derived(sesion.empresa);

  // El editor se monta para un tipo concreto y no lo cambia mientras está abierto.
  usarTutorial(untrack(() => tutorialEditorDocumento(tipo)));

  let datos = $state<DatosDocumento>(datosDocumentoVacios("factura", hoyIso()));
  let documento = $state<Documento | null>(null);
  let acciones = $state<Acciones | null>(null);
  let totales = $state<Totales | null>(null);
  let propuesto = $state<number | null>(null);
  let pestana = $state<"generales" | "comerciales">("generales");
  let errores = $state<Record<string, string>>({});
  let errorGeneral = $state<string | null>(null);
  let cargando = $state(true);
  let guardando = $state(false);
  let cambiosExternos = $state(false);
  let relaciones = $state<{ etiqueta: string; texto: string }[]>([]);
  let propuestaPendiente = $state<PropuestaTercero | null>(null);
  let dialogo = $state<"rectificar" | "anular" | "borrar" | null>(null);
  let conversion = $state<TipoDocumento | null>(null);
  let errorBorrado = $state<string | null>(null);
  let panel: HTMLDivElement;
  let salidaAbierta = $state(false);
  // Columnas de talla, color y lote de la rejilla (si la empresa usa tallas, colores o lotes).
  let columnasVariantes = $state<ColumnasVariantes>({});
  let configuracion = $state<Configuracion | null>(null);
  let catalogoFormas = $state<FormaPago[]>([]);
  let agentes = $state<Agente[]>([]);
  // Del tercero elegido: tarifa de las líneas (0 = precio de compra) y descuento habitual del cliente.
  let tarifa = $state(1);
  let descuentoCliente = $state("0");
  // Existencias de los artículos de las líneas, para avisar al vender más de lo que hay.
  let existencias = $state(new Map<number, string>());

  /**
   * El código (o el código de barras, o un código compuesto con talla y color) enlaza la línea con
   * el artículo y trae su descripción, el precio de la tarifa del tercero, el IVA y el descuento.
   */
  async function resolverCodigo(codigo: string, actual: Linea): Promise<Partial<Linea> | null> {
    const lectura = await api.variantes.leerCodigo(codigo);
    if (!lectura) return null;
    const [propuesta, articulo] = await Promise.all([
      api.documentos.propuestaLinea(lectura.articulo_id, config.compra ? 0 : tarifa, datos.condiciones.iva_incluido),
      api.articulos.obtener(lectura.articulo_id),
    ]);
    existencias = new Map(existencias).set(articulo.id, articulo.existencias);
    return datosDeArticulo(actual, lectura, propuesta, articulo, {
      venta: !config.compra,
      descuentoCliente,
      descuentoEnLineas: configuracion?.descuento_cliente === "lineas",
    });
  }

  /** Ventas: lotes con existencias del artículo de la línea, primero los que caducan antes. Al
   * modificar un documento no se descuentan sus propias líneas. */
  function lotesDe(linea: Linea) {
    return linea.articulo_id == null ? Promise.resolve([]) : api.lotes.disponibles(linea.articulo_id, id);
  }

  /** Solo en documentos que restan existencias (no en presupuestos ni compras). */
  const avisos = $derived.by(() => {
    if (config.compra || tipo === "presupuesto" || !configuracion?.aviso_existencias) return [];
    const descontadas = documento && documento.estado !== "borrador" ? documento.lineas : [];
    return avisosExistencias(datos.lineas, existencias, descontadas);
  });

  const soloLectura = $derived(acciones?.bloqueo_modificar != null);
  const esNuevo = $derived(id === null);
  const esBorrador = $derived(documento ? documento.estado === "borrador" : config.borrador);
  const ejercicio = $derived(Number(datos.fecha.slice(0, 4)));
  const retiene = $derived(!esCero(datos.condiciones.retencion));
  const titulo = $derived.by(() => {
    if (esNuevo) return `${config.femenino ? "Nueva" : "Nuevo"} ${config.singular}`;
    if (!documento) return capitalizar(config.singular);
    if (documento.numero === null) return `Borrador de ${config.singular}`;
    return `${capitalizar(config.singular)} ${numeroVisible(documento.serie, documento.ejercicio, documento.numero)}`;
  });
  const numeroMostrado = $derived.by(() => {
    if (documento?.numero != null) return numeroVisible(documento.serie, documento.ejercicio, documento.numero);
    if (propuesto === null) return "";
    return numeroVisible(datos.serie, ejercicio, propuesto);
  });
  const formasPago = $derived.by(() => {
    const formas = [...catalogoFormas];
    if (datos.forma_pago && !formas.some((f) => f.nombre === datos.forma_pago?.nombre)) formas.push(datos.forma_pago);
    return formas;
  });
  const opcionesFormaPago = $derived([
    { valor: "", etiqueta: "Sin indicar (contado)" },
    ...formasPago.map((f) => ({ valor: f.nombre, etiqueta: f.nombre })),
  ]);
  const opcionesAgente = $derived([
    { valor: null as number | null, etiqueta: "(sin agente)" },
    ...agentes.map((a) => ({ valor: a.id as number | null, etiqueta: `${a.codigo} · ${a.nombre}` })),
  ]);
  /** Agente y comisión: en presupuestos, albaranes y facturas (los tiques no liquidan comisión). */
  const conAgente = $derived(!config.compra && tipo !== "tique");
  const opcionesEpigrafe = $derived([
    { valor: -1, etiqueta: "Sin epígrafe" },
    ...(empresa?.epigrafes_gasto ?? []).map((e, i) => ({ valor: i, etiqueta: `${i + 1}. ${e}` })),
  ]);

  onMount(async () => {
    api.variantes
      .configuracion()
      .then((c) => {
        columnasVariantes = { talla: c.usar_tallas, color: c.usar_colores, lote: c.usar_trazabilidad, caducidad: c.usar_trazabilidad && config.compra };
      })
      .catch(() => {});
    // Catálogos del documento; si alguno falla, el editor sigue funcionando sin él.
    api.configuracion.obtener().then((c) => (configuracion = c)).catch(() => {});
    api.formasPago.listar().then((f) => (catalogoFormas = f)).catch(() => {});
    if (conAgente) api.agentes.listar("").then((a) => (agentes = a)).catch(() => {});
    try {
      if (id === null) {
        datos = datosDocumentoVacios(tipo, hoyIso());
        datos.serie = serie;
        datos.lineas = [lineaVacia(sesion.tiposIva[0] ?? "21")];
        // Una empresa en recargo de equivalencia soporta recargo en sus compras.
        if (config.compra) datos.condiciones.recargo_equivalencia = empresa?.recargo_equivalencia ?? false;
      } else {
        await cargar(id);
      }
    } catch (e) {
      errorGeneral = mensajeError(e);
    } finally {
      cargando = false;
    }
    if (config.compra) tarifa = 0;
    await Promise.all([proponerNumero(), recordarTercero(), consultarExistencias()]);
    await tick();
    if (soloLectura) panel?.focus();
    else document.getElementById(tipo === "tique" ? "documento-fecha" : "documento-tercero")?.focus();
  });

  async function cargar(docId: number) {
    const [doc, permitidas] = await Promise.all([api.documentos.obtener(docId), api.documentos.acciones(docId)]);
    documento = doc;
    acciones = permitidas;
    const { id: _id, ejercicio: _e, numero: _n, estado: _s, totales: t, pendiente: _p, origenes, destino, rectifica, motivo: _m, ...resto } = doc;
    datos = resto;
    totales = t;
    relaciones = await describirRelaciones(origenes, destino, rectifica);
  }

  async function describirRelaciones(origenes: number[], destino: number | null, rectifica: number | null) {
    const describir = async (docId: number) => {
      try {
        const d = await api.documentos.obtener(docId);
        return `${TIPOS[d.tipo].singular} ${numeroVisible(d.serie, d.ejercicio, d.numero)} de ${formatearFecha(d.fecha)}`;
      } catch {
        return `documento ${docId}`;
      }
    };
    const lista: { etiqueta: string; texto: string }[] = [];
    if (origenes.length) lista.push({ etiqueta: "Procede de", texto: (await Promise.all(origenes.map(describir))).join(", ") });
    if (destino !== null) lista.push({ etiqueta: "Convertido en", texto: await describir(destino) });
    if (rectifica !== null) lista.push({ etiqueta: "Rectifica", texto: await describir(rectifica) });
    return lista;
  }

  /** Tarifa y descuento del cliente de un documento ya guardado, para las líneas que se añadan. */
  async function recordarTercero() {
    if (config.compra || datos.tercero.id === null) return;
    try {
      const propuesta = await api.documentos.propuestaCliente(datos.tercero.id);
      tarifa = propuesta.tarifa;
      descuentoCliente = propuesta.descuento;
    } catch {
      // Cliente borrado del fichero: se usa la tarifa 1 sin descuento.
    }
  }

  /** Existencias de los artículos que ya estaban en el documento. */
  async function consultarExistencias() {
    const ids = [...new Set(datos.lineas.map((l) => l.articulo_id).filter((x): x is number => x !== null))];
    const leidas = await Promise.all(ids.map((i) => api.articulos.obtener(i).catch(() => null)));
    const mapa = new Map(existencias);
    for (const a of leidas) if (a) mapa.set(a.id, a.existencias);
    existencias = mapa;
  }

  async function proponerNumero() {
    if (documento?.numero != null || !ejercicio) return;
    try {
      propuesto = await api.documentos.siguienteNumero(tipo, datos.serie, ejercicio);
    } catch {
      propuesto = null;
    }
  }

  // Totales en vivo: se recalculan en el backend un instante después de cada cambio.
  let temporizadorTotales: ReturnType<typeof setTimeout> | undefined;
  let peticionTotales = 0;
  $effect(() => {
    const lineas = $state.snapshot(datos.lineas);
    const condiciones = $state.snapshot(datos.condiciones);
    // Como al guardar: sin «ajustar el IVA de los tiques», la cuota de un tique con IVA incluido es base × tipo.
    condiciones.cuota_sobre_base = tipo === "tique" && condiciones.iva_incluido && configuracion?.ajustar_iva_tiques === false;
    if (cargando) return;
    clearTimeout(temporizadorTotales);
    temporizadorTotales = setTimeout(async () => {
      const numero = ++peticionTotales;
      try {
        const calculados = await api.documentos.calcularTotales(lineas, condiciones);
        if (numero === peticionTotales) totales = calculados;
      } catch {
        // Se mantiene el último cálculo válido mientras se corrige la línea.
      }
    }, 120);
  });

  /** Nombre visible de cada campo que puede rechazar el backend. */
  const ETIQUETAS: Record<string, string> = $derived({
    tercero: config.tercero,
    "tercero.nif": "NIF",
    lineas: "Líneas",
    referencia_externa: tipo === "gasto" ? "Nº de factura del proveedor" : "Referencia del proveedor",
    descuento_general: "Descuento general",
    retencion: "Retención",
    recargo_equivalencia: "Recargo de equivalencia",
    fecha_operacion: "Fecha de operación",
    plazos: "Plazos",
    serie: "Serie",
  });

  function limpiar(campo: string) {
    if (errores[campo]) delete errores[campo];
  }

  async function elegirTercero(tercero: Cliente | Proveedor) {
    try {
      const propuesta = await (config.compra ? api.documentos.propuestaProveedor(tercero.id) : api.documentos.propuestaCliente(tercero.id));
      // Lo que no son condiciones fiscales se toma siempre del tercero elegido.
      tarifa = config.compra ? 0 : propuesta.tarifa;
      descuentoCliente = propuesta.descuento;
      if (conAgente) {
        datos.agente_id = propuesta.agente_id;
        datos.comision = propuesta.comision;
      }
      if (tipo === "gasto" && propuesta.epigrafe !== null) datos.epigrafe = propuesta.epigrafe;
      const c = datos.condiciones;
      const distintas =
        c.recargo_equivalencia !== propuesta.condiciones.recargo_equivalencia ||
        c.exento !== propuesta.condiciones.exento ||
        leerRetencion(c.retencion) !== leerRetencion(propuesta.condiciones.retencion) ||
        (descuentoAlGeneral() && leerRetencion(c.descuento_general) !== leerRetencion(propuesta.descuento));
      const yaTenia = !esNuevo || datos.lineas.some((l) => l.descripcion.trim() || !esCero(l.precio));
      if (yaTenia && distintas) propuestaPendiente = propuesta;
      else aplicarPropuesta(propuesta, true);
    } catch (e) {
      errorGeneral = mensajeError(e);
    }
  }

  function leerRetencion(valor: string) {
    return esCero(valor) ? "0" : valor;
  }

  /** El descuento habitual del cliente va al descuento general del documento (y no a las líneas). */
  function descuentoAlGeneral() {
    return !config.compra && configuracion?.descuento_cliente !== "lineas";
  }

  /** Cambio de titular: «conservar» solo cambia los datos del tercero (03 §0 regla 13). */
  function aplicarPropuesta(propuesta: PropuestaTercero, condiciones: boolean) {
    datos.tercero = propuesta.tercero;
    if (condiciones) {
      datos.condiciones = {
        ...propuesta.condiciones,
        descuento_general: descuentoAlGeneral() ? propuesta.descuento : datos.condiciones.descuento_general,
        iva_incluido: datos.condiciones.iva_incluido,
      };
    }
    propuestaPendiente = null;
    limpiar("tercero");
    limpiar("tercero.nif");
    tick().then(() => document.getElementById("documento-nif")?.focus());
  }

  function cambiarRetencion() {
    datos.condiciones.retencion = retiene ? "0" : (empresa?.retencion ?? "15");
    limpiar("retencion");
  }

  /** Al cambiar de agente se propone su comisión (la del cliente llega al elegir el cliente). */
  function cambiarAgente(agenteId: number | null) {
    const agente = agentes.find((a) => a.id === agenteId);
    datos.comision = agente ? agente.comision : "0";
  }

  function cambiarFormaPago(nombre: string) {
    datos.forma_pago = formasPago.find((f) => f.nombre === nombre) ?? null;
  }

  /** Graba los datos (y emite si se pide); `null` si el backend los rechaza (errores a la vista). */
  async function grabar(emitir: boolean): Promise<Documento | null> {
    errores = {};
    errorGeneral = null;
    try {
      // Las líneas en blanco (la última que se añade al recorrer la rejilla) no se guardan.
      const lineas = $state.snapshot(datos.lineas).filter((l) => l.codigo.trim() || l.descripcion.trim() || !esCero(l.precio));
      const enviados: DatosDocumento = { ...$state.snapshot(datos), lineas, plazos: [] };
      if (id === null) return await api.documentos.crear(enviados, emitir || !config.borrador);
      const doc = await api.documentos.actualizar(id, enviados);
      return emitir && doc.estado === "borrador" ? await api.documentos.emitir(doc.id) : doc;
    } catch (e) {
      await mostrarErrores(e);
      return null;
    }
  }

  async function guardar(emitir: boolean) {
    if (guardando || cargando || soloLectura) return;
    guardando = true;
    const doc = await grabar(emitir);
    guardando = false;
    if (!doc) return;
    const nombre = `${config.singular} ${numeroVisible(doc.serie, doc.ejercicio, doc.numero)}`;
    const verbo = doc.estado === "borrador" ? "Guardado el borrador de" : emitir && config.borrador ? "Emitid" : "Guardad";
    onguardado(
      doc,
      doc.estado === "borrador"
        ? `${verbo} ${config.articulo === "la" ? "la" : "el"} ${config.singular}`
        : `${verbo}${config.femenino ? "a" : "o"} ${config.articulo} ${nombre}`,
    );
  }

  async function mostrarErrores(e: unknown) {
    const error = errorDe(e);
    const nuevos: Record<string, string> = {};
    const sueltos: string[] = [];
    if (error.tipo === "validacion") {
      for (const { campo, mensaje } of error.errores) {
        const texto = campo === "tercero" ? `Indica ${config.compra ? "el proveedor" : "el cliente"}` : capitalizar(mensaje);
        nuevos[campo] = nuevos[campo] ? `${nuevos[campo]}. ${mensaje}` : texto;
      }
    } else {
      sueltos.push(mensajeError(error));
    }
    errores = nuevos;
    const enComerciales = ["plazos"].some((c) => c in nuevos);
    if (enComerciales && Object.keys(nuevos).length === 1) pestana = "comerciales";
    else if (Object.keys(nuevos).length) pestana = "generales";
    const cuantos = Object.keys(nuevos).length;
    const [campo, mensaje] = Object.entries(nuevos)[0] ?? ["", ""];
    errorGeneral =
      sueltos.join(" ") ||
      (cuantos === 1 ? `${ETIQUETAS[campo] && campo !== "tercero" ? `${ETIQUETAS[campo]}: ` : ""}${mensaje.charAt(0).toLowerCase()}${mensaje.slice(1)}.` : `Revisa los ${cuantos} datos marcados.`);
    await tick();
    enfocables(panel).find((el) => el.getAttribute("aria-invalid") === "true")?.focus();
  }

  async function marcarPlazo(numero: number, pagado: boolean) {
    if (!documento) return;
    try {
      const doc = await api.documentos.marcarPlazo(documento.id, numero, pagado);
      documento.plazos = doc.plazos;
      documento.pendiente = doc.pendiente;
      cambiosExternos = true;
    } catch (e) {
      errorGeneral = mensajeError(e);
    }
  }

  async function borrar() {
    if (!documento) return;
    try {
      await api.documentos.borrar(documento.id);
      dialogo = null;
      onguardado(documento, `Borrado ${config.articulo} ${config.singular} ${numeroVisible(documento.serie, documento.ejercicio, documento.numero)}`);
    } catch (e) {
      errorBorrado = mensajeError(e);
    }
  }

  async function convertir() {
    if (!documento || !conversion) return;
    const destino = conversion;
    // Lo que se ha cambiado en pantalla se graba antes de convertir.
    if (!soloLectura && !(await grabar(false))) {
      conversion = null;
      return;
    }
    try {
      const generado = await api.documentos.convertir([documento.id], destino);
      conversion = null;
      const d = TIPOS[destino];
      onguardado(generado, `Generad${d.femenino ? "a" : "o"} ${d.articulo} ${d.singular} ${numeroVisible(generado.serie, generado.ejercicio, generado.numero)}`);
    } catch (e) {
      conversion = null;
      await mostrarErrores(e);
    }
  }

  function esCampoDeDatos(elemento: Element) {
    return ["INPUT", "TEXTAREA"].includes(elemento.tagName) || elemento.getAttribute("role") === "combobox";
  }

  function teclado(e: KeyboardEvent) {
    if (e.defaultPrevented || dialogo || conversion || propuestaPendiente || salidaAbierta) return;
    if (e.key === "Escape") {
      e.preventDefault();
      oncerrar(cambiosExternos);
    } else if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      guardar(true);
    } else if (e.key.toLowerCase() === "g" && e.ctrlKey && esBorrador && config.borrador) {
      e.preventDefault();
      guardar(false);
    } else if (e.key === "Tab" && e.ctrlKey) {
      e.preventDefault();
      pestana = pestana === "generales" ? "comerciales" : "generales";
    } else if (e.key === "Enter" && !e.shiftKey && !e.altKey && e.target instanceof HTMLElement) {
      // Intro pasa al campo siguiente, como en FactuCont (la rejilla lo gestiona por su cuenta).
      if (!esCampoDeDatos(e.target) || e.target.tagName === "TEXTAREA" || e.target.closest(".rejilla")) return;
      if (e.target.getAttribute("aria-expanded") === "true") return;
      e.preventDefault();
      const campos = enfocables(panel).filter(esCampoDeDatos);
      campos[campos.indexOf(e.target) + 1]?.focus();
    }
  }

  function nombreConversion(destino: TipoDocumento): string {
    if (tipo === "presupuesto" && destino === "albaran") return "Aceptar → albarán";
    if (tipo === "presupuesto") return "Aceptar → factura";
    return destino === "gasto" ? "Facturar (gasto)" : "Facturar";
  }
</script>

<div class="fixed inset-0 z-30 bg-velo" transition:fade={{ duration: 150 }} aria-hidden="true"></div>

<div
  bind:this={panel}
  role="dialog"
  aria-modal="true"
  aria-labelledby="documento-titulo"
  tabindex="-1"
  onkeydown={teclado}
  use:atraparFoco
  transition:fly={{ y: 16, duration: 180 }}
  class="fixed inset-x-4 top-4 bottom-4 z-30 mx-auto flex max-w-[1180px] flex-col overflow-hidden rounded-xl border border-borde bg-fondo shadow-panel outline-none"
>
  <header class="flex h-14 shrink-0 items-center gap-3 border-b border-borde bg-superficie px-5">
    <Icono nombre={config.icono} clase="text-acento" />
    <h2 id="documento-titulo" class="text-[15px] font-semibold">{titulo}</h2>
    {#if resumen && !esNuevo}
      <ChipEstado situacion={resumen.situacion} texto={textoSituacion(resumen.situacion, config, resumen.convertido)} />
    {/if}
    {#if documento?.serie === "R"}
      <span class="text-[12px] text-texto-2">Rectificativa</span>
    {/if}
    <div role="tablist" aria-label="Apartados del documento" class="ml-6 flex h-full items-end gap-1">
      {#each [["generales", "Datos generales"], ["comerciales", "Datos comerciales"]] as [valor, nombre] (valor)}
        <button
          type="button"
          role="tab"
          id="pestana-{valor}"
          aria-selected={pestana === valor}
          aria-controls="panel-{valor}"
          class={[
            "h-10 border-b-2 px-3 text-[13px] font-medium",
            pestana === valor ? "border-acento text-texto" : "border-transparent text-texto-2 hover:text-texto",
          ]}
          onclick={() => (pestana = valor as "generales" | "comerciales")}
        >
          {nombre}
        </button>
      {/each}
      <kbd class="mb-2.5 ml-1">Ctrl+Tab</kbd>
    </div>
    <button
      type="button"
      class="ml-auto grid size-8 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-texto"
      title="Cerrar (Esc)"
      aria-label="Cerrar"
      onclick={() => oncerrar(cambiosExternos)}
    >
      <Icono nombre="cerrar" />
    </button>
  </header>

  {#if soloLectura && acciones?.bloqueo_modificar}
    <div class="flex items-center gap-2 border-b border-borde bg-superficie px-5 py-2 text-[13px]" data-tutorial="documento-bloqueo">
      <Icono nombre="alerta" clase="text-estado-pendiente" />
      <span><strong class="font-semibold">Solo lectura:</strong> {acciones.bloqueo_modificar}.</span>
      {#if documento?.motivo}
        <span class="text-texto-2">Motivo: {documento.motivo}</span>
      {/if}
    </div>
  {/if}

  <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4" aria-busy={cargando}>
    {#if errorGeneral}
      <div role="alert" class="mb-3 flex items-start gap-2 rounded-md border border-peligro/40 bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
        <Icono nombre="alerta" clase="mt-px" />
        <span>{errorGeneral}</span>
      </div>
    {/if}

    <!-- Datos generales -->
    <div id="panel-generales" role="tabpanel" aria-labelledby="pestana-generales" hidden={pestana !== "generales"}>
      <div class="grid grid-cols-12 gap-4">
        <section class="tarjeta col-span-8" aria-label="Documento y {config.tercero.toLowerCase()}">
          <div class="grid grid-cols-12 gap-x-3 gap-y-3">
            <Campo id="documento-numero" etiqueta={documento?.numero != null ? "Número" : esBorrador ? "Número (al emitir)" : "Número propuesto"} clase="col-span-3">
              <input id="documento-numero" class="entrada tabular-nums" readonly tabindex="-1" value={numeroMostrado} />
            </Campo>
            <Campo id="documento-fecha" etiqueta="Fecha" error={errores.fecha} clase="col-span-3">
              <CampoFecha
                id="documento-fecha"
                valor={datos.fecha}
                deshabilitado={soloLectura}
                invalido={Boolean(errores.fecha)}
                oncambio={(v) => {
                  if (v) datos.fecha = v;
                  proponerNumero();
                }}
              />
            </Campo>
            <Campo id="documento-fecha-operacion" etiqueta="Fecha de operación" error={errores.fecha_operacion} clase="col-span-3">
              <CampoFecha
                id="documento-fecha-operacion"
                bind:valor={datos.fecha_operacion}
                opcional
                deshabilitado={soloLectura}
                invalido={Boolean(errores.fecha_operacion)}
                describedby={errores.fecha_operacion ? "documento-fecha-operacion-mensaje" : undefined}
                oncambio={() => limpiar("fecha_operacion")}
              />
            </Campo>
            <Campo id="documento-serie" etiqueta="Serie" error={errores.serie} clase="col-span-3">
              <input id="documento-serie" class="entrada" readonly tabindex="-1" value={datos.serie || "General"} />
            </Campo>

            {#if tipo !== "tique" || datos.tercero.nombre || !soloLectura}
              <Campo
                id="documento-tercero"
                etiqueta={tipo === "tique" ? "Cliente (opcional)" : config.tercero}
                error={errores.tercero}
                clase="col-span-8"
              >
                {#if soloLectura}
                  <input id="documento-tercero" class="entrada" autocomplete="off" readonly bind:value={datos.tercero.nombre} />
                {:else}
                  <BuscadorCliente
                    id="documento-tercero"
                    proveedores={config.compra}
                    bind:texto={datos.tercero.nombre}
                    invalido={Boolean(errores.tercero)}
                    describedby={errores.tercero ? "documento-tercero-mensaje" : undefined}
                    onelegir={elegirTercero}
                    onescribir={() => {
                      datos.tercero.id = null;
                      limpiar("tercero");
                    }}
                  />
                {/if}
              </Campo>
              <Campo id="documento-nif" etiqueta="NIF" error={errores["tercero.nif"]} clase="col-span-4">
                <input
                  id="documento-nif"
                  class="entrada uppercase tabular-nums"
                  autocomplete="off"
                  spellcheck="false"
                  readonly={soloLectura}
                  bind:value={datos.tercero.nif}
                  aria-invalid={errores["tercero.nif"] ? "true" : undefined}
                  aria-describedby={errores["tercero.nif"] ? "documento-nif-mensaje" : undefined}
                  oninput={() => limpiar("tercero.nif")}
                />
              </Campo>
              <Campo id="documento-direccion" etiqueta="Dirección" clase="col-span-12">
                <input id="documento-direccion" class="entrada" autocomplete="off" readonly={soloLectura} bind:value={datos.tercero.direccion} />
              </Campo>
              <Campo id="documento-cp" etiqueta="C. postal" clase="col-span-2">
                <input id="documento-cp" class="entrada tabular-nums" autocomplete="off" readonly={soloLectura} bind:value={datos.tercero.codigo_postal} />
              </Campo>
              <Campo id="documento-poblacion" etiqueta="Población" clase="col-span-5">
                <input id="documento-poblacion" class="entrada" autocomplete="off" readonly={soloLectura} bind:value={datos.tercero.poblacion} />
              </Campo>
              <Campo id="documento-provincia" etiqueta="Provincia" clase="col-span-5">
                <input id="documento-provincia" class="entrada" autocomplete="off" readonly={soloLectura} bind:value={datos.tercero.provincia} />
              </Campo>
            {/if}
          </div>
        </section>

        <section class="tarjeta col-span-4 flex flex-col gap-2.5" aria-label="Condiciones" data-tutorial="documento-condiciones">
          <h3 class="titulo-seccion">Condiciones</h3>
          {#if tipo !== "tique"}
            <Casilla
              id="documento-re" deshabilitado={soloLectura}
              etiqueta={config.compra ? "Con recargo de equivalencia" : "Acogido al recargo de equivalencia"}
              error={errores.recargo_equivalencia}
              bind:checked={datos.condiciones.recargo_equivalencia}
              oncambio={() => limpiar("recargo_equivalencia")}
            />
            <div class="flex items-center gap-3">
              <Casilla id="documento-retiene" deshabilitado={soloLectura} etiqueta={config.compra ? "Con retención de IRPF" : "Retiene IRPF"} checked={retiene} oncambio={cambiarRetencion} />
              {#if retiene}
                <div class="ml-auto w-24">
                  <CampoNumero
                    id="documento-retencion"
                    etiqueta="Porcentaje de retención"
                    sufijo="%"
                    bind:valor={datos.condiciones.retencion}
                    soloLectura={soloLectura}
                    invalido={Boolean(errores.retencion)}
                    oncambio={() => limpiar("retencion")}
                  />
                </div>
              {/if}
            </div>
          {/if}
          <Casilla
            id="documento-exento" deshabilitado={soloLectura}
            etiqueta="Exento de IVA"
            bind:checked={datos.condiciones.exento}
            oncambio={() => limpiar("recargo_equivalencia")}
          />
          <Casilla id="documento-iva-incluido" deshabilitado={soloLectura} etiqueta="Precios con IVA incluido" bind:checked={datos.condiciones.iva_incluido} />

          {#if tipo === "gasto" || tipo === "pedido_proveedor"}
            <div class="mt-1 flex flex-col gap-3 border-t border-borde pt-3">
              <Campo
                id="documento-referencia"
                etiqueta={tipo === "gasto" ? "Nº de factura del proveedor" : "Referencia del proveedor"}
                error={errores.referencia_externa}
                ayuda={tipo === "pedido_proveedor" ? "Al facturar el pedido pasa al gasto como nº de factura." : undefined}
              >
                <input
                  id="documento-referencia"
                  class="entrada"
                  autocomplete="off"
                  readonly={soloLectura}
                  bind:value={datos.referencia_externa}
                  aria-invalid={errores.referencia_externa ? "true" : undefined}
                  aria-describedby="documento-referencia-mensaje"
                  oninput={() => limpiar("referencia_externa")}
                />
              </Campo>
              {#if tipo === "gasto"}
                <Campo id="documento-epigrafe" etiqueta="Epígrafe">
                  <Selector
                    id="documento-epigrafe"
                    opciones={opcionesEpigrafe}
                    valor={datos.epigrafe ?? -1}
                    oncambio={(v) => (datos.epigrafe = v < 0 ? null : v)}
                  />
                </Campo>
                <Casilla id="documento-deducible" deshabilitado={soloLectura} etiqueta="Deducible" descripcion="Computa en el IVA soportado y en el IRPF." bind:checked={datos.deducible} />
              {:else}
                <Casilla
                  id="documento-recibido" deshabilitado={soloLectura}
                  etiqueta="Mercancía recibida"
                  descripcion="Da entrada en el almacén de todo el pedido."
                  bind:checked={datos.recibido}
                />
              {/if}
            </div>
          {/if}
        </section>
      </div>

      <div class="mt-4">
        {#if avisos.length}
          <div role="status" class="mb-2 flex items-start gap-2 rounded-md border border-estado-pendiente/40 bg-superficie px-3 py-2 text-[13px]" data-tutorial="documento-aviso-existencias">
            <Icono nombre="alerta" clase="mt-px text-estado-pendiente" />
            <span>
              No hay existencias suficientes:
              {avisos.map((a) => `${a.codigo} (vendes ${formatearNumero(a.pedidas)}, hay ${formatearNumero(a.disponibles)})`).join(", ")}.
            </span>
          </div>
        {/if}
        <RejillaLineas
          bind:lineas={datos.lineas}
          importes={totales?.importes_linea ?? []}
          tiposIva={sesion.tiposIva}
          variantes={columnasVariantes}
          {resolverCodigo}
          lotesDe={columnasVariantes.lote && !config.compra ? lotesDe : undefined}
          resumir={configuracion?.resumir_articulos ?? false}
          exento={datos.condiciones.exento}
          soloLectura={soloLectura}
          invalida={Boolean(errores.lineas)}
          oncambio={() => limpiar("lineas")}
        />
        {#if errores.lineas}
          <p class="mt-1 flex items-center gap-1 text-[12px] text-peligro"><Icono nombre="alerta" tamano={13} />{errores.lineas}</p>
        {/if}
      </div>

      <div class="mt-4 grid grid-cols-12 gap-4">
        <div class="col-span-4 flex flex-col gap-3">
          <Campo id="documento-descuento" etiqueta="Descuento general" error={errores.descuento_general} clase="w-40">
            <CampoNumero
              id="documento-descuento"
              sufijo="%"
              bind:valor={datos.condiciones.descuento_general}
              soloLectura={soloLectura}
              invalido={Boolean(errores.descuento_general)}
              describedby={errores.descuento_general ? "documento-descuento-mensaje" : undefined}
              oncambio={() => limpiar("descuento_general")}
            />
          </Campo>
          {#if documento && config.cobros && documento.estado !== "borrador"}
            <p class="text-[13px]" data-tutorial="documento-pendiente">
              <span class="text-texto-2">{config.compra ? "Pendiente de pago" : "Pendiente de cobro"}:</span>
              <span class="font-semibold tabular-nums">{formatearImporte(documento.pendiente)}</span>
            </p>
          {/if}
        </div>
        <section class="tarjeta col-span-8 p-0" aria-label="Totales" data-tutorial="documento-totales">
          <table class="totales w-full text-[13px]">
            <thead>
              <tr>
                <th>IVA</th>
                <th class="text-right">Base</th>
                <th class="text-right">Cuota IVA</th>
                {#if datos.condiciones.recargo_equivalencia}<th class="text-right">R. E.</th><th class="text-right">Cuota R. E.</th>{/if}
              </tr>
            </thead>
            <tbody>
              {#each totales?.grupos ?? [] as g (g.iva)}
                <tr>
                  <td>{formatearPorcentaje(g.iva)}</td>
                  <td class="text-right">{formatearImporte(g.base)}</td>
                  <td class="text-right">{formatearImporte(g.cuota_iva)}</td>
                  {#if datos.condiciones.recargo_equivalencia}
                    <td class="text-right">{formatearPorcentaje(g.recargo)}</td>
                    <td class="text-right">{formatearImporte(g.cuota_recargo)}</td>
                  {/if}
                </tr>
              {:else}
                <tr><td colspan="5" class="text-texto-2">Sin importes.</td></tr>
              {/each}
            </tbody>
          </table>
          <dl class="flex items-end gap-6 border-t border-borde px-4 py-3 text-[13px]">
            <div><dt class="text-texto-2">Base imponible</dt><dd class="font-medium tabular-nums">{formatearImporte(totales?.base_imponible ?? "0")}</dd></div>
            <div><dt class="text-texto-2">IVA</dt><dd class="font-medium tabular-nums">{formatearImporte(totales?.cuota_iva ?? "0")}</dd></div>
            {#if datos.condiciones.recargo_equivalencia}
              <div><dt class="text-texto-2">R. E.</dt><dd class="font-medium tabular-nums">{formatearImporte(totales?.cuota_recargo ?? "0")}</dd></div>
            {/if}
            {#if retiene}
              <div><dt class="text-texto-2">Retención {formatearPorcentaje(datos.condiciones.retencion)}</dt><dd class="font-medium tabular-nums">−{formatearImporte(totales?.retencion ?? "0")}</dd></div>
            {/if}
            <div class="ml-auto text-right">
              <dt class="text-texto-2">Total</dt>
              <dd class="text-2xl font-semibold tracking-tight tabular-nums" aria-live="polite">{formatearImporte(totales?.total ?? "0")}</dd>
            </div>
          </dl>
        </section>
      </div>
    </div>

    <!-- Datos comerciales -->
    <div id="panel-comerciales" role="tabpanel" aria-labelledby="pestana-comerciales" hidden={pestana !== "comerciales"}>
      <div class="grid grid-cols-12 gap-4">
        <section class="tarjeta col-span-7 flex flex-col gap-3" aria-label="Cobros">
          <h3 class="titulo-seccion">{config.compra ? "Pago" : "Cobro"}</h3>
          <Campo
            id="documento-forma-pago"
            etiqueta="Forma de pago"
            ayuda={soloLectura ? undefined : `Los plazos se reparten al guardar; los ya ${config.compra ? "pagados" : "cobrados"} se conservan.`}
            clase="w-72"
          >
            {#if soloLectura}
              <input id="documento-forma-pago" class="entrada" readonly value={datos.forma_pago?.nombre ?? "Contado"} />
            {:else}
              <Selector
                id="documento-forma-pago"
                opciones={opcionesFormaPago}
                valor={datos.forma_pago?.nombre ?? ""}
                describedby="documento-forma-pago-mensaje"
                oncambio={cambiarFormaPago}
              />
            {/if}
          </Campo>
          {#if errores.plazos}
            <p class="flex items-center gap-1 text-[12px] text-peligro"><Icono nombre="alerta" tamano={13} />{errores.plazos}</p>
          {/if}
          {#if conAgente}
            <div class="flex items-end gap-3" data-tutorial="documento-agente">
              <Campo id="documento-agente" etiqueta="Agente" clase="w-72">
                {#if soloLectura}
                  <input id="documento-agente" class="entrada" readonly value={opcionesAgente.find((o) => o.valor === datos.agente_id)?.etiqueta ?? "(sin agente)"} />
                {:else}
                  <Selector id="documento-agente" opciones={opcionesAgente} bind:valor={datos.agente_id} oncambio={cambiarAgente} />
                {/if}
              </Campo>
              <Campo id="documento-comision" etiqueta="Comisión" clase="w-28">
                <CampoNumero id="documento-comision" sufijo="%" bind:valor={datos.comision} soloLectura={soloLectura || datos.agente_id === null} />
              </Campo>
            </div>
          {/if}
          {#if documento && documento.plazos.length > 0}
            <table class="totales w-full text-[13px]" aria-label="Plazos" data-tutorial="documento-plazos">
              <thead>
                <tr>
                  <th>Plazo</th>
                  <th>Vencimiento</th>
                  <th class="text-right">Importe</th>
                  <th class="text-center">{config.compra ? "Pagado" : "Cobrado"}</th>
                </tr>
              </thead>
              <tbody>
                {#each documento.plazos as plazo (plazo.numero)}
                  <tr>
                    <td class="tabular-nums">{plazo.numero}</td>
                    <td class="tabular-nums">{formatearFecha(plazo.vencimiento)}</td>
                    <td class="text-right">{formatearImporte(plazo.importe)}</td>
                    <td class="text-center">
                      <input
                        type="checkbox"
                        class="casilla"
                        checked={plazo.pagado}
                        disabled={!acciones?.marcar_plazos}
                        aria-label="Plazo {plazo.numero} {config.compra ? 'pagado' : 'cobrado'}"
                        onchange={(e) => marcarPlazo(plazo.numero, (e.target as HTMLInputElement).checked)}
                      />
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {:else}
            <p class="text-[13px] text-texto-2" data-tutorial="documento-plazos">
              {esNuevo ? "Los plazos se generan al guardar según la forma de pago." : "Sin plazos (el documento está en borrador o anulado)."}
            </p>
          {/if}
        </section>

        <section class="tarjeta col-span-5 flex flex-col gap-3" aria-label="Notas y relaciones">
          <h3 class="titulo-seccion">Notas</h3>
          <Campo id="documento-notas" etiqueta="Observaciones">
            <textarea id="documento-notas" class="entrada" rows="5" readonly={soloLectura} bind:value={datos.notas}></textarea>
          </Campo>
          {#if relaciones.length}
            <dl class="flex flex-col gap-1.5 border-t border-borde pt-3 text-[13px]" data-tutorial="documento-relaciones">
              {#each relaciones as r (r.etiqueta)}
                <div class="flex gap-2"><dt class="w-28 shrink-0 text-texto-2">{r.etiqueta}</dt><dd>{r.texto}</dd></div>
              {/each}
            </dl>
          {/if}
        </section>
      </div>
    </div>
  </div>

  <footer class="flex h-14 shrink-0 items-center gap-2 border-t border-borde bg-superficie px-5">
    {#if acciones}
      {#if acciones.bloqueo_borrar === null}
        <button type="button" class="boton boton-secundario" onclick={() => { errorBorrado = null; dialogo = "borrar"; }} data-tutorial="documento-editor-borrar">
          <Icono nombre="borrar" /> Borrar
        </button>
      {/if}
      {#each acciones.convertir_a as destino (destino)}
        {#if tipo !== "tique"}
          <button type="button" class="boton boton-secundario" onclick={() => (conversion = destino)} data-tutorial="documento-convertir">
            <Icono nombre="convertir" /> {nombreConversion(destino)}
          </button>
        {/if}
      {/each}
      {#if acciones.rectificar}
        <button type="button" class="boton boton-secundario" onclick={() => (dialogo = "rectificar")} data-tutorial="documento-editor-rectificar">
          <Icono nombre="rectificar" /> Rectificar
        </button>
      {/if}
      {#if acciones.anular}
        <button type="button" class="boton boton-secundario" onclick={() => (dialogo = "anular")} data-tutorial="documento-editor-anular">
          <Icono nombre="anular" /> Anular
        </button>
      {/if}
    {/if}
    {#if documento}
      <div data-tutorial="documento-editor-salida">
        <SalidaDocumento
          id={documento.id}
          descripcion="{config.articulo} {config.singular} {numeroVisible(documento.serie, documento.ejercicio, documento.numero)}"
          fiscal={(tipo === "factura" || tipo === "tique") && documento.estado !== "borrador"}
          desactivado={dialogo !== null || conversion !== null || propuestaPendiente !== null}
          idBase="editor-salida"
          arriba
          bind:abierto={salidaAbierta}
        />
      </div>
    {/if}
    <div class="ml-auto flex items-center gap-2">
      <button type="button" class="boton boton-secundario" onclick={() => oncerrar(cambiosExternos)} data-tutorial="documento-cancelar">
        {soloLectura ? "Cerrar" : "Cancelar"} <kbd>Esc</kbd>
      </button>
      {#if !soloLectura}
        {#if config.borrador && esBorrador}
          <button type="button" class="boton boton-secundario" disabled={guardando || cargando} onclick={() => guardar(false)} data-tutorial="documento-guardar-borrador">
            <Icono nombre="guardar" /> Guardar borrador <kbd>Ctrl+G</kbd>
          </button>
          <button type="button" class="boton boton-primario" disabled={guardando || cargando} onclick={() => guardar(true)} data-tutorial="documento-guardar">
            <Icono nombre="emitir" /> {guardando ? "Emitiendo…" : "Emitir"} <kbd>Ctrl+Intro</kbd>
          </button>
        {:else}
          <button type="button" class="boton boton-primario" disabled={guardando || cargando} onclick={() => guardar(true)} data-tutorial="documento-guardar">
            {guardando ? "Guardando…" : "Guardar"} <kbd>Ctrl+Intro</kbd>
          </button>
        {/if}
      {/if}
    </div>
  </footer>
</div>

{#if propuestaPendiente}
  <Dialogo
    titulo="Cambio de {config.tercero.toLowerCase()}"
    descripcion="¿Conservar las condiciones actuales del documento o aplicar las de {propuestaPendiente.tercero.nombre} (recargo, retención, exento{descuentoAlGeneral() ? ', descuento' : ''})?"
    ancho="max-w-md"
    oncerrar={() => propuestaPendiente && aplicarPropuesta(propuestaPendiente, false)}
  >
    <p class="text-[13px] text-texto-2">Los datos identificativos (nombre, NIF, dirección) se cambian en ambos casos.</p>
    {#snippet pie()}
      <button type="button" class="boton boton-secundario" onclick={() => propuestaPendiente && aplicarPropuesta(propuestaPendiente, false)}>
        Conservar las actuales
      </button>
      <button type="button" class="boton boton-primario" onclick={() => propuestaPendiente && aplicarPropuesta(propuestaPendiente, true)} data-tutorial="documento-aplicar-propuesta">
        Aplicar las del {config.tercero.toLowerCase()}
      </button>
    {/snippet}
  </Dialogo>
{/if}

{#if conversion && documento}
  {@const d = TIPOS[conversion]}
  <Dialogo
    titulo={nombreConversion(conversion)}
    descripcion="Se generará {d.femenino ? 'una' : 'un'} {d.singular} con las líneas {config.articulo === "el" ? "del" : "de la"} {config.singular} {numeroVisible(documento.serie, documento.ejercicio, documento.numero)}, con fecha de hoy. {d.tipo === 'factura' ? 'La factura se emite al momento.' : ''}"
    ancho="max-w-md"
    oncerrar={() => (conversion = null)}
    onaceptar={convertir}
  >
    <p class="text-[13px] text-texto-2">
      {config.femenino ? "La" : "El"} {config.singular} quedará marcad{config.femenino ? "a" : "o"} como convertid{config.femenino ? "a" : "o"} y ya no se podrá modificar.
    </p>
    {#snippet pie()}
      <button type="button" class="boton boton-secundario" onclick={() => (conversion = null)}>Cancelar <kbd>Esc</kbd></button>
      <button type="button" class="boton boton-primario" onclick={convertir}><Icono nombre="convertir" /> Generar <kbd>Ctrl+Intro</kbd></button>
    {/snippet}
  </Dialogo>
{/if}

{#if dialogo === "rectificar" && documento}
  <DialogoRectificar
    id={documento.id}
    oncerrar={() => (dialogo = null)}
    onhecho={(r) => {
      dialogo = null;
      onguardado(r, `Emitida la rectificativa ${numeroVisible(r.serie, r.ejercicio, r.numero)}`);
    }}
  />
{/if}

{#if dialogo === "anular" && documento}
  <DialogoAnular
    id={documento.id}
    descripcion="{config.articulo} {config.singular} {numeroVisible(documento.serie, documento.ejercicio, documento.numero)}"
    oncerrar={() => (dialogo = null)}
    onhecho={(a) => {
      dialogo = null;
      onguardado(a, `Anulad${config.femenino ? "a" : "o"} ${config.articulo} ${config.singular} ${numeroVisible(a.serie, a.ejercicio, a.numero)}`);
    }}
  />
{/if}

{#if dialogo === "borrar" && documento}
  <Confirmacion
    titulo="¿Borrar {config.articulo} {config.singular}?"
    mensaje="Se borrará {config.articulo} {config.singular} {numeroVisible(documento.serie, documento.ejercicio, documento.numero)}{documento.origenes.length ? ' y sus documentos de origen quedarán pendientes de convertir' : ''}. Esta acción no se puede deshacer."
    textoConfirmar="Borrar"
    error={errorBorrado}
    onconfirmar={borrar}
    oncancelar={() => (dialogo = null)}
  />
{/if}

<style>
  .tarjeta {
    padding: 1rem;
    border: 1px solid var(--borde);
    border-radius: 0.5rem;
    background: var(--superficie);
  }
  .titulo-seccion {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--texto-secundario);
  }
  .totales th {
    height: 2rem;
    padding: 0 1rem;
    border-bottom: 1px solid var(--borde);
    color: var(--texto-secundario);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-align: left;
    text-transform: uppercase;
  }
  .totales th.text-right {
    text-align: right;
  }
  .totales th.text-center {
    text-align: center;
  }
  .totales td {
    height: 2rem;
    padding: 0 1rem;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 60%, transparent);
    font-variant-numeric: tabular-nums;
  }
  .totales tbody tr:last-child td {
    border-bottom: 0;
  }
</style>
