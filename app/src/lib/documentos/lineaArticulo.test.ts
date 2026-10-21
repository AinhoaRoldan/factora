import { describe, expect, it } from "vitest";
import { lineaVacia, type LecturaCodigo, type Linea } from "../tipos";
import { avisosExistencias, compararDecimales, datosDeArticulo, resumirLinea, sumarDecimales } from "./lineaArticulo";

const lectura = (articulo_id: number, extra: Partial<LecturaCodigo> = {}): LecturaCodigo => ({
  articulo_id,
  codigo: `A${articulo_id}`,
  descripcion: "Taladro",
  talla: "",
  color: "",
  patron: "",
  ...extra,
});

const propuesta = (extra: Partial<Linea> = {}): Linea => ({
  ...lineaVacia("21"),
  articulo_id: 7,
  codigo: "A7",
  descripcion: "Taladro",
  precio: "72",
  iva: "10",
  ...extra,
});

const venta = { venta: true, descuentoCliente: "5", descuentoEnLineas: true };

function linea(articulo_id: number | null, cantidad: string, extra: Partial<Linea> = {}): Linea {
  return { ...lineaVacia("21"), articulo_id, codigo: articulo_id ? `A${articulo_id}` : "", cantidad, ...extra };
}

describe("datosDeArticulo", () => {
  it("rellena la línea con la descripción, el precio y el IVA del artículo", () => {
    const datos = datosDeArticulo(lineaVacia("21"), lectura(7), propuesta(), { sin_descuento: false }, { ...venta, descuentoCliente: "0" });
    expect(datos).toMatchObject({ articulo_id: 7, codigo: "A7", descripcion: "Taladro", precio: "72", iva: "10", descuento: "0", cantidad: "1" });
  });

  it("aplica el descuento del cliente a la línea si el artículo no tiene uno propio", () => {
    const sin = datosDeArticulo(lineaVacia("21"), lectura(7), propuesta(), { sin_descuento: false }, venta);
    expect(sin.descuento).toBe("5");
    const propio = datosDeArticulo(lineaVacia("21"), lectura(7), propuesta({ descuento: "12" }), { sin_descuento: false }, venta);
    expect(propio.descuento).toBe("12");
    const nunca = datosDeArticulo(lineaVacia("21"), lectura(7), propuesta(), { sin_descuento: true }, venta);
    expect(nunca.descuento).toBe("0");
    const alGeneral = datosDeArticulo(lineaVacia("21"), lectura(7), propuesta(), { sin_descuento: false }, { ...venta, descuentoEnLineas: false });
    expect(alGeneral.descuento).toBe("0");
    const compra = datosDeArticulo(lineaVacia("21"), lectura(7), propuesta(), { sin_descuento: false }, { ...venta, venta: false });
    expect(compra.descuento).toBe("0");
  });

  it("conserva la cantidad escrita y no pisa lo corregido si el artículo no cambia", () => {
    const otra = datosDeArticulo(linea(3, "4", { precio: "9" }), lectura(7), propuesta(), { sin_descuento: false }, venta);
    expect(otra).toMatchObject({ cantidad: "4", precio: "72" });
    const misma = datosDeArticulo(linea(7, "2", { precio: "60" }), lectura(7, { talla: "M" }), propuesta(), { sin_descuento: false }, venta);
    expect(misma).toEqual({ articulo_id: 7, codigo: "A7", talla: "M" });
  });
});

describe("resumirLinea", () => {
  it("suma la cantidad a la línea del mismo artículo y quita la nueva", () => {
    const lineas = [linea(7, "2"), linea(3, "1"), linea(7, "1.5")];
    expect(resumirLinea(lineas, 2)).toBe(0);
    expect(lineas.map((l) => [l.articulo_id, l.cantidad])).toEqual([[7, "3.5"], [3, "1"]]);
  });

  it("no junta tallas distintas, comentarios ni líneas sin artículo", () => {
    const lineas = [linea(7, "1", { talla: "M" }), linea(7, "1", { talla: "L" }), linea(null, "1"), linea(null, "1")];
    expect(resumirLinea(lineas, 1)).toBeNull();
    expect(resumirLinea(lineas, 3)).toBeNull();
    expect(lineas).toHaveLength(4);
  });

  it("ajusta la posición si la línea igual va detrás", () => {
    const lineas = [linea(3, "1"), linea(7, "1"), linea(7, "2")];
    expect(resumirLinea(lineas, 0)).toBeNull();
    expect(resumirLinea(lineas, 1)).toBe(1);
    expect(lineas[1].cantidad).toBe("3");
  });
});

describe("avisosExistencias", () => {
  const existencias = new Map([[7, "3"], [3, "10"]]);

  it("avisa cuando entre todas las líneas se piden más unidades de las que hay", () => {
    expect(avisosExistencias([linea(7, "2"), linea(3, "1")], existencias)).toEqual([]);
    expect(avisosExistencias([linea(7, "2"), linea(7, "2")], existencias)).toEqual([{ codigo: "A7", pedidas: "4", disponibles: "3" }]);
  });

  it("al editar, las unidades que ya restó el documento vuelven a estar disponibles", () => {
    expect(avisosExistencias([linea(7, "4")], existencias, [linea(7, "2")])).toEqual([]);
  });

  it("no cuenta líneas que no mueven existencias ni artículos sin consultar", () => {
    expect(avisosExistencias([linea(7, "9", { mueve_stock: false }), linea(5, "9")], existencias)).toEqual([]);
  });
});

describe("decimales exactos", () => {
  it("suma y compara sin coma flotante", () => {
    expect(sumarDecimales(["0.1", "0.2"])).toBe("0.3");
    expect(sumarDecimales(["1.250", "2", "-0.25"])).toBe("3");
    expect(sumarDecimales(["-1", "0.5"])).toBe("-0.5");
    expect(compararDecimales("2.5", "2.50")).toBe(0);
    expect(compararDecimales("10", "9.999")).toBe(1);
    expect(compararDecimales("-1", "0")).toBe(-1);
  });
});
