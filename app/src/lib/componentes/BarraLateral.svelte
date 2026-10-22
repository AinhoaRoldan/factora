<script lang="ts">
  import Icono, { type NombreIcono } from "./Icono.svelte";
  import { tema, type PreferenciaTema } from "../tema.svelte";
  import { calculadora } from "../calculadora/calculadora.svelte";
  import { sesion } from "../sesion.svelte";
  import { cambioEmpresa } from "../empresas/cambio.svelte";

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
    { id: "presupuestos", nombre: "Presupuestos", icono: "presupuestos", disponible: true },
    { id: "albaranes", nombre: "Albaranes", icono: "albaranes", disponible: true },
    { id: "facturas", nombre: "Facturas", icono: "facturas", disponible: true },
    { id: "mostrador", nombre: "Mostrador", icono: "mostrador", disponible: true },
    { id: "gastos", nombre: "Gastos", icono: "gastos", disponible: true },
    { id: "pedidos", nombre: "Pedidos a proveedor", icono: "pedidos", disponible: true },
    { id: "contabilidad", nombre: "Contabilidad", icono: "contabilidad", disponible: true },
    { id: "bancos", nombre: "Bancos", icono: "bancos", disponible: true },
    { id: "utilidades", nombre: "Utilidades", icono: "utilidades", disponible: true },
    { id: "configuracion", nombre: "Configuración", icono: "configuracion", disponible: true },
    { id: "listados", nombre: "Listados", icono: "informes", disponible: true },
    { id: "estadistica", nombre: "Estadística", icono: "estadistica", disponible: true },
    { id: "correo", nombre: "Correo", icono: "correo", disponible: true },
    { id: "verifactu", nombre: "Veri*factu", icono: "verifactu", disponible: true },
    { id: "formatos", nombre: "Editor de formatos", icono: "formatos", disponible: true },
    { id: "recibos", nombre: "Recibos y remesas", icono: "recibos", disponible: true },
    { id: "etiquetas", nombre: "Etiquetas", icono: "etiquetas", disponible: true },
    { id: "variantes", nombre: "Tallas y colores", icono: "tallas", disponible: true },
    { id: "trazabilidad", nombre: "Trazabilidad", icono: "lotes", disponible: true },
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

  {#if sesion.empresa}
    <div class="mx-2 mb-1 flex items-center gap-2 rounded-md border border-borde bg-fondo px-2.5 py-2">
      <a href="#empresa" class="min-w-0 flex-1" title="Datos de la empresa" aria-current={activo === "empresa" ? "page" : undefined}>
        <span class="block truncate text-[13px] font-semibold">{sesion.empresa.nombre}</span>
        <span class="block text-[11px] text-texto-2 tabular-nums">{sesion.empresa.codigo} · Ejercicio {sesion.empresa.ejercicio}</span>
      </a>
      <button
        type="button"
        class="grid size-7 shrink-0 place-items-center rounded text-texto-2 hover:bg-superficie hover:text-texto"
        title="Cambiar de empresa (Ctrl+K)"
        aria-label="Cambiar de empresa"
        onclick={() => cambioEmpresa.abrir()}
      >
        <Icono nombre="cambiar" tamano={15} />
      </button>
    </div>
  {/if}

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

  <div class="border-t border-borde px-2 pt-2">
    <a
      href="#empresa"
      aria-current={activo === "empresa" ? "page" : undefined}
      class={[
        "flex h-8 items-center gap-2.5 rounded-md px-2.5 text-[13px] font-medium",
        activo === "empresa" ? "bg-acento-suave text-texto" : "text-texto-2 hover:bg-fondo hover:text-texto",
      ]}
    >
      <Icono nombre="empresa" clase={activo === "empresa" ? "text-acento" : ""} />
      Datos de la empresa
    </a>
  </div>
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
