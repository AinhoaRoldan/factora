import { describe, expect, it } from "vitest";
import type { ResumenEmpresa } from "../tipos";
import { anotarReciente, empresasRecientes, filtrarEmpresas, leerRecientes, normalizar } from "./busqueda";

const e = (codigo: string, nombre: string, nif: string): ResumenEmpresa => ({ codigo, nombre, nif });
const EMPRESAS = [
  e("00001", "Talleres Ribera, S.A.", "A23456783"),
  e("00002", "Construcciones Duero, S.L.", "B12345674"),
  e("00150", "Ribera del Duero Bodegas S.L.", "B34567891"),
  e("00151", "Ferretería La Sierra", "23456789D"),
  e("00200", "Ñandú Hermanos C.B.", "E01234567"),
];
const codigos = (lista: ResumenEmpresa[]) => lista.map((x) => x.codigo);

describe("busqueda de empresas", () => {
  it("normaliza tildes, mayúsculas y signos", () => {
    expect(normalizar("  FERRETERÍA  La-Sierra ")).toBe("ferreteria lasierra");
    expect(normalizar("B-12.345.674")).toBe("b12345674");
    expect(normalizar("Ñandú")).toBe("nandu");
  });

  it("sin texto devuelve todas, en su orden", () => {
    expect(filtrarEmpresas(EMPRESAS, "")).toBe(EMPRESAS);
    expect(filtrarEmpresas(EMPRESAS, "   ")).toBe(EMPRESAS);
  });

  it("busca por nombre sin tildes ni mayúsculas, por NIF con o sin signos y por código", () => {
    expect(codigos(filtrarEmpresas(EMPRESAS, "ferreteria"))).toEqual(["00151"]);
    expect(codigos(filtrarEmpresas(EMPRESAS, "ñandu"))).toEqual(["00200"]);
    expect(codigos(filtrarEmpresas(EMPRESAS, "b-12.345.674"))).toEqual(["00002"]);
    expect(codigos(filtrarEmpresas(EMPRESAS, "b12345674"))).toEqual(["00002"]);
    expect(codigos(filtrarEmpresas(EMPRESAS, "00150"))).toEqual(["00150"]);
    expect(codigos(filtrarEmpresas(EMPRESAS, "zzz"))).toEqual([]);
  });

  it("todas las palabras deben coincidir, en cualquier orden", () => {
    expect(codigos(filtrarEmpresas(EMPRESAS, "duero ribera"))).toEqual(["00150"]);
    expect(codigos(filtrarEmpresas(EMPRESAS, "ribera"))).toEqual(["00150", "00001"]);
  });

  it("pone primero el código o NIF exacto y después los nombres que empiezan por lo escrito", () => {
    expect(codigos(filtrarEmpresas(EMPRESAS, "150"))[0]).toBe("00150");
    expect(codigos(filtrarEmpresas(EMPRESAS, "1"))).toContain("00001");
    // «ribera» empieza el nombre de la 150 y está en medio en la 1, aunque la 1 vaya antes en la lista.
    expect(codigos(filtrarEmpresas(EMPRESAS, "ribera"))).toEqual(["00150", "00001"]);
    // A igualdad de puntos se conserva el orden de la lista.
    expect(codigos(filtrarEmpresas(EMPRESAS, "s"))).toEqual(codigos(EMPRESAS.filter((x) => normalizar(`${x.codigo} ${x.nombre} ${x.nif}`).includes("s"))).sort((a, b) => a.localeCompare(b)));
  });

  it("anota las recientes sin repetir y con máximo, e ignora las que ya no existen", () => {
    let r: string[] = [];
    for (const c of ["a", "b", "c", "d", "e", "f"]) r = anotarReciente(r, c);
    expect(r).toEqual(["f", "e", "d", "c", "b"]);
    expect(anotarReciente(r, "d")).toEqual(["d", "f", "e", "c", "b"]);
    expect(codigos(empresasRecientes(EMPRESAS, ["00200", "99999", "00001"]))).toEqual(["00200", "00001"]);
    expect(leerRecientes()).toEqual([]);
  });
});
