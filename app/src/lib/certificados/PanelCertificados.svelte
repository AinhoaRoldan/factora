<script lang="ts">
  import { onMount, untrack } from "svelte";
  import * as api from "../api";
  import { elegirCarpeta, elegirCertificado } from "../dialogos";
  import { mensajeError } from "../errores";
  import { formatearFecha } from "../numeros";
  import { sesion } from "../sesion.svelte";
  import type {
    Configuracion,
    EstadoCertificado,
    InformeCarpeta,
    ResumenCertificado,
    ResumenEmpresa,
  } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import MenuAcciones, { type Opcion } from "../componentes/MenuAcciones.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import { avisoCaducidad, enlaceCertificados } from "./avisoCaducidad.svelte";
  import DialogoClaveCertificado from "./DialogoClaveCertificado.svelte";
  import {
    FILTROS,
    contarPorFiltro,
    cumpleFiltro,
    marcarImportado,
    nombreDeFichero,
    siguienteOrden,
    textoBloque,
    textoInforme,
    verCertificados,
    type Columna,
    type FiltroEstado,
    type Orden,
  } from "./lista";

  // Almacén de certificados electrónicos, común a todas las empresas (una asesoría guarda los de
  // sus clientes), y elección del certificado de la empresa abierta. Con cientos de certificados:
  // buscador, filtros rápidos, orden por columna, importar una carpeta y acciones en bloque.

  type Peticion =
    | { tipo: "importar"; ruta: string }
    | { tipo: "carpeta"; ruta: string }
    | { tipo: "comprobar"; certificado: ResumenCertificado }
    | { tipo: "recordar"; certificado: ResumenCertificado };

  let certificados = $state<ResumenCertificado[]>([]);
  let deLaEmpresa = $state<Set<string>>(new Set());
  let usos = $state<Map<string, ResumenEmpresa[]>>(new Map());
  let usosListos = $state(false);
  let configuracion = $state<Configuracion | null>(null);
  let llavero = $state(false);
  let seleccionada = $state<string | null>(null);
  let peticion = $state<Peticion | null>(null);
  let aEliminar = $state<ResumenCertificado | null>(null);
  let aEliminarVarios = $state<ResumenCertificado[] | null>(null);
  let informe = $state<{ carpeta: string; datos: InformeCarpeta } | null>(null);
  let ocupado = $state(false);
  let resultado = $state<{ ok: boolean; texto: string } | null>(null);

  let texto = $state("");
  let filtro = $state<FiltroEstado>("todos");
  let soloEmpresa = $state(false);
  let orden = $state<Orden | null>(null);

  const enUso = $derived(configuracion?.certificado ?? null);
  const visibles = $derived(verCertificados(certificados, { texto, filtro, soloHuellas: soloEmpresa ? deLaEmpresa : null, orden }));
  const actual = $derived(visibles.find((c) => c.huella === seleccionada) ?? null);
  const cuentas = $derived(contarPorFiltro(certificados));
  const opcionesFiltro = $derived(FILTROS.map((f) => ({ valor: f.valor, etiqueta: f.valor === "todos" ? f.etiqueta : `${f.etiqueta} ${cuentas[f.valor]}` })));
  const hayFiltro = $derived(texto.trim() !== "" || filtro !== "todos" || soloEmpresa);
  const usosDeActual = $derived(actual ? (usos.get(actual.huella) ?? []) : []);

  // Certificados que coinciden con el NIF de la empresa abierta: si hay uno solo y sirve, se ofrece usarlo.
  const delNif = $derived(certificados.filter((c) => deLaEmpresa.has(c.huella)));
  const unicoDelNif = $derived(delNif.length === 1 ? delNif[0] : null);

  onMount(async () => {
    llavero = await api.certificados.llaveroDisponible().catch(() => false);
    await cargar();
  });

  // Llegada desde el aviso de caducidad: el filtro viene puesto.
  $effect(() => {
    enlaceCertificados.peticion;
    untrack(() => {
      const pedido = enlaceCertificados.recoger();
      if (pedido) {
        filtro = pedido;
        texto = "";
        soloEmpresa = false;
      }
    });
  });

  // Si el seleccionado ya no se ve (por el filtro o la búsqueda), se pasa al primero que se vea.
  $effect(() => {
    if (visibles.length > 0 && !visibles.some((c) => c.huella === seleccionada)) seleccionada = visibles[0].huella;
  });

  $effect(() => {
    const id = seleccionada;
    if (id) document.getElementById(`certificado-${id}`)?.scrollIntoView({ block: "nearest" });
  });

  async function cargar() {
    try {
      certificados = await api.certificados.listar();
      if (sesion.empresa) {
        configuracion = await api.configuracion.obtener();
        deLaEmpresa = new Set((await api.certificados.deEmpresa()).map((c) => c.huella));
      }
      if (!certificados.some((c) => c.huella === seleccionada)) seleccionada = enUso ?? certificados[0]?.huella ?? null;
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    }
    void avisoCaducidad.refrescar();
    void cargarUsos(false);
  }

  /** Empresas que usan cada certificado. La primera vez el backend construye el índice abriendo las empresas. */
  async function cargarUsos(reconstruir: boolean) {
    try {
      usos = new Map((await api.certificados.usos(reconstruir)).map((u) => [u.huella, u.empresas]));
    } catch {
      // Sin el dato, la lista sigue funcionando.
    } finally {
      usosListos = true;
    }
  }

  async function recalcularUsos() {
    usosListos = false;
    await cargarUsos(true);
  }

  async function importar() {
    const ruta = await elegirCertificado();
    if (ruta) peticion = { tipo: "importar", ruta };
  }

  async function importarCarpeta() {
    const ruta = await elegirCarpeta("Carpeta con los certificados (.p12 y .pfx)");
    if (ruta) peticion = { tipo: "carpeta", ruta };
  }

  async function aceptarClave(clave: string, recordar: boolean) {
    const p = peticion!;
    let mensaje: string;
    let ok = true;
    if (p.tipo === "importar") {
      const c = await api.certificados.importar(p.ruta, clave, recordar);
      seleccionada = c.huella;
      if (informe) informe = { ...informe, datos: marcarImportado(informe.datos, p.ruta, c.huella, c.titular) };
      mensaje = `Importado el certificado de ${c.titular}.` + (c.estado.tipo === "caducado" ? " Está caducado: no se podrá usar." : "");
    } else if (p.tipo === "carpeta") {
      const datos = await api.certificados.importarCarpeta(p.ruta, clave, recordar);
      const carpeta = nombreDeFichero(p.ruta);
      informe = { carpeta, datos };
      ok = datos.clave_incorrecta + datos.ilegibles === 0;
      mensaje = datos.ficheros.length === 0 ? `No hay ficheros .p12 ni .pfx en la carpeta ${carpeta}.` : `Carpeta ${carpeta}: ${textoInforme(datos)}.`;
    } else if (p.tipo === "comprobar") {
      await api.certificados.comprobar(p.certificado.huella, clave);
      mensaje = `La contraseña es correcta y el certificado de ${p.certificado.titular} se puede usar hoy.`;
    } else {
      await api.certificados.recordarClave(p.certificado.huella, clave);
      mensaje = `La contraseña del certificado de ${p.certificado.titular} queda en el llavero del sistema.`;
    }
    peticion = null;
    resultado = { ok, texto: mensaje };
    await cargar();
  }

  /** Comprueba con la contraseña recordada; si no la hay, la pide. */
  async function comprobar(c: ResumenCertificado) {
    if (!c.clave_guardada) {
      peticion = { tipo: "comprobar", certificado: c };
      return;
    }
    await ejecutar(async () => {
      await api.certificados.comprobar(c.huella, null);
      return `El certificado de ${c.titular} se puede usar hoy.`;
    });
  }

  async function olvidarClave(c: ResumenCertificado) {
    await ejecutar(async () => {
      await api.certificados.recordarClave(c.huella, null);
      return `Se ha quitado la contraseña del llavero: se pedirá al usar el certificado de ${c.titular}.`;
    });
  }

  async function usarEnEmpresa(c: ResumenCertificado | null) {
    if (!configuracion) return;
    const base = configuracion;
    await ejecutar(async () => {
      configuracion = await api.configuracion.actualizar({ ...base, certificado: c?.huella ?? null });
      return c ? `${sesion.empresa?.nombre} usará el certificado de ${c.titular}.` : `${sesion.empresa?.nombre} ya no tiene certificado.`;
    });
  }

  async function eliminar() {
    const c = aEliminar!;
    await ejecutar(async () => {
      await api.certificados.eliminar(c.huella);
      if (enUso === c.huella && configuracion) configuracion = await api.configuracion.actualizar({ ...configuracion, certificado: null });
      return `Eliminado el certificado de ${c.titular}.`;
    });
    aEliminar = null;
  }

  /** Acción sobre todos los certificados que se ven ahora. */
  async function enBloque(accion: "comprobar" | "olvidar_claves") {
    const huellas = visibles.map((c) => c.huella);
    await ejecutar(async () => textoBloque(await api.certificados.enBloque(accion, huellas)));
  }

  async function eliminarVarios() {
    const lista = aEliminarVarios!;
    await ejecutar(async () => {
      const r = await api.certificados.enBloque("eliminar", lista.map((c) => c.huella));
      if (enUso && configuracion && lista.some((c) => c.huella === enUso) && !r.fallidos.some((f) => f.huella === enUso)) {
        configuracion = await api.configuracion.actualizar({ ...configuracion, certificado: null });
      }
      return textoBloque(r);
    });
    aEliminarVarios = null;
  }

  async function ejecutar(accion: () => Promise<string | { ok: boolean; texto: string }>) {
    if (ocupado) return;
    ocupado = true;
    try {
      const r = await accion();
      resultado = typeof r === "string" ? { ok: true, texto: r } : r;
      await cargar();
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    } finally {
      ocupado = false;
    }
  }

  function ordenarPor(columna: Columna) {
    orden = siguienteOrden(orden, columna);
  }

  function sentido(columna: Columna): "ascending" | "descending" | "none" {
    return orden?.columna !== columna ? "none" : orden.descendente ? "descending" : "ascending";
  }

  function moverSeleccion(delta: number | "inicio" | "fin") {
    if (visibles.length === 0) return;
    const i = visibles.findIndex((c) => c.huella === seleccionada);
    const j = delta === "inicio" ? 0 : delta === "fin" ? visibles.length - 1 : Math.max(0, Math.min(visibles.length - 1, i + delta));
    seleccionada = visibles[j].huella;
  }

  function teclaTabla(e: KeyboardEvent) {
    const saltos: Record<string, number | "inicio" | "fin"> = { ArrowDown: 1, ArrowUp: -1, PageDown: 10, PageUp: -10, Home: "inicio", End: "fin" };
    if (e.key in saltos) {
      e.preventDefault();
      moverSeleccion(saltos[e.key]);
    } else if (e.key === "Delete" && actual) {
      e.preventDefault();
      aEliminar = actual;
    }
  }

  function teclaBuscador(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      moverSeleccion(e.key === "ArrowDown" ? 1 : -1);
    } else if (e.key === "Escape" && texto !== "") {
      e.preventDefault();
      e.stopPropagation();
      texto = "";
    }
  }

  function quitarFiltros() {
    texto = "";
    filtro = "todos";
    soloEmpresa = false;
  }

  const opcionesBloque = $derived.by<Opcion[]>(() => {
    if (visibles.length === 0) return [];
    const n = visibles.length;
    const opciones: Opcion[] = [
      {
        etiqueta: `Comprobar los ${n} que se ven`,
        descripcion: "Abre cada uno con su contraseña recordada y mira que valga hoy",
        accion: () => enBloque("comprobar"),
      },
    ];
    if (visibles.some((c) => c.clave_guardada)) {
      opciones.push({
        etiqueta: "Olvidar sus contraseñas recordadas",
        descripcion: "Se quitan del llavero; se pedirán al usar cada certificado",
        accion: () => enBloque("olvidar_claves"),
      });
    }
    if (hayFiltro) {
      const soloCaducados = filtro === "caducados" && texto.trim() === "" && !soloEmpresa;
      opciones.push({
        etiqueta: soloCaducados ? "Eliminar los caducados…" : `Eliminar los ${n} que se ven…`,
        descripcion: "Los quita del almacén; tus ficheros originales no se tocan",
        accion: () => (aEliminarVarios = [...visibles]),
      });
    }
    return opciones;
  });

  /** Aviso de a cuántas empresas afecta eliminar estos certificados. */
  function textoEmpresasAfectadas(lista: ResumenCertificado[]): string {
    const codigos = new Set(lista.flatMap((c) => (usos.get(c.huella) ?? []).map((e) => e.codigo)));
    if (codigos.size === 0) return "";
    return ` ${codigos.size === 1 ? "Una empresa los tiene elegidos" : `${codigos.size} empresas los tienen elegidos`} y tendrá${codigos.size === 1 ? "" : "n"} que elegir otro para enviar a la AEAT.`;
  }

  const COLOR: Record<EstadoCertificado["tipo"], string> = {
    vigente: "var(--estado-cobrada)",
    caduca_pronto: "var(--estado-pendiente)",
    caducado: "var(--estado-vencida)",
    futuro: "var(--estado-borrador)",
  };

  function textoEstado(e: EstadoCertificado): string {
    switch (e.tipo) {
      case "vigente":
        return "Vigente";
      case "caduca_pronto":
        return e.dias === 0 ? "Caduca hoy" : `Caduca en ${e.dias} ${e.dias === 1 ? "día" : "días"}`;
      case "caducado":
        return "Caducado";
      case "futuro":
        return "Aún no válido";
    }
  }

  function nif(c: ResumenCertificado): string {
    return c.nif_entidad ? `${c.nif_entidad} (repr. ${c.nif_titular ?? "—"})` : (c.nif_titular ?? "—");
  }
</script>

<div class="flex max-w-6xl flex-col gap-4">
  <section class="u-tarjeta flex items-center gap-4" data-tutorial="certificados-intro">
    <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="candado" tamano={20} /></div>
    <div class="min-w-0">
      <h2 class="u-titulo">Certificados electrónicos</h2>
      <p class="u-texto">
        Para enviar a la AEAT. Sirven para todas las empresas: cada una elige el suyo. El fichero se guarda cifrado con su contraseña
        y la contraseña, solo si lo pides, en el llavero del sistema{llavero ? "" : " (no hay llavero en este equipo: se pedirá cada vez)"}.
      </p>
    </div>
    <div class="ml-auto flex shrink-0 gap-2">
      <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={importarCarpeta} data-tutorial="certificados-importar-carpeta">
        <Icono nombre="carpeta" /> Importar carpeta…
      </button>
      <button type="button" class="boton boton-primario" disabled={ocupado} onclick={importar} data-tutorial="certificados-importar">
        <Icono nombre="importar" /> Importar…
      </button>
    </div>
  </section>

  {#if resultado}
    <p role="status" class={["u-resultado", resultado.ok ? "u-ok" : "u-error"]}>
      <Icono nombre={resultado.ok ? "hecho" : "alerta"} clase={["mt-px", resultado.ok && "text-estado-cobrada"].filter(Boolean).join(" ")} />
      <span class="min-w-0">{resultado.texto}</span>
    </p>
  {/if}

  {#if informe && informe.datos.clave_incorrecta + informe.datos.ilegibles > 0}
    {@const fallidos = informe.datos.ficheros.filter((f) => f.situacion === "clave_incorrecta" || f.situacion === "ilegible")}
    <section class="u-tarjeta flex flex-col gap-2" data-tutorial="certificados-informe">
      <div class="flex items-start gap-3">
        <div class="min-w-0 flex-1">
          <h2 class="u-titulo">Carpeta {informe.carpeta}: faltan {fallidos.length} por importar</h2>
          <p class="u-texto">{textoInforme(informe.datos)}. Los que tienen otra contraseña se importan escribiendo la suya.</p>
        </div>
        <button type="button" class="boton boton-secundario shrink-0" onclick={() => (informe = null)}>Cerrar</button>
      </div>
      <ul class="max-h-44 divide-y divide-borde/60 overflow-y-auto rounded-md border border-borde text-[13px]">
        {#each fallidos as f (f.ruta)}
          <li class="flex items-center gap-3 px-3 py-1.5">
            <span class="min-w-0 flex-1 truncate" title={f.ruta}>{nombreDeFichero(f.ruta)}</span>
            {#if f.situacion === "clave_incorrecta"}
              <span class="text-texto-2">Otra contraseña</span>
              <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={() => (peticion = { tipo: "importar", ruta: f.ruta })}>
                Escribir su contraseña…
              </button>
            {:else}
              <span class="text-peligro" title={f.motivo ?? ""}>No se puede leer</span>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if certificados.length > 0}
    <section class="u-tarjeta flex flex-col gap-3" aria-label="Buscar y filtrar">
      <div class="flex flex-wrap items-center gap-3">
        <div class="relative min-w-64 flex-1" data-tutorial="certificados-buscar">
          <Icono nombre="buscar" clase="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-texto-2" />
          <input
            bind:value={texto}
            onkeydown={teclaBuscador}
            type="text"
            aria-label="Buscar certificado por titular, NIF, entidad, emisor o número de serie"
            placeholder="Buscar por titular, NIF, entidad, emisor o nº de serie…"
            autocomplete="off"
            spellcheck="false"
            class="entrada pl-9"
          />
        </div>
        <span class="text-[12px] whitespace-nowrap text-texto-2" aria-live="polite" data-tutorial="certificados-contador">
          {visibles.length} de {certificados.length}
        </span>
        {#if hayFiltro}
          <button type="button" class="boton boton-secundario" onclick={quitarFiltros}>Quitar filtros</button>
        {/if}
        {#if opcionesBloque.length > 0}
          <div data-tutorial="certificados-bloque">
            <MenuAcciones id="certificados-bloque" etiqueta="Sobre los {visibles.length} que se ven" opciones={opcionesBloque} />
          </div>
        {/if}
      </div>
      <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
        <div data-tutorial="certificados-filtros">
          <Segmentado etiqueta="Filtrar certificados" opciones={opcionesFiltro} bind:valor={filtro} />
        </div>
        {#if sesion.empresa}
          <div class="flex flex-wrap items-center gap-x-4 gap-y-1" data-tutorial="certificados-empresa">
            <Casilla id="certificados-solo-empresa" etiqueta="Solo los de esta empresa" bind:checked={soloEmpresa} />
            {#if unicoDelNif}
              {#if unicoDelNif.huella === enUso}
                <span class="text-[12px] text-texto-2">Ya usa el único que coincide con su NIF.</span>
              {:else if cumpleFiltro(unicoDelNif, "vigentes")}
                <button type="button" class="boton boton-primario" disabled={ocupado} onclick={() => usarEnEmpresa(unicoDelNif)}
                  title="Certificado de {unicoDelNif.titular}" data-tutorial="certificados-usar-nif">
                  <Icono nombre="hecho" /> Usar el que coincide con el NIF
                </button>
              {:else}
                <span class="text-[12px] text-peligro">El único que coincide con su NIF está caducado o aún no vale.</span>
              {/if}
            {:else if delNif.length > 1}
              <span class="text-[12px] text-texto-2">{delNif.length} coinciden con su NIF: elige uno.</span>
            {:else}
              <span class="text-[12px] text-texto-2">Ninguno coincide con su NIF ({sesion.empresa.nif}).</span>
            {/if}
          </div>
        {/if}
      </div>
    </section>
  {/if}

  <section class="u-tarjeta p-0!" data-tutorial="certificados-lista">
    <!-- Alto limitado: con cientos de filas, el detalle del certificado elegido sigue a la vista debajo. -->
    <div class="max-h-80 overflow-y-auto rounded-lg">
      <table class="u-listado cabecera-fija" role="grid" aria-label="Certificados" tabindex="0" onkeydown={teclaTabla}
        aria-activedescendant={actual ? `certificado-${actual.huella}` : undefined}>
        <colgroup><col /><col class="w-56" /><col class="w-32" /><col class="w-40" /><col class="w-28" /><col class="w-28" /><col class="w-16" /></colgroup>
        <thead>
          <tr>
            <th aria-sort={sentido("titular")}>
              <button type="button" class="orden" onclick={() => ordenarPor("titular")} data-tutorial="certificados-orden">
                Titular {#if orden?.columna === "titular"}<span aria-hidden="true">{orden.descendente ? "↓" : "↑"}</span>{/if}
              </button>
            </th>
            <th>NIF</th>
            <th aria-sort={sentido("caducidad")}>
              <button type="button" class="orden" onclick={() => ordenarPor("caducidad")}>
                Válido hasta {#if orden?.columna === "caducidad"}<span aria-hidden="true">{orden.descendente ? "↓" : "↑"}</span>{/if}
              </button>
            </th>
            <th aria-sort={sentido("estado")}>
              <button type="button" class="orden" onclick={() => ordenarPor("estado")}>
                Estado {#if orden?.columna === "estado"}<span aria-hidden="true">{orden.descendente ? "↓" : "↑"}</span>{/if}
              </button>
            </th>
            <th>Contraseña</th>
            <th>Empresa</th>
            <th>Usos</th>
          </tr>
        </thead>
        <tbody>
          {#each visibles as c (c.huella)}
            <tr id="certificado-{c.huella}" aria-selected={c.huella === seleccionada} onclick={() => (seleccionada = c.huella)}>
              <td title={c.entidad ? `${c.titular} · ${c.entidad}` : c.titular}>
                {c.titular}{#if c.entidad}<span class="text-texto-2"> · {c.entidad}</span>{/if}
              </td>
              <td class="tabular-nums">{nif(c)}</td>
              <td class="tabular-nums">{formatearFecha(c.valido_hasta)}</td>
              <td>
                <span class="estado" style:--color={COLOR[c.estado.tipo]}><span class="punto" aria-hidden="true"></span>{textoEstado(c.estado)}</span>
              </td>
              <td class="text-texto-2">{c.clave_guardada ? "Recordada" : "Se pide"}</td>
              <td>
                {#if c.huella === enUso}<span class="font-medium text-acento">En uso</span>{:else if deLaEmpresa.has(c.huella)}<span class="text-texto-2">Es su titular</span>{/if}
              </td>
              <td class="tabular-nums text-texto-2">{usosListos ? ((usos.get(c.huella)?.length ?? 0) || "—") : "…"}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if certificados.length === 0}
        <p class="border-t border-borde px-4 py-8 text-center text-[13px] text-texto-2">
          Todavía no hay certificados. Importa el fichero .p12 o .pfx que exportaste del navegador o de la FNMT.
        </p>
      {:else if visibles.length === 0}
        <p class="border-t border-borde px-4 py-8 text-center text-[13px] text-texto-2">Ningún certificado cumple lo que has buscado.</p>
      {/if}
    </div>
  </section>

  {#if actual}
    <section class="u-tarjeta flex flex-col gap-3" data-tutorial="certificados-detalle">
      <dl class="grid grid-cols-[9rem_1fr] gap-y-1 text-[13px]">
        <dt class="text-texto-2">Emitido por</dt><dd>{actual.emisor}</dd>
        <dt class="text-texto-2">Válido</dt><dd class="tabular-nums">del {formatearFecha(actual.valido_desde)} al {formatearFecha(actual.valido_hasta)}</dd>
        <dt class="text-texto-2">Número de serie</dt><dd class="tabular-nums">{actual.numero_serie}</dd>
        <dt class="text-texto-2">Huella SHA-256</dt><dd class="truncate font-mono text-[12px]" title={actual.huella}>{actual.huella}</dd>
        <dt class="text-texto-2">Usado por</dt>
        <dd data-tutorial="certificados-usos">
          {#if !usosListos}
            <span class="text-texto-2">Calculando…</span>
          {:else if usosDeActual.length === 0}
            <span class="text-texto-2">Ninguna empresa lo tiene elegido.</span>
          {:else}
            <p>{usosDeActual.length === 1 ? "1 empresa" : `${usosDeActual.length} empresas`}</p>
            <ul class="mt-1 flex max-h-24 flex-wrap gap-1 overflow-y-auto">
              {#each usosDeActual as e (e.codigo)}
                <li class="rounded border border-borde bg-fondo px-2 py-0.5 text-[12px]" title="{e.nombre} · {e.nif}">{e.nombre} <span class="text-texto-2">({e.codigo})</span></li>
              {/each}
            </ul>
          {/if}
          <button type="button" class="mt-1 text-[12px] text-acento hover:underline" disabled={!usosListos} onclick={recalcularUsos}>Recalcular</button>
        </dd>
      </dl>
      {#if !actual.autenticacion_cliente}
        <p class="flex items-start gap-2 text-[13px] text-peligro"><Icono nombre="alerta" clase="mt-px" />Este certificado no admite autenticación de cliente: la AEAT no lo aceptará.</p>
      {/if}
      {#if sesion.empresa && actual.huella === enUso && !deLaEmpresa.has(actual.huella)}
        <p class="flex items-start gap-2 text-[13px] text-texto-2">
          <Icono nombre="alerta" clase="mt-px" />
          El titular no es {sesion.empresa.nombre} ({sesion.empresa.nif}): solo sirve si presentas como colaborador social o con apoderamiento.
        </p>
      {/if}
      <div class="flex flex-wrap gap-2" data-tutorial="certificados-acciones">
        {#if sesion.empresa}
          {#if actual.huella === enUso}
            <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={() => usarEnEmpresa(null)}>
              <Icono nombre="cerrar" /> Dejar de usar en {sesion.empresa.nombre}
            </button>
          {:else}
            <button type="button" class="boton boton-primario" disabled={ocupado} onclick={() => usarEnEmpresa(actual)} data-tutorial="certificados-usar">
              <Icono nombre="hecho" /> Usar en {sesion.empresa.nombre}
            </button>
          {/if}
        {/if}
        <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={() => comprobar(actual)} data-tutorial="certificados-comprobar">
          <Icono nombre="candado" /> Comprobar
        </button>
        {#if actual.clave_guardada}
          <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={() => olvidarClave(actual)}>Olvidar la contraseña</button>
        {:else if llavero}
          <button type="button" class="boton boton-secundario" disabled={ocupado} onclick={() => (peticion = { tipo: "recordar", certificado: actual })}>
            Recordar la contraseña…
          </button>
        {/if}
        <button type="button" class="boton boton-secundario ml-auto" disabled={ocupado} onclick={() => (aEliminar = actual)} data-tutorial="certificados-eliminar">
          <Icono nombre="borrar" /> Eliminar…
        </button>
      </div>
    </section>
  {/if}
</div>

{#if peticion}
  <DialogoClaveCertificado
    titulo={peticion.tipo === "importar" ? "Importar certificado" : peticion.tipo === "carpeta" ? "Importar una carpeta" : peticion.tipo === "comprobar" ? "Comprobar certificado" : "Recordar la contraseña"}
    descripcion={peticion.tipo === "importar"
      ? nombreDeFichero(peticion.ruta)
      : peticion.tipo === "carpeta"
        ? `Carpeta ${nombreDeFichero(peticion.ruta)}: se prueba esta contraseña con todos sus certificados`
        : peticion.certificado.titular}
    textoAceptar={peticion.tipo === "importar" || peticion.tipo === "carpeta" ? "Importar" : peticion.tipo === "comprobar" ? "Comprobar" : "Recordar"}
    ofrecerRecordar={llavero && (peticion.tipo === "importar" || peticion.tipo === "carpeta")}
    onaceptar={aceptarClave}
    oncerrar={() => (peticion = null)}
  />
{/if}

{#if aEliminar}
  <Confirmacion
    titulo="¿Eliminar el certificado de {aEliminar.titular}?"
    mensaje="Se quita del almacén de Factora y se olvida su contraseña. Tu fichero .p12 original no se toca.{textoEmpresasAfectadas([aEliminar])}"
    textoConfirmar={ocupado ? "Eliminando…" : "Eliminar"}
    {ocupado}
    onconfirmar={eliminar}
    oncancelar={() => (aEliminar = null)}
  />
{/if}

{#if aEliminarVarios}
  <Confirmacion
    titulo={aEliminarVarios.length === 1 ? "¿Eliminar 1 certificado?" : `¿Eliminar ${aEliminarVarios.length} certificados?`}
    mensaje="Se quitan del almacén de Factora y se olvidan sus contraseñas. Tus ficheros .p12 originales no se tocan.{textoEmpresasAfectadas(aEliminarVarios)}"
    textoConfirmar={ocupado ? "Eliminando…" : `Eliminar ${aEliminarVarios.length}`}
    {ocupado}
    onconfirmar={eliminarVarios}
    oncancelar={() => (aEliminarVarios = null)}
  />
{/if}

<style>
  .estado {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    height: 1.375rem;
    padding: 0 0.5rem;
    border-radius: 999px;
    background: color-mix(in srgb, var(--color) 13%, transparent);
    font-size: 12px;
  }
  .punto {
    width: 0.4375rem;
    height: 0.4375rem;
    border-radius: 999px;
    background: var(--color);
  }
  /* La cabecera se queda arriba mientras se recorren cientos de filas. */
  .cabecera-fija :global(th) {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--superficie);
  }
  .orden {
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    color: inherit;
    cursor: default;
  }
  .orden:hover {
    color: var(--texto);
  }
</style>
