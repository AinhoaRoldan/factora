import { describe, expect, it } from "vitest";
import type { ExistenciaLote } from "../tipos";
import { filtrarLotes, opcionLote } from "./lotes";

const lote = (nombre: string, extra: Partial<ExistenciaLote> = {}): ExistenciaLote => ({
  articulo_id: 1,
  codigo: "LECHE",
  descripcion: "Leche",
  familia: "",
  lote: nombre,
  caducidad: "2026-11-05",
  iniciales: "0",
  entradas: "12",
  salidas: "0",
  existencias: "12",
  estado: "vigente",
  definido: false,
  ...extra,
});

describe("lotes de la celda de ventas", () => {
  it("prepara caducidad, existencias y situación", () => {
    expect(opcionLote(lote("AA-0001"))).toEqual({ lote: "AA-0001", caducidad: "Cad. 05/11/2026", existencias: "12 uds.", caducado: false });
    const caducado = opcionLote(lote("F-1", { caducidad: null, existencias: "1", estado: "caducado" }));
    expect([caducado.caducidad, caducado.existencias, caducado.caducado]).toEqual(["Sin caducidad", "1 ud.", true]);
    expect(opcionLote(lote("X", { existencias: "1234.5" })).existencias).toBe("1.234,5 uds.");
  });

  it("filtra por lo escrito sin cambiar el orden FEFO", () => {
    const lotes = [lote("AB-0002"), lote("AA-0001"), lote("F-1")];
    expect(filtrarLotes(lotes, "").map((l) => l.lote)).toEqual(["AB-0002", "AA-0001", "F-1"]);
    expect(filtrarLotes(lotes, " a").map((l) => l.lote)).toEqual(["AB-0002", "AA-0001"]);
    expect(filtrarLotes(lotes, "zz")).toEqual([]);
  });
});
