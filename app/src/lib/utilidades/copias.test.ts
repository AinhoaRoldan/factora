import { describe, expect, it } from "vitest";
import type { InfoCopia } from "../tipos";
import { SIN_FILTRO, empresasConCopias, filtrarCopias, hayFiltro, nombreFichero, tipoDe } from "./copias";

function copia(codigo: string, nombre: string, creada: string, extra: { ejercicio?: number; programada?: boolean } = {}): InfoCopia {
  return {
    ruta: `/datos/copias/${codigo}-${creada.replace(/\D/g, "")}.factora`,
    tamano: 1000,
    manifiesto: {
      formato: "factora-copia",
      version_formato: 1,
      version_aplicacion: "0.1.0",
      version_esquema: 1,
      creada,
      empresa: { codigo, nombre, nif: "B12345674", ejercicio: 2026 },
      ejercicio: extra.ejercicio ?? null,
      programada: extra.programada ?? false,
    },
  };
}

const COPIAS = [
  copia("00001", "Ferretería Sol", "2026-10-22T10:00:00"),
  copia("00001", "Ferretería Sol", "2026-10-21T03:00:00", { programada: true }),
  copia("00002", "Panadería Luna", "2026-10-20T23:59:59", { programada: true }),
  copia("00002", "Panadería Luna", "2026-09-30T08:00:00", { ejercicio: 2025 }),
  copia("00003", "Ñandú Hermanos", "2026-10-01T00:00:00"),
];
const rutas = (l: InfoCopia[]) => l.map((c) => nombreFichero(c.ruta));

describe("filtrar copias", () => {
  it("sin filtro devuelve todas y no hay filtro puesto", () => {
    expect(filtrarCopias(COPIAS, SIN_FILTRO)).toHaveLength(5);
    expect(hayFiltro(SIN_FILTRO)).toBe(false);
  });

  it("busca por empresa (nombre sin tildes, código) y por fichero", () => {
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, texto: "ferreteria" })).toHaveLength(2);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, texto: "nandu" })).toHaveLength(1);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, texto: "00002 luna" })).toHaveLength(2);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, texto: "20261001" })).toHaveLength(1);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, texto: "inexistente" })).toHaveLength(0);
  });

  it("filtra por empresa exacta", () => {
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, empresa: "00002" })).toHaveLength(2);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, empresa: "0002" })).toHaveLength(0);
  });

  it("filtra por fechas con los dos extremos incluidos", () => {
    const octubre = filtrarCopias(COPIAS, { ...SIN_FILTRO, desde: "2026-10-01", hasta: "2026-10-20" });
    expect(rutas(octubre)).toEqual(["00002-20261020235959.factora", "00003-20261001000000.factora"]);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, desde: "2026-10-22" })).toHaveLength(1);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, hasta: "2026-09-30" })).toHaveLength(1);
  });

  it("distingue manuales, programadas y de ejercicio", () => {
    expect(COPIAS.map(tipoDe)).toEqual(["manuales", "programadas", "programadas", "ejercicio", "manuales"]);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, tipo: "programadas" })).toHaveLength(2);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, tipo: "ejercicio" })).toHaveLength(1);
    expect(filtrarCopias(COPIAS, { ...SIN_FILTRO, tipo: "manuales" })).toHaveLength(2);
  });

  it("combina los filtros", () => {
    const f = { ...SIN_FILTRO, texto: "luna", tipo: "programadas" as const, desde: "2026-10-01" };
    expect(filtrarCopias(COPIAS, f)).toHaveLength(1);
    expect(hayFiltro(f)).toBe(true);
  });

  it("cuenta las copias de cada empresa", () => {
    expect(empresasConCopias(COPIAS)).toEqual([
      { codigo: "00001", nombre: "Ferretería Sol", copias: 2 },
      { codigo: "00002", nombre: "Panadería Luna", copias: 2 },
      { codigo: "00003", nombre: "Ñandú Hermanos", copias: 1 },
    ]);
  });
});
