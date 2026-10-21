// Reglas de la rejilla de líneas al teclear el código de un artículo: qué datos de la ficha pasan a
// la línea, cuándo se resume con otra del mismo artículo y cuándo hay que avisar de existencias.
// Funciones puras (sin llamadas al backend) para poder probarlas.

import { esCero, leerDecimal } from "../numeros";
import type { Articulo, LecturaCodigo, Linea } from "../tipos";

/** Lo que el documento sabe de su tercero y de la configuración de la empresa. */
export interface ContextoLinea {
  /** Documento de venta (al cliente): solo en ventas se aplica el descuento del cliente. */
  venta: boolean;
  /** % de descuento habitual del cliente. */
  descuentoCliente: string;
  /** Configuración: el descuento del cliente va a cada línea (y no al general del documento). */
  descuentoEnLineas: boolean;
}

/**
 * Datos que recibe la línea al reconocer su código. `propuesta` es la línea que propone el backend
 * con la tarifa del tercero (precio, IVA y descuento del artículo). Si la línea ya era de ese mismo
 * artículo solo se actualizan talla y color, para no pisar lo que se haya corregido a mano.
 */
export function datosDeArticulo(
  actual: Linea,
  lectura: LecturaCodigo,
  propuesta: Linea,
  articulo: Pick<Articulo, "sin_descuento">,
  contexto: ContextoLinea,
): Partial<Linea> {
  const datos: Partial<Linea> = { articulo_id: lectura.articulo_id, codigo: lectura.codigo };
  if (lectura.talla) datos.talla = lectura.talla;
  if (lectura.color) datos.color = lectura.color;
  if (actual.articulo_id === lectura.articulo_id) return datos;
  const descuentoCliente =
    contexto.venta && contexto.descuentoEnLineas && !articulo.sin_descuento && !esCero(contexto.descuentoCliente);
  return {
    ...datos,
    descripcion: propuesta.descripcion,
    precio: propuesta.precio,
    iva: propuesta.iva,
    descuento: esCero(propuesta.descuento) && descuentoCliente ? contexto.descuentoCliente : propuesta.descuento,
    cantidad: esCero(actual.cantidad) ? "1" : actual.cantidad,
  };
}

/** Misma mercancía: mismo artículo, talla, color y lote. */
function mismaMercancia(a: Linea, b: Linea): boolean {
  return (
    a.articulo_id !== null &&
    a.articulo_id === b.articulo_id &&
    (a.talla ?? "") === (b.talla ?? "") &&
    (a.color ?? "") === (b.color ?? "") &&
    (a.lote ?? "") === (b.lote ?? "")
  );
}

/**
 * Opción «resumir artículos»: si otra línea ya lleva la misma mercancía, le suma la cantidad de la
 * línea `indice` y quita esta. Devuelve la posición de la línea que queda con la suma, o `null` si
 * no había ninguna igual.
 */
export function resumirLinea(lineas: Linea[], indice: number): number | null {
  const linea = lineas[indice];
  if (!linea || linea.comentario) return null;
  const destino = lineas.findIndex((l, i) => i !== indice && !l.comentario && mismaMercancia(l, linea));
  if (destino < 0) return null;
  lineas[destino].cantidad = sumarDecimales([lineas[destino].cantidad, linea.cantidad]);
  lineas.splice(indice, 1);
  return destino > indice ? destino - 1 : destino;
}

export interface AvisoExistencias {
  codigo: string;
  pedidas: string;
  disponibles: string;
}

/**
 * Artículos de los que se venden más unidades de las que hay. `existencias` son las actuales de
 * cada artículo y `yaDescontadas`, las que el propio documento ya restó al guardarse (al editarlo,
 * esas unidades vuelven a estar disponibles).
 */
export function avisosExistencias(
  lineas: Linea[],
  existencias: ReadonlyMap<number, string>,
  yaDescontadas: Linea[] = [],
): AvisoExistencias[] {
  const cantidades = (ls: Linea[]) => {
    const suma = new Map<number, { codigo: string; cantidades: string[] }>();
    for (const l of ls) {
      if (l.comentario || l.articulo_id === null || !l.mueve_stock) continue;
      const s = suma.get(l.articulo_id) ?? { codigo: l.codigo, cantidades: [] };
      s.cantidades.push(l.cantidad);
      suma.set(l.articulo_id, s);
    }
    return suma;
  };
  const antes = cantidades(yaDescontadas);
  const avisos: AvisoExistencias[] = [];
  for (const [id, { codigo, cantidades: pedidas }] of cantidades(lineas)) {
    const hay = existencias.get(id);
    if (hay === undefined) continue;
    const disponibles = sumarDecimales([hay, ...(antes.get(id)?.cantidades ?? [])]);
    const total = sumarDecimales(pedidas);
    if (compararDecimales(total, disponibles) > 0) avisos.push({ codigo, pedidas: total, disponibles });
  }
  return avisos;
}

/** Decimal canónico como entero escalado a `escala` decimales. */
function escalar(valor: string, escala: number): bigint {
  const canonico = leerDecimal(valor) ?? "0";
  const negativo = canonico.startsWith("-");
  const [entera, fraccion = ""] = canonico.replace("-", "").split(".");
  const n = BigInt(entera) * 10n ** BigInt(escala) + BigInt((fraccion + "0".repeat(escala)).slice(0, escala) || "0");
  return negativo ? -n : n;
}

function escala(valores: string[]): number {
  return Math.max(0, ...valores.map((v) => (leerDecimal(v) ?? "").split(".")[1]?.length ?? 0));
}

/** Suma exacta de decimales con cualquier número de decimales (cantidades). */
export function sumarDecimales(valores: string[]): string {
  const e = escala(valores);
  const total = valores.reduce((s, v) => s + escalar(v, e), 0n);
  const negativo = total < 0n;
  const texto = (negativo ? -total : total).toString().padStart(e + 1, "0");
  const entera = texto.slice(0, texto.length - e);
  const fraccion = texto.slice(texto.length - e);
  return leerDecimal(`${negativo ? "-" : ""}${entera}${e ? `.${fraccion}` : ""}`) ?? "0";
}

/** −1, 0 o 1 según a sea menor, igual o mayor que b. */
export function compararDecimales(a: string, b: string): number {
  const e = escala([a, b]);
  const d = escalar(a, e) - escalar(b, e);
  return d < 0n ? -1 : d > 0n ? 1 : 0;
}
