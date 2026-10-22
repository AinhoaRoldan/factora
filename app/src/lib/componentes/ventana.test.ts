import { describe, expect, it } from "vitest";
import { desplazamientoParaVer, ventanaDeFilas } from "./ventana";

const base = { total: 10_000, desplazamiento: 0, altoVisible: 600, altoFila: 30, altoCabecera: 36, margen: 12 };

describe("ventanaDeFilas", () => {
  it("al principio pinta las visibles más el margen de abajo", () => {
    expect(ventanaDeFilas(base)).toEqual({ inicio: 0, fin: 32 });
  });
  it("en medio pinta margen por arriba y por abajo", () => {
    // 30.000 px = fila 999 (descontada la cabecera); visibles hasta la 1.020.
    expect(ventanaDeFilas({ ...base, desplazamiento: 30_000 })).toEqual({ inicio: 986, fin: 1032 });
  });
  it("al final no pasa del total", () => {
    const e = ventanaDeFilas({ ...base, desplazamiento: 10_000 * 30 - 564 });
    expect(e.fin).toBe(10_000);
    expect(e.inicio).toBeGreaterThan(9_900);
  });
  it("pinta pocas filas aunque haya muchísimas", () => {
    const { inicio, fin } = ventanaDeFilas({ ...base, total: 1_000_000, desplazamiento: 5_000_000 });
    expect(fin - inicio).toBeLessThan(60);
  });
  it("cubre siempre toda la zona visible", () => {
    for (const desplazamiento of [0, 17, 299, 12_345, 299_000, 299_400]) {
      const { inicio, fin } = ventanaDeFilas({ ...base, desplazamiento });
      const primeraVisible = Math.floor(Math.max(0, desplazamiento - base.altoCabecera) / base.altoFila);
      const ultimaVisible = Math.min(base.total, Math.ceil((desplazamiento + base.altoVisible) / base.altoFila));
      expect(inicio, `desplazamiento ${desplazamiento}`).toBeLessThanOrEqual(primeraVisible);
      expect(fin, `desplazamiento ${desplazamiento}`).toBeGreaterThanOrEqual(ultimaVisible);
    }
  });
  it("lista vacía o alto de fila inválido", () => {
    expect(ventanaDeFilas({ ...base, total: 0 })).toEqual({ inicio: 0, fin: 0 });
    expect(ventanaDeFilas({ ...base, altoFila: 0, total: 5 })).toEqual({ inicio: 0, fin: 5 });
  });
  it("un desplazamiento mayor que la lista no da un rango invertido", () => {
    const { inicio, fin } = ventanaDeFilas({ ...base, total: 20, desplazamiento: 90_000 });
    expect(inicio).toBeLessThanOrEqual(fin);
    expect(fin).toBe(20);
  });
});

describe("desplazamientoParaVer", () => {
  it("no mueve nada si la fila ya se ve", () => {
    expect(desplazamientoParaVer(5, 0, 600, 30, 36)).toBe(0);
    expect(desplazamientoParaVer(100, 3_000, 600, 30, 36)).toBe(3_000);
  });
  it("sube justo lo necesario si la fila está por encima", () => {
    expect(desplazamientoParaVer(50, 3_000, 600, 30, 36)).toBe(1_500);
  });
  it("baja justo lo necesario si la fila está por debajo", () => {
    // La fila 40 acaba en 40·30 + 30 + 36 = 1.266; el último píxel visible debe ser ese.
    expect(desplazamientoParaVer(40, 0, 600, 30, 36)).toBe(1_266 - 600);
  });
  it("la última fila queda al fondo de la zona visible", () => {
    const total = 10_000;
    const d = desplazamientoParaVer(total - 1, 0, 600, 30, 36);
    expect(d + 600).toBe(total * 30 + 36);
  });
  it("nunca devuelve un desplazamiento negativo", () => {
    expect(desplazamientoParaVer(0, 100, 600, 30, 36)).toBe(0);
    expect(desplazamientoParaVer(0, 0, 10, 30, 36)).toBeGreaterThanOrEqual(0);
  });
});
