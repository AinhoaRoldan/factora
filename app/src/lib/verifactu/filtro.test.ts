import { describe, expect, it } from "vitest";
import { ejercicioCompleto, filtroRegistros, hayFiltro, POR_PAGINA, textoRecuento } from "./filtro";

describe("ejercicioCompleto", () => {
  it("abarca todo el año de la empresa", () => {
    expect(ejercicioCompleto(2026)).toEqual({ desde: "2026-01-01", hasta: "2026-12-31" });
  });
  it("sin ejercicio no limita", () => {
    expect(ejercicioCompleto(undefined)).toEqual({ desde: null, hasta: null });
  });
});

describe("filtroRegistros", () => {
  const base = { desde: "2026-01-01", hasta: "2026-12-31", texto: "", estado: "todos" as const };
  it("limpia el texto y deja «todos» como sin estado", () => {
    expect(filtroRegistros({ ...base, texto: "  2600017 " }, POR_PAGINA, 0)).toEqual({
      desde: "2026-01-01",
      hasta: "2026-12-31",
      texto: "2600017",
      estado: null,
      entorno: "pruebas",
      limite: POR_PAGINA,
      desplazamiento: 0,
    });
  });
  it("texto en blanco = sin texto; el estado y el desplazamiento pasan tal cual", () => {
    const f = filtroRegistros({ ...base, texto: "   ", estado: "rechazado", desde: "" }, 50, 150);
    expect([f.texto, f.estado, f.desde, f.limite, f.desplazamiento]).toEqual([null, "rechazado", null, 50, 150]);
  });
});

describe("hayFiltro", () => {
  it("detecta texto o estado", () => {
    expect(hayFiltro("", "todos")).toBe(false);
    expect(hayFiltro(" ", "todos")).toBe(false);
    expect(hayFiltro("a", "todos")).toBe(true);
    expect(hayFiltro("", "pendiente")).toBe(true);
  });
});

describe("textoRecuento", () => {
  it("dice cuántos hay y cuántos están cargados", () => {
    expect(textoRecuento(1, 1)).toBe("1 registro");
    expect(textoRecuento(0, 0)).toBe("0 registros");
    expect(textoRecuento(200, 200)).toBe("200 registros");
    expect(textoRecuento(200, 1534)).toMatch(/^200 de 1.?534 registros$/);
  });
});
