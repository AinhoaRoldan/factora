<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { elegirCertificado } from "../dialogos";
  import { mensajeError } from "../errores";
  import { formatearFecha } from "../numeros";
  import { sesion } from "../sesion.svelte";
  import type { Configuracion, EstadoCertificado, ResumenCertificado } from "../tipos";
  import Confirmacion from "../componentes/Confirmacion.svelte";
  import Icono from "../componentes/Icono.svelte";
  import DialogoClaveCertificado from "./DialogoClaveCertificado.svelte";

  // Almacén de certificados electrónicos, común a todas las empresas (una asesoría guarda los de
  // sus clientes), y elección del certificado de la empresa abierta.

  type Peticion =
    | { tipo: "importar"; ruta: string }
    | { tipo: "comprobar"; certificado: ResumenCertificado }
    | { tipo: "recordar"; certificado: ResumenCertificado };

  let certificados = $state<ResumenCertificado[]>([]);
  let deLaEmpresa = $state<Set<string>>(new Set());
  let configuracion = $state<Configuracion | null>(null);
  let llavero = $state(false);
  let seleccionada = $state<string | null>(null);
  let peticion = $state<Peticion | null>(null);
  let aEliminar = $state<ResumenCertificado | null>(null);
  let ocupado = $state(false);
  let resultado = $state<{ ok: boolean; texto: string } | null>(null);

  const actual = $derived(certificados.find((c) => c.huella === seleccionada) ?? null);
  const enUso = $derived(configuracion?.certificado ?? null);

  onMount(async () => {
    llavero = await api.certificados.llaveroDisponible().catch(() => false);
    await cargar();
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
  }

  async function importar() {
    const ruta = await elegirCertificado();
    if (ruta) peticion = { tipo: "importar", ruta };
  }

  async function aceptarClave(clave: string, recordar: boolean) {
    const p = peticion!;
    let texto: string;
    if (p.tipo === "importar") {
      const c = await api.certificados.importar(p.ruta, clave, recordar);
      seleccionada = c.huella;
      texto = `Importado el certificado de ${c.titular}.` + (c.estado.tipo === "caducado" ? " Está caducado: no se podrá usar." : "");
    } else if (p.tipo === "comprobar") {
      await api.certificados.comprobar(p.certificado.huella, clave);
      texto = `La contraseña es correcta y el certificado de ${p.certificado.titular} se puede usar hoy.`;
    } else {
      await api.certificados.recordarClave(p.certificado.huella, clave);
      texto = `La contraseña del certificado de ${p.certificado.titular} queda en el llavero del sistema.`;
    }
    peticion = null;
    resultado = { ok: true, texto };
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

  async function ejecutar(accion: () => Promise<string>) {
    if (ocupado) return;
    ocupado = true;
    try {
      resultado = { ok: true, texto: await accion() };
      await cargar();
    } catch (e) {
      resultado = { ok: false, texto: mensajeError(e) };
    } finally {
      ocupado = false;
    }
  }

  function teclaTabla(e: KeyboardEvent) {
    const i = certificados.findIndex((c) => c.huella === seleccionada);
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const j = Math.max(0, Math.min(certificados.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)));
      seleccionada = certificados[j]?.huella ?? null;
    } else if (e.key === "Delete" && actual) {
      e.preventDefault();
      aEliminar = actual;
    }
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

<div class="flex max-w-5xl flex-col gap-4">
  <section class="u-tarjeta flex items-center gap-4" data-tutorial="certificados-intro">
    <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="candado" tamano={20} /></div>
    <div class="min-w-0">
      <h2 class="u-titulo">Certificados electrónicos</h2>
      <p class="u-texto">
        Para enviar a la AEAT. Sirven para todas las empresas: cada una elige el suyo. El fichero se guarda cifrado con su contraseña
        y la contraseña, solo si lo pides, en el llavero del sistema{llavero ? "" : " (no hay llavero en este equipo: se pedirá cada vez)"}.
      </p>
    </div>
    <button type="button" class="boton boton-primario ml-auto shrink-0" disabled={ocupado} onclick={importar} data-tutorial="certificados-importar">
      <Icono nombre="importar" /> Importar…
    </button>
  </section>

  {#if resultado}
    <p role="status" class={["u-resultado", resultado.ok ? "u-ok" : "u-error"]}>
      <Icono nombre={resultado.ok ? "hecho" : "alerta"} clase={["mt-px", resultado.ok && "text-estado-cobrada"].filter(Boolean).join(" ")} />
      <span class="min-w-0">{resultado.texto}</span>
    </p>
  {/if}

  <section class="u-tarjeta p-0!" data-tutorial="certificados-lista">
    <div>
      <table class="u-listado" role="grid" aria-label="Certificados" tabindex="0" onkeydown={teclaTabla}
        aria-activedescendant={seleccionada ? `certificado-${seleccionada}` : undefined}>
        <colgroup><col /><col class="w-56" /><col class="w-32" /><col class="w-36" /><col class="w-28" /><col class="w-28" /></colgroup>
        <thead>
          <tr><th>Titular</th><th>NIF</th><th>Válido hasta</th><th>Estado</th><th>Contraseña</th><th>Empresa</th></tr>
        </thead>
        <tbody>
          {#each certificados as c (c.huella)}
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
            </tr>
          {/each}
        </tbody>
      </table>
      {#if certificados.length === 0}
        <p class="border-t border-borde px-4 py-8 text-center text-[13px] text-texto-2">
          Todavía no hay certificados. Importa el fichero .p12 o .pfx que exportaste del navegador o de la FNMT.
        </p>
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
    titulo={peticion.tipo === "importar" ? "Importar certificado" : peticion.tipo === "comprobar" ? "Comprobar certificado" : "Recordar la contraseña"}
    descripcion={peticion.tipo === "importar" ? (peticion.ruta.split(/[\\/]/).pop() ?? peticion.ruta) : peticion.certificado.titular}
    textoAceptar={peticion.tipo === "importar" ? "Importar" : peticion.tipo === "comprobar" ? "Comprobar" : "Recordar"}
    ofrecerRecordar={llavero && peticion.tipo === "importar"}
    onaceptar={aceptarClave}
    oncerrar={() => (peticion = null)}
  />
{/if}

{#if aEliminar}
  <Confirmacion
    titulo="¿Eliminar el certificado de {aEliminar.titular}?"
    mensaje="Se quita del almacén de Factora y se olvida su contraseña. Tu fichero .p12 original no se toca."
    textoConfirmar={ocupado ? "Eliminando…" : "Eliminar"}
    {ocupado}
    onconfirmar={eliminar}
    oncancelar={() => (aEliminar = null)}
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
</style>
