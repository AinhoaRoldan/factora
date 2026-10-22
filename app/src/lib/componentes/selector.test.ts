import { describe, expect, it } from "vitest";
import {
  anadirTecla,
  BUSQUEDA_VACIA,
  borrarTecla,
  esTeclaDeTexto,
  filtraLista,
  filtrar,
  normalizar,
  PAUSA_BUSQUEDA_MS,
  resumenFiltro,
  saltar,
  UMBRAL_FILTRO,
} from "./selector";

const opciones = ["Contado", "Cheque", "Transferencia", "Tarjeta", "Domiciliación", "Cobro a 30 días"].map((etiqueta, i) => ({ valor: i, etiqueta }));

describe("normalizar", () => {
  it("quita tildes y mayúsculas", () => {
    expect(normalizar("Domiciliación")).toBe("domiciliacion");
    expect(normalizar("ÁÉÍ")).toBe("aei");
  });
});

describe("filtraLista", () => {
  it("solo filtra cuando pasa del umbral", () => {
    expect(filtraLista(UMBRAL_FILTRO)).toBe(false);
    expect(filtraLista(UMBRAL_FILTRO + 1)).toBe(true);
  });
});

describe("anadirTecla / borrarTecla", () => {
  it("acumula lo escrito mientras no haya pausa", () => {
    const a = anadirTecla(BUSQUEDA_VACIA, "t", 1000, false);
    const b = anadirTecla(a, "r", 1000 + PAUSA_BUSQUEDA_MS, false);
    expect(b.texto).toBe("tr");
  });
  it("empieza de nuevo tras una pausa en las listas cortas", () => {
    const a = anadirTecla(BUSQUEDA_VACIA, "t", 1000, false);
    expect(anadirTecla(a, "c", 1000 + PAUSA_BUSQUEDA_MS + 1, false).texto).toBe("c");
  });
  it("lo escrito se queda en las listas que filtran", () => {
    const a = anadirTecla(BUSQUEDA_VACIA, "t", 1000, true);
    expect(anadirTecla(a, "r", 60_000, true).texto).toBe("tr");
  });
  it("borra la última letra (también con tildes y emojis)", () => {
    expect(borrarTecla({ texto: "tra", instante: 1 }, 2).texto).toBe("tr");
    expect(borrarTecla({ texto: "ñ😀", instante: 1 }, 2).texto).toBe("ñ");
    expect(borrarTecla(BUSQUEDA_VACIA, 2).texto).toBe("");
  });
});

describe("esTeclaDeTexto", () => {
  const tecla = (key: string, extra = {}) => ({ key, ctrlKey: false, metaKey: false, altKey: false, ...extra });
  it("distingue letras de teclas de control y atajos", () => {
    expect(esTeclaDeTexto(tecla("a"))).toBe(true);
    expect(esTeclaDeTexto(tecla("ñ"))).toBe(true);
    expect(esTeclaDeTexto(tecla("5"))).toBe(true);
    expect(esTeclaDeTexto(tecla("Enter"))).toBe(false);
    expect(esTeclaDeTexto(tecla("ArrowDown"))).toBe(false);
    expect(esTeclaDeTexto(tecla("a", { ctrlKey: true }))).toBe(false);
    expect(esTeclaDeTexto(tecla("a", { altKey: true }))).toBe(false);
  });
});

describe("filtrar", () => {
  it("devuelve todo si no se ha escrito nada", () => {
    expect(filtrar(opciones, "  ")).toEqual(opciones);
  });
  it("busca sin tildes ni mayúsculas, por cualquier parte", () => {
    expect(filtrar(opciones, "domicilia").map((o) => o.etiqueta)).toEqual(["Domiciliación"]);
    expect(filtrar(opciones, "ARJ").map((o) => o.etiqueta)).toEqual(["Tarjeta"]);
  });
  it("exige todas las palabras y pone primero las que empiezan por lo escrito", () => {
    expect(filtrar(opciones, "co").map((o) => o.etiqueta)).toEqual(["Contado", "Cobro a 30 días"]);
    expect(filtrar(opciones, "cobro 30").map((o) => o.etiqueta)).toEqual(["Cobro a 30 días"]);
    expect(filtrar(opciones, "zzz")).toEqual([]);
  });
  it("lo que empieza por el texto va antes que lo que solo lo contiene", () => {
    const lista = [{ etiqueta: "Pago a tarjeta" }, { etiqueta: "Tarjeta" }];
    expect(filtrar(lista, "tarj").map((o) => o.etiqueta)).toEqual(["Tarjeta", "Pago a tarjeta"]);
  });
});

describe("saltar", () => {
  const etiquetas = opciones.map((o) => o.etiqueta);
  it("una letra salta a la siguiente que empieza por ella, dando la vuelta", () => {
    expect(saltar(etiquetas, 0, "c")).toBe(1);
    expect(saltar(etiquetas, 1, "c")).toBe(5);
    expect(saltar(etiquetas, 5, "c")).toBe(0);
  });
  it("la misma letra repetida recorre las que empiezan por ella", () => {
    expect(saltar(etiquetas, 0, "cc")).toBe(1);
  });
  it("varias letras buscan la primera que empieza por todas, desde la activa", () => {
    expect(saltar(etiquetas, 0, "ch")).toBe(1);
    expect(saltar(etiquetas, 5, "co")).toBe(5);
    expect(saltar(etiquetas, 0, "tr")).toBe(2);
    expect(saltar(etiquetas, 0, "dom")).toBe(4);
  });
  it("ignora tildes y mayúsculas", () => {
    expect(saltar(etiquetas, 0, "DOMICILIACION")).toBe(4);
  });
  it("-1 si ninguna empieza por lo escrito o no hay nada escrito", () => {
    expect(saltar(etiquetas, 0, "xyz")).toBe(-1);
    expect(saltar(etiquetas, 0, "")).toBe(-1);
    expect(saltar([], 0, "a")).toBe(-1);
  });
});

describe("resumenFiltro", () => {
  it("dice cuántas opciones quedan", () => {
    expect(resumenFiltro(0, 20)).toBe("Ninguna opción coincide");
    expect(resumenFiltro(20, 20)).toBe("20 opciones");
    expect(resumenFiltro(3, 20)).toBe("3 de 20 opciones");
  });
});
