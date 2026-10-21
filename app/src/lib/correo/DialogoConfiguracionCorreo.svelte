<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { elegirCarpeta } from "../dialogos";
  import { mensajeError } from "../errores";
  import { repartirErrores } from "../formulario";
  import type { ConfiguracionCorreo, ModoEnvio, SeguridadCorreo } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Segmentado from "../componentes/Segmentado.svelte";
  import Selector from "../componentes/Selector.svelte";

  // Configurar el envío: por un servidor SMTP o dejando cada mensaje como fichero .eml en una
  // carpeta (para enviarlo con el programa de correo habitual). Remitente y firma comunes.

  let { onhecho, oncerrar }: { onhecho: () => void; oncerrar: () => void } = $props();

  type CampoConfig = keyof ConfiguracionCorreo;
  const CAMPOS: CampoConfig[] = ["modo", "servidor", "puerto", "seguridad", "usuario", "contrasena", "remitente_nombre", "remitente_email", "carpeta", "firma"];
  const esCampo = (c: string): c is CampoConfig => (CAMPOS as string[]).includes(c);

  let config = $state<ConfiguracionCorreo | null>(null);
  let puerto = $state("");
  let errores = $state<Partial<Record<CampoConfig, string>>>({});
  let general = $state<string | null>(null);
  let guardando = $state(false);

  onMount(async () => {
    try {
      config = await api.correo.configuracion();
      puerto = config.puerto ? String(config.puerto) : "";
    } catch (e) {
      general = mensajeError(e);
    }
  });

  const opcionesSeguridad: { valor: SeguridadCorreo; etiqueta: string }[] = [
    { valor: "start_tls", etiqueta: "STARTTLS (587)" },
    { valor: "tls", etiqueta: "TLS (465)" },
    { valor: "ninguna", etiqueta: "Sin cifrar (25)" },
  ];

  async function examinar() {
    const carpeta = await elegirCarpeta("Carpeta de los mensajes");
    if (carpeta && config) config.carpeta = carpeta;
  }

  async function guardar() {
    if (!config || guardando) return;
    guardando = true;
    try {
      await api.correo.configurar({ ...$state.snapshot(config), puerto: Number(puerto.replace(/\D/g, "")) || 0 });
      onhecho();
    } catch (e) {
      const r = repartirErrores(e, esCampo);
      errores = r.campos;
      general = r.general;
    } finally {
      guardando = false;
    }
  }

  function aria(campo: CampoConfig) {
    return { "aria-invalid": errores[campo] ? ("true" as const) : undefined, "aria-describedby": errores[campo] ? `correo-${campo}-mensaje` : undefined };
  }

  function teclado(e: KeyboardEvent) {
    if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      guardar();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div onkeydown={teclado}>
  <Dialogo titulo="Configuración del correo" descripcion="Cómo se envían los mensajes de la bandeja de salida." ancho={620} error={general} {oncerrar}>
    {#if config}
      <div class="grid grid-cols-6 gap-3">
        <div class="col-span-6 flex items-center gap-3" data-tutorial="correo-modo">
          <span class="text-[12px] font-medium text-texto-2">Envío</span>
          <Segmentado
            etiqueta="Modo de envío"
            opciones={[
              { valor: "smtp" as ModoEnvio, etiqueta: "Servidor SMTP" },
              { valor: "carpeta" as ModoEnvio, etiqueta: "Guardar en una carpeta" },
            ]}
            bind:valor={config.modo}
          />
        </div>
        {#if config.modo === "smtp"}
          <Campo id="correo-servidor" etiqueta="Servidor" error={errores.servidor} clase="col-span-4">
            <input id="correo-servidor" class="entrada" autocomplete="off" spellcheck="false" placeholder="smtp.ejemplo.es" bind:value={config.servidor} {...aria("servidor")} />
          </Campo>
          <Campo id="correo-puerto" etiqueta="Puerto" error={errores.puerto} clase="col-span-2">
            <input id="correo-puerto" class="entrada tabular-nums" inputmode="numeric" autocomplete="off" bind:value={puerto} {...aria("puerto")} />
          </Campo>
          <div class="col-span-2 flex flex-col gap-1">
            <span id="correo-seguridad-etiqueta" class="text-[12px] font-medium text-texto-2">Seguridad</span>
            <Selector id="correo-seguridad" opciones={opcionesSeguridad} bind:valor={config.seguridad} describedby="correo-seguridad-etiqueta" />
          </div>
          <Campo id="correo-usuario" etiqueta="Usuario" clase="col-span-2">
            <input id="correo-usuario" class="entrada" autocomplete="off" spellcheck="false" bind:value={config.usuario} />
          </Campo>
          <Campo id="correo-contrasena" etiqueta="Contraseña" clase="col-span-2">
            <input id="correo-contrasena" class="entrada" type="password" autocomplete="off" bind:value={config.contrasena} />
          </Campo>
        {:else}
          <Campo id="correo-carpeta" etiqueta="Carpeta" error={errores.carpeta} ayuda="Cada mensaje se guarda como fichero .eml." clase="col-span-6">
            <div class="flex gap-2">
              <input id="correo-carpeta" class="entrada" autocomplete="off" spellcheck="false" bind:value={config.carpeta} {...aria("carpeta")} />
              <button type="button" class="boton boton-secundario" onclick={examinar}><Icono nombre="carpeta" /> Examinar…</button>
            </div>
          </Campo>
        {/if}
        <Campo id="correo-remitente_nombre" etiqueta="Nombre del remitente" clase="col-span-3">
          <input id="correo-remitente_nombre" class="entrada" autocomplete="off" bind:value={config.remitente_nombre} />
        </Campo>
        <Campo id="correo-remitente_email" etiqueta="Correo del remitente" error={errores.remitente_email} clase="col-span-3">
          <input id="correo-remitente_email" class="entrada" autocomplete="off" spellcheck="false" bind:value={config.remitente_email} {...aria("remitente_email")} />
        </Campo>
        <Campo id="correo-firma" etiqueta="Firma" ayuda="Se añade al final de cada mensaje al enviarlo." clase="col-span-6">
          <textarea id="correo-firma" class="entrada" rows="4" bind:value={config.firma} aria-describedby="correo-firma-mensaje"></textarea>
        </Campo>
      </div>
    {/if}
    {#snippet pie()}
      <button type="button" class="boton boton-secundario" onclick={oncerrar}>Cancelar <kbd>Esc</kbd></button>
      <button type="button" class="boton boton-primario" disabled={!config || guardando} onclick={guardar}>
        Guardar <kbd>Ctrl+Intro</kbd>
      </button>
    {/snippet}
  </Dialogo>
</div>
