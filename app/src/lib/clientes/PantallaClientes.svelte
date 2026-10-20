<script lang="ts">
  import * as api from "../api";
  import type { Cliente } from "../tipos";
  import Fichero from "../componentes/Fichero.svelte";
  import MenuAcciones from "../componentes/MenuAcciones.svelte";
  import DialogoAgentesRuta from "../edicion/DialogoAgentesRuta.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import EditorCliente from "./EditorCliente.svelte";
  import { tutorialClientes } from "./tutorial";

  const COLUMNAS = [
    { etiqueta: "Código", ancho: "w-24" },
    { etiqueta: "Nombre" },
    { etiqueta: "NIF", ancho: "w-32" },
    { etiqueta: "Población", ancho: "w-44" },
    { etiqueta: "Ruta", ancho: "w-28" },
    { etiqueta: "Teléfono", ancho: "w-32" },
    { etiqueta: "Email", ancho: "w-56" },
  ];

  usarTutorial(tutorialClientes);

  let fichero = $state<ReturnType<typeof Fichero<Cliente>>>();
  let menu = $state<ReturnType<typeof MenuAcciones>>();
  let dialogo = $state<"agentes" | null>(null);

  async function cerrarDialogo(resultado?: string) {
    dialogo = null;
    if (resultado) {
      fichero?.avisar(resultado);
      await fichero?.recargar();
    }
    fichero?.enfocar();
  }
</script>

<Fichero
  bind:this={fichero}
  prefijo="cliente"
  titulo="Clientes"
  singular="cliente"
  textoNuevo="Nuevo cliente"
  icono="clientes"
  textoBusqueda="Buscar por código, nombre, nombre fiscal o NIF"
  columnas={COLUMNAS}
  vacio={{ titulo: "Todavía no hay clientes", texto: "Da de alta el primero para empezar a hacer presupuestos y facturas." }}
  cargar={(filtro) => api.clientes.listar(filtro)}
  borrar={(c) => api.clientes.borrar(c.id)}
  describir={(c) => `${c.codigo} · ${c.nombre}`}
  bloqueado={dialogo !== null}
  atajosExtra={[{ teclas: ["Alt+E"], accion: "Editar en bloque" }]}
  onteclado={(e) => {
    if (e.altKey && e.key.toLowerCase() === "e") {
      menu?.abrir();
      return true;
    }
    return false;
  }}
>
  {#snippet acciones()}
    <MenuAcciones
      bind:this={menu}
      id="menu-editar-clientes"
      etiqueta="Editar en bloque"
      atajo="Alt+E"
      opciones={[
        {
          etiqueta: "Asignar agentes por rutas…",
          descripcion: "Pone un agente a todos los clientes de una ruta.",
          accion: () => (dialogo = "agentes"),
        },
      ]}
    />
  {/snippet}
  {#snippet fila(cliente: Cliente)}
    <td class="tabular-nums text-texto-2">{cliente.codigo}</td>
    <td>
      <span class="font-medium">{cliente.nombre}</span>
      {#if cliente.nombre_fiscal && cliente.nombre_fiscal !== cliente.nombre}
        <span class="ml-1.5 text-texto-2">{cliente.nombre_fiscal}</span>
      {/if}
    </td>
    <td class="tabular-nums">{cliente.nif}</td>
    <td>{cliente.poblacion}</td>
    <td>{cliente.ruta}</td>
    <td class="tabular-nums">{cliente.telefono}</td>
    <td class="text-texto-2">{cliente.email}</td>
  {/snippet}
  {#snippet editor({ id, onguardado, oncerrar })}
    <EditorCliente {id} {onguardado} {oncerrar} />
  {/snippet}
</Fichero>

{#if dialogo === "agentes"}
  <DialogoAgentesRuta oncerrar={cerrarDialogo} />
{/if}
