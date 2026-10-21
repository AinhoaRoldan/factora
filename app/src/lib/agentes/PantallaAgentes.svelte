<script lang="ts">
  import * as api from "../api";
  import { porcentaje } from "../decimal";
  import type { Agente } from "../tipos";
  import Fichero from "../componentes/Fichero.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import EditorAgente from "./EditorAgente.svelte";
  import { tutorialAgentes } from "./tutorial";

  usarTutorial(tutorialAgentes);

  const COLUMNAS = [
    { etiqueta: "Código", ancho: "w-24" },
    { etiqueta: "Nombre" },
    { etiqueta: "Comisión", ancho: "w-28", derecha: true },
    { etiqueta: "Rutas", ancho: "w-80" },
  ];
</script>

<Fichero
  prefijo="agente"
  titulo="Agentes y vendedores"
  singular="agente"
  textoNuevo="Nuevo agente"
  icono="agentes"
  textoBusqueda="Buscar por código o nombre"
  columnas={COLUMNAS}
  vacio={{ titulo: "Todavía no hay agentes", texto: "Los agentes cobran comisión de las facturas de sus clientes." }}
  cargar={(filtro) => api.agentes.listar(filtro)}
  borrar={(a) => api.agentes.borrar(a.id)}
  describir={(a) => `${a.codigo} · ${a.nombre}`}
>
  {#snippet fila(agente: Agente)}
    <td class="tabular-nums text-texto-2">{agente.codigo}</td>
    <td class="font-medium">{agente.nombre}</td>
    <td class="derecha">{porcentaje(agente.comision)}</td>
    <td class="text-texto-2">{agente.rutas.join(", ")}</td>
  {/snippet}
  {#snippet editor({ id, onguardado, oncerrar })}
    <EditorAgente {id} {onguardado} {oncerrar} />
  {/snippet}
</Fichero>
