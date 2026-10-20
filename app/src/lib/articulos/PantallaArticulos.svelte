<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { formatear, porcentaje } from "../decimal";
  import type { Articulo } from "../tipos";
  import Casilla from "../componentes/Casilla.svelte";
  import Fichero from "../componentes/Fichero.svelte";
  import MenuAcciones from "../componentes/MenuAcciones.svelte";
  import Selector from "../componentes/Selector.svelte";
  import DialogoComisiones from "../edicion/DialogoComisiones.svelte";
  import DialogoExistenciasCero from "../edicion/DialogoExistenciasCero.svelte";
  import DialogoPrecios from "../edicion/DialogoPrecios.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import EditorArticulo from "./EditorArticulo.svelte";
  import { tutorialArticulos } from "./tutorial";

  const COLUMNAS = [
    { etiqueta: "Código", ancho: "w-28" },
    { etiqueta: "Descripción" },
    { etiqueta: "Familia", ancho: "w-36" },
    { etiqueta: "Compra", ancho: "w-28", derecha: true },
    { etiqueta: "Tarifa 1", ancho: "w-28", derecha: true },
    { etiqueta: "IVA", ancho: "w-20", derecha: true },
    { etiqueta: "Existencias", ancho: "w-28", derecha: true },
  ];

  usarTutorial(tutorialArticulos);

  let fichero = $state<ReturnType<typeof Fichero<Articulo>>>();
  let menu = $state<ReturnType<typeof MenuAcciones>>();
  let dialogo = $state<"precios" | "comisiones" | "existencias" | null>(null);
  let familias = $state<string[]>([]);
  let familia = $state<string | null>(null);
  let bajoMinimos = $state(false);

  const opcionesFamilia = $derived([
    { valor: null as string | null, etiqueta: "Todas las familias" },
    ...familias.map((f) => ({ valor: f as string | null, etiqueta: f })),
  ]);

  onMount(async () => {
    familias = await api.listas.obtener("familias");
  });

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
  prefijo="articulo"
  titulo="Artículos"
  singular="artículo"
  textoNuevo="Nuevo artículo"
  icono="articulos"
  textoBusqueda="Buscar por código, descripción, referencia o código de barras"
  columnas={COLUMNAS}
  vacio={{ titulo: "Todavía no hay artículos", texto: "Da de alta productos y servicios con sus precios para usarlos en los documentos." }}
  cargar={(texto) => api.articulos.listar({ texto, familia, proveedor_id: null, bajo_minimos: bajoMinimos })}
  borrar={(a) => api.articulos.borrar(a.id)}
  describir={(a) => `${a.codigo} · ${a.descripcion}`}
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
  {#snippet filtros()}
    <div class="w-48">
      <Selector id="articulos-familia" opciones={opcionesFamilia} bind:valor={familia} oncambio={() => fichero?.recargar()} />
    </div>
    <Casilla id="articulos-bajo-minimos" etiqueta="Bajo mínimos" bind:checked={bajoMinimos} oncambio={() => fichero?.recargar()} />
  {/snippet}
  {#snippet acciones()}
    <MenuAcciones
      bind:this={menu}
      id="menu-editar-articulos"
      etiqueta="Editar en bloque"
      atajo="Alt+E"
      opciones={[
        { etiqueta: "Modificar precios…", descripcion: "Sube o baja la compra o una tarifa.", accion: () => (dialogo = "precios") },
        { etiqueta: "Asignar comisiones…", descripcion: "Para la liquidación por artículos.", accion: () => (dialogo = "comisiones") },
        { etiqueta: "Poner existencias a cero…", descripcion: "Servicios y fabricación propia.", accion: () => (dialogo = "existencias") },
      ]}
    />
  {/snippet}
  {#snippet fila(articulo: Articulo)}
    {@const bajo = Number(articulo.existencias) < Number(articulo.existencias_minimas)}
    <td class="tabular-nums text-texto-2">{articulo.codigo}</td>
    <td class="font-medium">{articulo.descripcion}</td>
    <td class="text-texto-2">{articulo.familia}</td>
    <td class="derecha">{formatear(articulo.precio_compra, 2)}</td>
    <td class="derecha">{formatear(articulo.tarifas[0].precio, 2)}</td>
    <td class="derecha text-texto-2">{porcentaje(articulo.iva)}</td>
    <td class={["derecha", bajo && "font-semibold text-peligro"]} title={bajo ? `Bajo mínimos (mínimo ${formatear(articulo.existencias_minimas)})` : undefined}>
      {formatear(articulo.existencias)}
    </td>
  {/snippet}
  {#snippet editor({ id, onguardado, oncerrar })}
    <EditorArticulo {id} {onguardado} {oncerrar} />
  {/snippet}
</Fichero>

{#if dialogo === "precios"}
  <DialogoPrecios oncerrar={cerrarDialogo} />
{:else if dialogo === "comisiones"}
  <DialogoComisiones oncerrar={cerrarDialogo} />
{:else if dialogo === "existencias"}
  <DialogoExistenciasCero oncerrar={cerrarDialogo} />
{/if}
