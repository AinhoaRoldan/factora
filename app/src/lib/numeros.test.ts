import { describe, expect, it } from "vitest";
import {
  formatearFechaHora,
  formatearImporte,
  formatearNumero,
  formatearTamano,
  importeEditable,
  leerFecha,
  leerImporte,
  sumarImportes,
} from "./numeros";

describe("numeros", () => {
  it("formatea importes sin coma flotante", () => {
    expect(formatearNumero("1234.5", 2)).toBe("1.234,50");
    expect(formatearImporte("-0.1")).toBe("-0,10 €");
    expect(formatearNumero("12345678901234.56", 2)).toBe("12.345.678.901.234,56");
    expect(sumarImportes(["0.1", "0.2"])).toBe("0.30");
  });

  it("lee y prepara importes para editarlos", () => {
    expect(leerImporte("1.234,5 €")).toBe("1234.5");
    expect(leerImporte("12.5")).toBe("12.5");
    expect(leerImporte("abc")).toBeNull();
    expect(importeEditable("1234.5")).toBe("1234,50");
  });

  it("lee fechas con separadores, incompletas o seguidas", () => {
    expect(leerFecha("1/3/26", "2026-10-22")).toBe("2026-03-01");
    expect(leerFecha("5", "2026-10-22")).toBe("2026-10-05");
    expect(leerFecha("0103", "2026-10-22")).toBe("2026-03-01");
    expect(leerFecha("010326", "2026-10-22")).toBe("2026-03-01");
    expect(leerFecha("01032027", "2026-10-22")).toBe("2027-03-01");
    expect(leerFecha("31/02/2026")).toBeNull();
  });

  it("formatea fecha y hora y tamaños", () => {
    expect(formatearFechaHora("2026-03-01T10:05:00")).toBe("01/03/2026 10:05");
    expect(formatearTamano(512)).toBe("512 B");
    expect(formatearTamano(1536)).toBe("1,5 KB");
  });
});
