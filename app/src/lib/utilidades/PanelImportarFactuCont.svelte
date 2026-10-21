<script lang="ts">
  import { navegacion } from "../navegacion.svelte";
  import { sesion } from "../sesion.svelte";
  import AsistenteImportacion from "../importacion/AsistenteImportacion.svelte";
  import Icono from "../componentes/Icono.svelte";

  // Ficheros › Importar datos: desde FactuCont a una empresa nueva (la abierta no se toca).

  async function abrir(codigo: string) {
    await sesion.abrir(codigo);
    navegacion.ir("facturas");
  }
</script>

<div class="flex max-w-4xl flex-col gap-4">
  <section class="u-tarjeta flex items-center gap-4">
    <div class="grid size-10 shrink-0 place-items-center rounded-full bg-acento-suave text-acento"><Icono nombre="importar" tamano={20} /></div>
    <div class="min-w-0">
      <h2 class="u-titulo">Importar desde FactuCont</h2>
      <p class="u-texto">
        Crea una empresa nueva con los datos de una empresa de FactuCont 5. La empresa abierta ahora no cambia.
      </p>
    </div>
  </section>
  <section class="u-tarjeta" data-tutorial="utilidades-importar">
    <AsistenteImportacion onabrir={abrir} />
  </section>
</div>
