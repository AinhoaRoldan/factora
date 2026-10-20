<script lang="ts">
  import Icono, { type NombreIcono } from "./Icono.svelte";
  import { tema, type PreferenciaTema } from "../tema.svelte";
  import { calculadora } from "../calculadora/calculadora.svelte";

  interface Modulo {
    id: string;
    nombre: string;
    icono: NombreIcono;
    disponible: boolean;
  }

  const modulos: Modulo[] = [
    { id: "clientes", nombre: "Clientes", icono: "clientes", disponible: true },
    { id: "articulos", nombre: "Artículos", icono: "articulos", disponible: true },
    { id: "proveedores", nombre: "Proveedores", icono: "proveedores", disponible: true },
    { id: "agentes", nombre: "Agentes", icono: "agentes", disponible: true },
    { id: "listas", nombre: "Listas", icono: "listas", disponible: true },
    { id: "presupuestos", nombre: "Presupuestos", icono: "presupuestos", disponible: false },
    { id: "albaranes", nombre: "Albaranes", icono: "albaranes", disponible: false },
    { id: "facturas", nombre: "Facturas", icono: "facturas", disponible: false },
    { id: "gastos", nombre: "Gastos", icono: "gastos", disponible: false },
    { id: "informes", nombre: "Informes", icono: "informes", disponible: false },
    { id: "contabilidad", nombre: "Contabilidad", icono: "contabilidad", disponible: true },
    { id: "bancos", nombre: "Bancos", icono: "bancos", disponible: true },
    { id: "utilidades", nombre: "Utilidades", icono: "utilidades", disponible: true },
    { id: "configuracion", nombre: "Configuración", icono: "configuracion", disponible: true },
  ];

  const temas: { valor: PreferenciaTema; nombre: string; icono: NombreIcono }[] = [
    { valor: "claro", nombre: "Claro", icono: "sol" },
    { valor: "oscuro", nombre: "Oscuro", icono: "luna" },
    { valor: "sistema", nombre: "Según el sistema", icono: "sistema" },
  ];

  let { activo }: { activo: string } = $props();
</script>

<aside class="flex w-56 shrink-0 flex-col border-r border-borde bg-superficie">
  <div class="flex h-14 items-center gap-2.5 px-4">
    <img src="/icon.svg" alt="" width="28" height="28" />
    <span class="text-[15px] font-semibold tracking-tight">Factora</span>
  </div>

  <nav aria-label="Módulos" class="flex-1 overflow-y-auto px-2 py-2">
    <ul class="flex flex-col gap-0.5">
      {#each modulos as modulo (modulo.id)}
        <li>
          {#if modulo.disponible}
            <a
              href="#{modulo.id}"
              aria-current={modulo.id === activo ? "page" : undefined}
              class={[
                "flex h-8 items-center gap-2.5 rounded-md px-2.5 text-[13px] font-medium",
                modulo.id === activo ? "bg-acento-suave text-texto" : "text-texto-2 hover:bg-fondo hover:text-texto",
              ]}
            >
              <Icono nombre={modulo.icono} clase={modulo.id === activo ? "text-acento" : ""} />
              {modulo.nombre}
            </a>
          {:else}
            <span
              aria-disabled="true"
              title="Próximamente"
              class="flex h-8 items-center gap-2.5 rounded-md px-2.5 text-[13px] text-texto-2"
            >
              <Icono nombre={modulo.icono} clase="opacity-60" />
              <span class="opacity-75">{modulo.nombre}</span>
              <span class="ml-auto text-[10px] uppercase tracking-wide opacity-75">Pronto</span>
            </span>
          {/if}
        </li>
      {/each}
    </ul>
  </nav>

  <div class="px-2 pb-2">
    <button
      type="button"
      aria-pressed={calculadora.abierta}
      title="Calculadora (F9)"
      onclick={() => (calculadora.abierta ? calculadora.cerrar() : calculadora.abrir())}
      class="flex h-8 w-full items-center gap-2.5 rounded-md px-2.5 text-[13px] font-medium text-texto-2 hover:bg-fondo hover:text-texto"
    >
      <Icono nombre="calculadora" />
      Calculadora
      <kbd class="ml-auto">F9</kbd>
    </button>
  </div>

  <div class="flex items-center gap-2 border-t border-borde px-4 py-3">
    <span id="tema-etiqueta" class="text-[12px] text-texto-2">Tema</span>
    <div
      role="group"
      aria-labelledby="tema-etiqueta"
      class="ml-auto flex rounded-md border border-borde bg-fondo p-0.5"
    >
      {#each temas as opcion (opcion.valor)}
        <button
          type="button"
          aria-pressed={tema.preferencia === opcion.valor}
          aria-label={opcion.nombre}
          title={opcion.nombre}
          onclick={() => tema.cambiar(opcion.valor)}
          class={[
            "grid h-6 w-8 place-items-center rounded",
            tema.preferencia === opcion.valor
              ? "bg-superficie text-acento shadow-sm ring-1 ring-borde"
              : "text-texto-2 hover:text-texto",
          ]}
        >
          <Icono nombre={opcion.icono} tamano={14} />
        </button>
      {/each}
    </div>
  </div>
</aside>
