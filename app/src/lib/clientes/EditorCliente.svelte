<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { mensajeError } from "../errores";
  import { ariaCampo, enfocarPrimerError, repartirErrores } from "../formulario";
  import { datosClienteVacios, type Agente, type CampoCliente, type Cliente, type DatosCliente } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import CampoDecimal from "../componentes/CampoDecimal.svelte";
  import CampoFecha from "../componentes/CampoFecha.svelte";
  import Casilla from "../componentes/Casilla.svelte";
  import PanelEditor from "../componentes/PanelEditor.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialEditorCliente } from "./tutorial";

  const TARIFAS = [1, 2, 3].map((n) => ({ valor: n, etiqueta: `Tarifa ${n}` }));

  /** `id` nulo = alta de un cliente nuevo. */
  let {
    id,
    onguardado,
    oncerrar,
  }: { id: number | null; onguardado: (cliente: Cliente) => void; oncerrar: () => void } = $props();

  usarTutorial(tutorialEditorCliente);

  let datos = $state<DatosCliente>(datosClienteVacios());
  let errores = $state<Partial<Record<CampoCliente, string>>>({});
  let errorGeneral = $state<string | null>(null);
  let cargando = $state(true);
  let guardando = $state(false);
  let agentes = $state<Agente[]>([]);
  let rutas = $state<string[]>([]);
  let formulario = $state<HTMLFormElement>();

  const opcionesAgente = $derived([
    { valor: null as number | null, etiqueta: "(sin agente)" },
    ...agentes.map((a) => ({ valor: a.id as number | null, etiqueta: `${a.codigo} · ${a.nombre}` })),
  ]);
  const opcionesRuta = $derived([
    { valor: "", etiqueta: "(sin ruta)" },
    ...[...new Set([...rutas, datos.ruta].filter(Boolean))].map((r) => ({ valor: r, etiqueta: r })),
  ]);

  onMount(async () => {
    try {
      const [listaAgentes, listaRutas] = await Promise.all([api.agentes.listar(""), api.listas.obtener("rutas")]);
      agentes = listaAgentes;
      rutas = listaRutas;
      if (id === null) {
        const codigo = await api.clientes.siguienteCodigo();
        if (!datos.codigo) datos.codigo = codigo;
      } else {
        const { id: _, ...guardados } = await api.clientes.obtener(id);
        datos = guardados;
      }
    } catch (e) {
      errorGeneral = mensajeError(e);
    } finally {
      cargando = false;
    }
    await tick();
    document.getElementById("cliente-nombre")?.focus();
  });

  function esCampo(campo: string): campo is CampoCliente {
    return campo in datos;
  }

  function limpiar(campo: CampoCliente) {
    if (errores[campo]) delete errores[campo];
  }

  const aria = (campo: CampoCliente, conAyuda = false) => ariaCampo("cliente", campo, errores[campo], conAyuda);

  /** Al elegir agente se propone su comisión (FactuCont, Clientes regla 14). */
  function cambiarAgente(agenteId: number | null) {
    limpiar("agente_id");
    const agente = agentes.find((a) => a.id === agenteId);
    if (agente) datos.comision = agente.comision;
  }

  async function guardar() {
    if (guardando || cargando) return;
    guardando = true;
    errores = {};
    errorGeneral = null;
    try {
      const enviados = $state.snapshot(datos);
      onguardado(id === null ? await api.clientes.crear(enviados) : await api.clientes.actualizar(id, enviados));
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
  titulo={id === null ? "Nuevo cliente" : "Editar cliente"}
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
      <Campo id="cliente-codigo" etiqueta="Código" error={errores.codigo} clase="col-span-2">
        <input id="cliente-codigo" class="entrada tabular-nums" maxlength="20" autocomplete="off" bind:value={datos.codigo} oninput={() => limpiar("codigo")} {...aria("codigo")} />
      </Campo>
      <Campo id="cliente-nombre" etiqueta="Nombre" error={errores.nombre} clase="col-span-4">
        <input id="cliente-nombre" class="entrada" autocomplete="off" bind:value={datos.nombre} oninput={() => limpiar("nombre")} {...aria("nombre")} />
      </Campo>
      <Campo
        id="cliente-nombre_fiscal"
        etiqueta="Nombre fiscal"
        error={errores.nombre_fiscal}
        ayuda="Razón social que figura en las facturas; si se deja vacío se usa el nombre."
        clase="col-span-6"
      >
        <input id="cliente-nombre_fiscal" class="entrada" autocomplete="off" bind:value={datos.nombre_fiscal} oninput={() => limpiar("nombre_fiscal")} {...aria("nombre_fiscal", true)} />
      </Campo>
      <Campo id="cliente-nif" etiqueta="NIF" error={errores.nif} clase="col-span-3">
        <input id="cliente-nif" class="entrada uppercase tabular-nums" maxlength="20" autocomplete="off" spellcheck="false" bind:value={datos.nif} oninput={() => limpiar("nif")} {...aria("nif")} />
      </Campo>
      <Campo id="cliente-pais" etiqueta="País" error={errores.pais} ayuda="Código ISO: ES, PT, FR…" clase="col-span-3">
        <input id="cliente-pais" class="entrada uppercase" maxlength="2" autocomplete="off" spellcheck="false" bind:value={datos.pais} oninput={() => limpiar("pais")} {...aria("pais", true)} />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Dirección</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="cliente-direccion" etiqueta="Dirección" error={errores.direccion} clase="col-span-6">
        <input id="cliente-direccion" class="entrada" autocomplete="off" bind:value={datos.direccion} oninput={() => limpiar("direccion")} {...aria("direccion")} />
      </Campo>
      <Campo id="cliente-codigo_postal" etiqueta="Código postal" error={errores.codigo_postal} clase="col-span-2">
        <input id="cliente-codigo_postal" class="entrada tabular-nums" maxlength="10" inputmode="numeric" autocomplete="off" bind:value={datos.codigo_postal} oninput={() => limpiar("codigo_postal")} {...aria("codigo_postal")} />
      </Campo>
      <Campo id="cliente-poblacion" etiqueta="Población" error={errores.poblacion} clase="col-span-4">
        <input id="cliente-poblacion" class="entrada" autocomplete="off" bind:value={datos.poblacion} oninput={() => limpiar("poblacion")} {...aria("poblacion")} />
      </Campo>
      <Campo id="cliente-provincia" etiqueta="Provincia" error={errores.provincia} clase="col-span-4">
        <input id="cliente-provincia" class="entrada" autocomplete="off" bind:value={datos.provincia} oninput={() => limpiar("provincia")} {...aria("provincia")} />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Contacto</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="cliente-telefono" etiqueta="Teléfono" error={errores.telefono} clase="col-span-2">
        <input id="cliente-telefono" class="entrada" type="tel" autocomplete="off" bind:value={datos.telefono} oninput={() => limpiar("telefono")} {...aria("telefono")} />
      </Campo>
      <Campo id="cliente-email" etiqueta="Correo electrónico" error={errores.email} clase="col-span-4">
        <input id="cliente-email" class="entrada" type="email" autocomplete="off" spellcheck="false" bind:value={datos.email} oninput={() => limpiar("email")} {...aria("email")} />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Condiciones</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <div class="col-span-2 flex flex-col gap-3">
        <Campo id="cliente-tarifa" etiqueta="Tarifa" error={errores.tarifa}>
          <Selector
            id="cliente-tarifa"
            opciones={TARIFAS}
            bind:valor={datos.tarifa}
            invalido={Boolean(errores.tarifa)}
            describedby={aria("tarifa")["aria-describedby"]}
            oncambio={() => limpiar("tarifa")}
          />
        </Campo>
        <Campo id="cliente-descuento" etiqueta="Descuento habitual" error={errores.descuento}>
          <CampoDecimal
            id="cliente-descuento"
            bind:valor={datos.descuento}
            sufijo="%"
            invalido={Boolean(errores.descuento)}
            describedby={aria("descuento")["aria-describedby"]}
            oncambio={() => limpiar("descuento")}
          />
        </Campo>
      </div>
      <div class="col-span-4 flex flex-col gap-2.5 pt-1">
        <Casilla
          id="cliente-recargo_equivalencia"
          etiqueta="Recargo de equivalencia"
          descripcion="Comerciante minorista sujeto a recargo."
          error={errores.recargo_equivalencia}
          bind:checked={datos.recargo_equivalencia}
          oncambio={() => limpiar("recargo_equivalencia")}
        />
        <Casilla
          id="cliente-retiene"
          etiqueta="Retiene IRPF"
          descripcion="El cliente practica retención en sus pagos."
          error={errores.retiene}
          bind:checked={datos.retiene}
          oncambio={() => limpiar("retiene")}
        />
        <Casilla
          id="cliente-exento_iva"
          etiqueta="Exento de IVA"
          error={errores.exento_iva}
          bind:checked={datos.exento_iva}
          oncambio={() => {
            limpiar("exento_iva");
            limpiar("recargo_equivalencia");
          }}
        />
      </div>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Datos comerciales</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="cliente-agente_id" etiqueta="Agente" error={errores.agente_id} clase="col-span-4">
        <Selector
          id="cliente-agente_id"
          opciones={opcionesAgente}
          bind:valor={datos.agente_id}
          invalido={Boolean(errores.agente_id)}
          describedby={aria("agente_id")["aria-describedby"]}
          oncambio={cambiarAgente}
        />
      </Campo>
      <Campo id="cliente-comision" etiqueta="Comisión" error={errores.comision} ayuda="Se propone la del agente." clase="col-span-2">
        <CampoDecimal
          id="cliente-comision"
          bind:valor={datos.comision}
          sufijo="%"
          invalido={Boolean(errores.comision)}
          describedby={aria("comision", true)["aria-describedby"]}
          oncambio={() => limpiar("comision")}
        />
      </Campo>
      <Campo id="cliente-ruta" etiqueta="Ruta" error={errores.ruta} ayuda="Las rutas se definen en Listas." clase="col-span-4">
        <Selector
          id="cliente-ruta"
          opciones={opcionesRuta}
          bind:valor={datos.ruta}
          invalido={Boolean(errores.ruta)}
          describedby={aria("ruta", true)["aria-describedby"]}
          oncambio={() => limpiar("ruta")}
        />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Domiciliación SEPA</legend>
    <div class="grid grid-cols-6 gap-x-3 gap-y-3">
      <Campo id="cliente-iban" etiqueta="IBAN" error={errores.iban} ayuda="Cuenta donde se cargan los recibos domiciliados." clase="col-span-4">
        <input id="cliente-iban" class="entrada uppercase tabular-nums" maxlength="42" autocomplete="off" spellcheck="false" bind:value={datos.iban} oninput={() => limpiar("iban")} {...aria("iban", true)} />
      </Campo>
      <Campo id="cliente-bic" etiqueta="BIC" error={errores.bic} clase="col-span-2">
        <input id="cliente-bic" class="entrada uppercase" maxlength="11" autocomplete="off" spellcheck="false" bind:value={datos.bic} oninput={() => limpiar("bic")} {...aria("bic")} />
      </Campo>
      <Campo id="cliente-mandato_referencia" etiqueta="Referencia del mandato" error={errores.mandato_referencia} clase="col-span-4">
        <input id="cliente-mandato_referencia" class="entrada" maxlength="35" autocomplete="off" spellcheck="false" bind:value={datos.mandato_referencia} oninput={() => limpiar("mandato_referencia")} {...aria("mandato_referencia")} />
      </Campo>
      <Campo id="cliente-mandato_fecha" etiqueta="Fecha de firma" error={errores.mandato_fecha} clase="col-span-2">
        <CampoFecha id="cliente-mandato_fecha" opcional bind:valor={datos.mandato_fecha} invalido={Boolean(errores.mandato_fecha)} describedby={aria("mandato_fecha")["aria-describedby"]} oncambio={() => limpiar("mandato_fecha")} />
      </Campo>
    </div>
  </fieldset>

  <fieldset class="seccion">
    <legend>Notas</legend>
    <Campo id="cliente-notas" etiqueta="Observaciones internas" error={errores.notas}>
      <textarea id="cliente-notas" class="entrada" rows="3" bind:value={datos.notas} oninput={() => limpiar("notas")} {...aria("notas")}></textarea>
    </Campo>
  </fieldset>
</PanelEditor>
