<script lang="ts">
  import * as api from "../api";
  import { errorDe, mensajeError } from "../errores";
  import type { FormaPago, FormaPagoGuardada, Vencimiento } from "../tipos";
  import Campo from "../componentes/Campo.svelte";
  import Dialogo from "../componentes/Dialogo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Selector from "../componentes/Selector.svelte";
  import { usarTutorial } from "../tutorial/tutorial.svelte";
  import { tutorialFormaPago } from "./tutorial";

  usarTutorial(tutorialFormaPago);

  // Alta o modificación de una forma de pago: nombre y plazos. Sin plazos, Factora los deduce del
  // nombre como FactuCont («30/60/90» = a 1, 2 y 3 meses; «Contado» = en la fecha del documento).

  let { forma, oncerrar }: { forma: FormaPagoGuardada | null; oncerrar: (guardada?: FormaPagoGuardada) => void } = $props();

  const UNIDADES = [
    { valor: "dias" as const, etiqueta: "días" },
    { valor: "meses" as const, etiqueta: "meses" },
  ];

  /** Copia editable de la forma recibida (el diálogo se crea para una forma concreta). */
  function copia(): FormaPago {
    return forma ? { nombre: forma.nombre, vencimientos: forma.vencimientos.map((v) => ({ ...v })) } : { nombre: "", vencimientos: [] };
  }

  let datos = $state<FormaPago>(copia());
  let error = $state<string | null>(null);
  let errorNombre = $state<string | null>(null);
  let guardando = $state(false);

  function anadir() {
    const ultimo = datos.vencimientos.at(-1);
    datos.vencimientos.push(ultimo ? { unidad: ultimo.unidad, cantidad: ultimo.cantidad + (ultimo.unidad === "meses" ? 1 : 30) } : { unidad: "meses", cantidad: 1 });
  }

  function cantidad(v: Vencimiento, texto: string) {
    const n = Number.parseInt(texto, 10);
    v.cantidad = Number.isFinite(n) && n >= 0 ? n : 0;
  }

  async function guardar() {
    if (guardando) return;
    guardando = true;
    error = null;
    errorNombre = null;
    try {
      const enviada = $state.snapshot(datos);
      oncerrar(forma ? await api.formasPago.actualizar(forma.id, enviada) : await api.formasPago.crear(enviada));
    } catch (e) {
      const fallo = errorDe(e);
      if (fallo.tipo === "duplicado") errorNombre = "Ya hay otra forma de pago con ese nombre";
      else if (fallo.tipo === "validacion" && fallo.errores.every((c) => c.campo === "nombre")) errorNombre = fallo.errores[0].mensaje;
      else error = mensajeError(e);
    } finally {
      guardando = false;
    }
  }
</script>

<Dialogo titulo={forma ? "Editar forma de pago" : "Nueva forma de pago"} {error} oncerrar={() => oncerrar()}>
  <form
    class="flex flex-col gap-4"
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      guardar();
    }}
  >
    <Campo id="forma-nombre" etiqueta="Nombre" error={errorNombre ?? undefined} ayuda="Sin plazos, se deducen del nombre: «30/60/90», «3 meses», «Contado».">
      <input
        id="forma-nombre"
        class="entrada"
        maxlength="40"
        autocomplete="off"
        bind:value={datos.nombre}
        aria-invalid={errorNombre ? "true" : undefined}
        aria-describedby="forma-nombre-mensaje"
      />
    </Campo>
    <fieldset data-tutorial="forma-plazos">
      <legend class="mb-2 text-[12px] font-medium text-texto-2">Plazos (desde la fecha del documento)</legend>
      <ol class="flex flex-col gap-1.5">
        {#each datos.vencimientos as vencimiento, i (i)}
          <li class="flex items-center gap-2">
            <span class="w-16 text-[12px] text-texto-2">Plazo {i + 1}</span>
            <label for="forma-cantidad-{i}" class="sr-only">Cantidad del plazo {i + 1}</label>
            <input
              id="forma-cantidad-{i}"
              class="entrada w-20 text-right tabular-nums"
              inputmode="numeric"
              value={vencimiento.cantidad}
              oninput={(e) => cantidad(vencimiento, e.currentTarget.value)}
            />
            <div class="w-28">
              <Selector id="forma-unidad-{i}" opciones={UNIDADES} bind:valor={vencimiento.unidad} />
            </div>
            <button
              type="button"
              class="grid size-8 place-items-center rounded-md text-texto-2 hover:bg-fondo hover:text-peligro"
              aria-label="Quitar el plazo {i + 1}"
              title="Quitar"
              onclick={() => datos.vencimientos.splice(i, 1)}
            >
              <Icono nombre="borrar" tamano={15} />
            </button>
          </li>
        {:else}
          <li class="text-[13px] text-texto-2">Sin plazos: se deducirán del nombre al guardar.</li>
        {/each}
      </ol>
      <button type="button" class="boton boton-secundario mt-2" onclick={anadir} data-tutorial="forma-anadir-plazo"><Icono nombre="mas" /> Añadir plazo</button>
    </fieldset>
    <button type="submit" class="hidden" aria-hidden="true" tabindex="-1"></button>
  </form>
  {#snippet pie()}
    <button type="button" class="boton boton-secundario" onclick={() => oncerrar()} data-tutorial="forma-cancelar">Cancelar <kbd>Esc</kbd></button>
    <button type="button" class="boton boton-primario" disabled={guardando} onclick={guardar} data-tutorial="forma-guardar">{guardando ? "Guardando…" : "Guardar"}</button>
  {/snippet}
</Dialogo>
