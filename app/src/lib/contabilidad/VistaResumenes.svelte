<script lang="ts">
  import * as api from "../api";
  import type { Modelo347, Modelo390, ResumenAnualRetenciones } from "../tipos";
  import Icono from "../componentes/Icono.svelte";
  import BotonGuardar from "./BotonGuardar.svelte";
  import { destinoAeat, destinoPdf } from "./exportaciones";
  import LineaModelo from "./LineaModelo.svelte";
  import Resultado from "./Resultado.svelte";
  import Segmentos from "./Segmentos.svelte";
  import TablaPerceptores from "./TablaPerceptores.svelte";
  import Tarjeta from "./Tarjeta.svelte";
  import { esCero, importe, porcentaje, textoError } from "./formato";

  let { ejercicio, onaviso }: { ejercicio: number; onaviso: (texto: string) => void } = $props();

  type Resumen = "390" | "347" | "190" | "180";
  const RESUMENES: { valor: Resumen; etiqueta: string; titulo: string }[] = [
    { valor: "390", etiqueta: "390 · IVA", titulo: "Resumen anual del IVA" },
    { valor: "347", etiqueta: "347 · Terceros", titulo: "Operaciones con terceros" },
    { valor: "190", etiqueta: "190 · Retenciones", titulo: "Resumen anual de retenciones (111)" },
    { valor: "180", etiqueta: "180 · Alquileres", titulo: "Resumen anual de arrendamientos (115)" },
  ];

  let resumen = $state<Resumen>("390");
  let m390 = $state<Modelo390 | null>(null);
  let m347 = $state<Modelo347 | null>(null);
  let retenciones = $state<ResumenAnualRetenciones | null>(null);
  let error = $state<string | null>(null);
  let peticion = 0;

  $effect(() => {
    cargar(resumen, ejercicio);
  });

  async function cargar(r: Resumen, e: number) {
    const numero = ++peticion;
    try {
      if (r === "390") {
        const m = await api.fiscal.modelo390(e);
        if (numero === peticion) m390 = m;
      } else if (r === "347") {
        const m = await api.fiscal.modelo347(e);
        if (numero === peticion) m347 = m;
      } else {
        const m = r === "190" ? await api.fiscal.modelo190(e) : await api.fiscal.modelo180(e);
        if (numero === peticion) retenciones = m;
      }
      if (numero === peticion) error = null;
    } catch (err) {
      if (numero === peticion) error = textoError(err);
    }
  }
</script>

<div class="flex flex-col gap-4">
  <div class="flex items-center gap-3">
    <Segmentos id="resumen" etiqueta="Resumen anual" opciones={RESUMENES} bind:valor={resumen} />
    <span class="text-[12px] text-texto-2">Ejercicio {ejercicio} completo</span>
    <div class="ml-auto flex gap-2">
      <BotonGuardar
        etiqueta="Imprimir (PDF)"
        icono="imprimir"
        data-tutorial="contabilidad-resumen-pdf"
        destino={() => destinoPdf(`modelo_${resumen}`, { ejercicio, periodo: "0A" })}
        {onaviso}
      />
      <BotonGuardar
        etiqueta="Fichero para la AEAT"
        icono="guardar"
        data-tutorial="contabilidad-resumen-aeat"
        titulo="Fichero con el diseño de registro de la AEAT para presentar el modelo"
        destino={() => destinoAeat(`modelo_${resumen}`, { ejercicio, periodo: "0A" })}
        {onaviso}
      />
    </div>
  </div>

  {#if error}
    <p role="alert" class="flex items-center gap-2 rounded-md bg-peligro-suave px-3 py-2 text-[13px] text-peligro">
      <Icono nombre="alerta" />{error}
    </p>
  {/if}

  {#if resumen === "390" && m390}
    <div class="grid grid-cols-1 gap-4 xl:grid-cols-2">
      <div data-tutorial="contabilidad-390-anual">
        <Tarjeta titulo="IVA del año" columnas={["Base imponible", "Cuota"]}>
          {#each m390.anual.devengado as l (l.tipo)}
            <LineaModelo etiqueta="Devengado al {porcentaje(l.tipo)}" base={l.base} valor={l.cuota} />
          {/each}
          {#each m390.anual.recargo_equivalencia as l (l.tipo)}
            <LineaModelo etiqueta="Recargo de equivalencia al {porcentaje(l.tipo)}" base={l.base} valor={l.cuota} />
          {/each}
          <LineaModelo etiqueta="Total devengado" valor={m390.anual.total_devengado} nivel="subtotal" />
          <LineaModelo
            etiqueta="Deducible en operaciones corrientes"
            base={m390.anual.deducible_corrientes.base}
            valor={m390.anual.deducible_corrientes.cuota}
          />
          <LineaModelo
            etiqueta="Deducible en bienes de inversión"
            base={m390.anual.deducible_bienes_inversion.base}
            valor={m390.anual.deducible_bienes_inversion.cuota}
          />
          <LineaModelo etiqueta="Total a deducir" valor={m390.anual.total_deducir} nivel="subtotal" />
          <LineaModelo etiqueta="Compensaciones del ejercicio anterior aplicadas" valor={m390.anual.compensar_aplicado} />
          <LineaModelo etiqueta="Resultado del año" nota="Devengado − deducible − compensaciones del año anterior" valor={m390.anual.resultado} nivel="total" />
          <LineaModelo etiqueta="Volumen de operaciones" nota="Bases devengadas, incluidas las exentas" valor={m390.volumen_operaciones} />
        </Tarjeta>
      </div>
      <div data-tutorial="contabilidad-390-trimestres">
        <Tarjeta titulo="Resultado de las autoliquidaciones (303)" columnas={["Cuota devengada", "Resultado"]}>
          {#each m390.trimestres as t (t.periodo.periodo)}
            <LineaModelo
              etiqueta="{t.periodo.periodo} {t.periodo.ejercicio}"
              nota={t.guardado ? "Guardado" : "Calculado"}
              base={t.total_devengado}
              valor={t.resultado}
            />
          {/each}
          <LineaModelo etiqueta="Suma de resultados" valor={m390.suma_resultados} nivel="total" />
        </Tarjeta>
      </div>
    </div>
  {:else if resumen === "347" && m347}
    <p class="text-[12px] text-texto-2">
      Clientes (clave B) y proveedores (clave A) con más de {importe(m347.umbral)} € en el año, IVA incluido. No se incluyen
      tiques, operaciones con retención (van al 190/180), nóminas ni Seguridad Social.
    </p>
    <div class="overflow-hidden rounded-lg border border-borde bg-superficie" data-tutorial="contabilidad-347-tabla">
      <table class="tabla-fiscal">
        <thead>
          <tr>
            <th class="w-14">Clave</th>
            <th class="w-28">NIF</th>
            <th>Nombre</th>
            <th class="w-24 text-right">1T</th>
            <th class="w-24 text-right">2T</th>
            <th class="w-24 text-right">3T</th>
            <th class="w-24 text-right">4T</th>
            <th class="w-28 text-right">Total anual</th>
          </tr>
        </thead>
        <tbody>
          {#each m347.declarados as t (t.clave + t.nif + t.nombre)}
            <tr>
              <td>{t.clave}</td>
              <td class="tabular-nums">{t.nif}</td>
              <td>{t.nombre}</td>
              {#each t.trimestres as importeTrimestre, i (i)}
                <td class="text-right tabular-nums">{importe(importeTrimestre)}</td>
              {/each}
              <td class="text-right tabular-nums font-medium">{importe(t.importe)}</td>
            </tr>
          {:else}
            <tr><td colspan="8" class="py-8 text-center text-texto-2">Nadie supera el umbral este año.</td></tr>
          {/each}
        </tbody>
      </table>
    </div>
    <div class="grid grid-cols-2 gap-3" data-tutorial="contabilidad-347-totales">
      <Resultado etiqueta="Total clientes (B)" valor={m347.total_clientes} />
      <Resultado etiqueta="Total proveedores (A)" valor={m347.total_proveedores} />
    </div>
  {:else if (resumen === "190" || resumen === "180") && retenciones}
    <div class="grid grid-cols-1 gap-4 xl:grid-cols-2" data-tutorial="contabilidad-190-180">
      <Tarjeta titulo="Modelo {retenciones.modelo} · {ejercicio}" columnas={["Base", "Retenciones"]}>
        <LineaModelo
          etiqueta="Perceptores"
          nota="{retenciones.total_perceptores} en total"
          base={retenciones.total_base}
          valor={retenciones.total_retenciones}
        />
        {#each retenciones.trimestres as r, i (i)}
          <LineaModelo etiqueta="Retenciones del {i + 1}T" nota="Deben cuadrar con el {resumen === '190' ? '111' : '115'} presentado" valor={r} />
        {/each}
      </Tarjeta>
      <div>
        {#if retenciones.perceptores.length === 0}
          <p class="rounded-md border border-borde bg-superficie px-4 py-6 text-center text-[13px] text-texto-2">
            No hay retenciones {resumen === "180" ? "de arrendamientos" : "del trabajo ni profesionales"} en {ejercicio}.
          </p>
        {:else}
          <TablaPerceptores perceptores={retenciones.perceptores} conClave={resumen === "190"} />
        {/if}
      </div>
    </div>
    {#if !esCero(retenciones.total_retenciones)}
      <p class="text-[12px] text-texto-2">
        Claves de percepción del 190: A = rendimientos del trabajo; G = actividades profesionales.
      </p>
    {/if}
  {/if}
</div>
