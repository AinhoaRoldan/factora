<script lang="ts">
  import * as api from "../api";
  import { porcentaje } from "../decimal";
  import type { Proveedor } from "../tipos";
  import Fichero from "../componentes/Fichero.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import EditorProveedor from "./EditorProveedor.svelte";
  import { tutorialProveedores } from "./tutorial";

  usarTutorial(tutorialProveedores);

  const COLUMNAS = [
    { etiqueta: "Código", ancho: "w-24" },
    { etiqueta: "Nombre" },
    { etiqueta: "NIF", ancho: "w-32" },
    { etiqueta: "Población", ancho: "w-44" },
    { etiqueta: "Teléfono", ancho: "w-32" },
    { etiqueta: "Retención", ancho: "w-24", derecha: true },
  ];
</script>

<Fichero
  prefijo="proveedor"
  titulo="Proveedores"
  singular="proveedor"
  textoNuevo="Nuevo proveedor"
  icono="proveedores"
  textoBusqueda="Buscar por código, nombre, nombre fiscal o NIF"
  columnas={COLUMNAS}
  vacio={{ titulo: "Todavía no hay proveedores", texto: "Da de alta los proveedores para registrar sus facturas y pedidos." }}
  cargar={(filtro) => api.proveedores.listar(filtro)}
  borrar={(p) => api.proveedores.borrar(p.id)}
  describir={(p) => `${p.codigo} · ${p.nombre}`}
>
  {#snippet fila(proveedor: Proveedor)}
    <td class="tabular-nums text-texto-2">{proveedor.codigo}</td>
    <td>
      <span class="font-medium">{proveedor.nombre}</span>
      {#if proveedor.nombre_fiscal && proveedor.nombre_fiscal !== proveedor.nombre}
        <span class="ml-1.5 text-texto-2">{proveedor.nombre_fiscal}</span>
      {/if}
    </td>
    <td class="tabular-nums">{proveedor.nif}</td>
    <td>{proveedor.poblacion}</td>
    <td class="tabular-nums">{proveedor.telefono}</td>
    <td class="derecha text-texto-2">{Number(proveedor.retencion) ? porcentaje(proveedor.retencion) : ""}</td>
  {/snippet}
  {#snippet editor({ id, onguardado, oncerrar })}
    <EditorProveedor {id} {onguardado} {oncerrar} />
  {/snippet}
</Fichero>
