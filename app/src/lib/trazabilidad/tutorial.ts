// Tutorial de Trazabilidad (F1). Recorre los tres apartados (cambiar de apartado solo cambia lo que
// se ve) explicando lotes, caducidades y cómo trazar un lote. No elige artículos ni lotes y no
// cambia ningún dato; al salir vuelve al apartado que había.

import { campo, elegirOpcion, marca, recordarOpcion, type DefinicionTutorial, type Paso } from "../tutorial/tutorial.svelte";

const APARTADOS = marca("trazabilidad-apartados");
const apartadoInicial = recordarOpcion(APARTADOS);

type Apartado = "Caducidad de lotes" | "Trazar un lote" | "Existencias por lote";
const ORDEN: Apartado[] = ["Caducidad de lotes", "Trazar un lote", "Existencias por lote"];

const en = (apartado: Apartado, pasos: Paso[]): Paso[] => pasos.map((p) => ({ ...p, antes: () => elegirOpcion(APARTADOS, apartado) }));

const pulsar = (apartado: Apartado, texto: string): Paso => ({
  elemento: `${APARTADOS} [role="radio"]:nth-child(${ORDEN.indexOf(apartado) + 1})`,
  clic: true,
  titulo: apartado,
  texto,
});

export const tutorialTrazabilidad: DefinicionTutorial = {
  titulo: "Trazabilidad",
  alSalir: apartadoInicial.restaurar,
  pasos: [
    {
      antes: apartadoInicial.guardar,
      titulo: "Bienvenido a Trazabilidad",
      texto: "Un lote es un grupo de unidades fabricadas a la vez, con el mismo código (por ejemplo L-2026-01) y la misma fecha de caducidad. Viene impreso en el envase.\n\nSi vendes alimentos, medicamentos o cosméticos, saber qué lote compraste a quién y a quién se lo vendiste te permite avisar a tus clientes si un lote resulta defectuoso. Usa → para avanzar, ← para volver y Esc para salir.",
    },
    {
      elemento: marca("trazabilidad-inactiva"),
      titulo: "Trazabilidad desactivada",
      texto: "Tu empresa todavía no tiene activada la trazabilidad. Se activa en Tallas y colores → Activación, y se puede desactivar después sin perder nada.",
    },
    {
      elemento: APARTADOS,
      titulo: "Los apartados",
      texto: "Tres consultas: qué lotes caducan pronto, el recorrido de un lote y las existencias de todos los lotes. Solo consultan: no cambian tus datos.",
    },
    ...en("Caducidad de lotes", [
      {
        elemento: campo("caducan-hasta"),
        titulo: "Caducan hasta",
        texto: "Muestra los lotes que caducan hasta esa fecha. Si la dejas vacía, los de los próximos 30 días.",
      },
      {
        elemento: campo("caducan-familia"),
        titulo: "Familia",
        texto: "Para revisar solo una familia de artículos, por ejemplo los lácteos.",
      },
      {
        elemento: marca("trazabilidad-actualizar"),
        titulo: "Actualizar",
        texto: "Vuelve a hacer la consulta con los datos más recientes.",
      },
      {
        elemento: marca("trazabilidad-lotes"),
        titulo: "Los lotes que caducan",
        texto: "Cada lote con su caducidad, lo que entró, lo que salió y lo que queda. Solo salen los que aún tienen unidades.\n\nLos que ya han caducado y todavía tienen existencias salen en rojo: conviene retirarlos de la venta.",
      },
    ]),
    pulsar("Trazar un lote", "El recorrido de un lote. Pulsa «Hazlo por mí» y abro el apartado."),
    ...en("Trazar un lote", [
      {
        elemento: campo("trazar-articulo"),
        titulo: "Artículo",
        texto: "Primero eliges el artículo…",
      },
      {
        elemento: campo("trazar-lote"),
        titulo: "Lote",
        texto: "…y después uno de sus lotes, también los ya agotados. Al elegirlo se traza solo.",
      },
      {
        elemento: marca("trazabilidad-trazar"),
        titulo: "Trazar",
        texto: "Vuelve a trazar el lote elegido.",
      },
      {
        elemento: marca("trazabilidad-formulario"),
        titulo: "El recorrido del lote",
        texto: "Debajo aparece cada documento en el que figura el lote, por fecha: las compras (de qué proveedor entró) y las ventas (a qué clientes salió), con su número, el nombre, el NIF y las unidades.\n\nEjemplo: si el fabricante retira el lote L-2026-01, aquí ves en un momento a qué clientes avisar.",
      },
    ]),
    pulsar("Existencias por lote", "Por último, las existencias de todos los lotes."),
    ...en("Existencias por lote", [
      {
        elemento: marca("trazabilidad-lotes"),
        titulo: "Todos los lotes",
        texto: "Todos los lotes conocidos con sus entradas, salidas y existencias.\n• «Caducado» (en rojo): pasó su fecha y aún quedan unidades.\n• «Obsoleto»: pasó su fecha pero ya no queda ninguna.",
      },
    ]),
    {
      titulo: "¿De dónde salen los lotes?",
      texto: "No hay que crearlos aquí: cuando registras una compra de un artículo con trazabilidad, indicas el lote en la línea y ese lote entra en el almacén; al venderlo, indicas el lote y se descuenta.\n\nTambién puedes dar de alta lotes a mano en la ficha del artículo (pestaña «Lotes»). La caducidad es la que pongas ahí o, si no, la de la última compra.",
    },
    {
      titulo: "¡Listo!",
      texto: "Ya sabes controlar lotes y caducidades. Al salir dejo la pantalla en el apartado que tenías.",
    },
  ],
};
