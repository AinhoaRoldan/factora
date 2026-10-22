import { describe, expect, it } from "vitest";
import { filtrarPorTexto } from "../empresas/busqueda";
import type { EstadoCertificado, ResumenCertificado } from "../tipos";
import {
  contarPorFiltro,
  cumpleFiltro,
  filtroDelAviso,
  marcarImportado,
  nombreDeFichero,
  ordenarCertificados,
  siguienteOrden,
  textoAviso,
  textoBloque,
  textoBusqueda,
  textoInforme,
  verCertificados,
  type VistaLista,
} from "./lista";

function cert(huella: string, titular: string, hasta: string, estado: EstadoCertificado, resto: Partial<ResumenCertificado> = {}): ResumenCertificado {
  return {
    huella,
    titular,
    nif_titular: null,
    entidad: null,
    nif_entidad: null,
    emisor: "AC FNMT Usuarios",
    numero_serie: "0a1b",
    valido_desde: "2024-01-01",
    valido_hasta: hasta,
    autenticacion_cliente: true,
    estado,
    clave_guardada: false,
    ...resto,
  };
}

const LISTA = [
  cert("a1", "Pérez López, Ana", "2027-05-01", { tipo: "vigente" }, { nif_titular: "12345671F", clave_guardada: true }),
  cert("b2", "Talleres Ribera SL", "2026-11-05", { tipo: "caduca_pronto", dias: 14 }, { entidad: "TALLERES RIBERA SL", nif_entidad: "B12345674", nif_titular: "75546719E" }),
  cert("c3", "Ñandú Hermanos CB", "2026-09-01", { tipo: "caducado" }, { emisor: "ACCV", numero_serie: "7f00ee" }),
  cert("d4", "Bodegas del Duero", "2026-10-30", { tipo: "caduca_pronto", dias: 8 }, { clave_guardada: true }),
  cert("e5", "Aún no válido SA", "2030-01-01", { tipo: "futuro" }),
];
const huellas = (l: ResumenCertificado[]) => l.map((c) => c.huella);
const vista = (parcial: Partial<VistaLista> = {}): VistaLista => ({ texto: "", filtro: "todos", soloHuellas: null, orden: null, ...parcial });

describe("busqueda de certificados", () => {
  it("busca por titular, NIF, entidad, emisor y numero de serie sin tildes ni mayusculas", () => {
    const busca = (t: string) => huellas(verCertificados(LISTA, vista({ texto: t })));
    expect(busca("perez")).toEqual(["a1"]);
    expect(busca("ñandu")).toEqual(["c3"]);
    expect(busca("nandu")).toEqual(["c3"]);
    expect(busca("12345671-f")).toEqual(["a1"]);
    expect(busca("b-12.345.674")).toEqual(["b2"]);
    expect(busca("talleres ribera")).toEqual(["b2"]);
    expect(busca("accv")).toEqual(["c3"]);
    expect(busca("7F00EE")).toEqual(["c3"]);
    expect(busca("fnmt")).toEqual(["a1", "b2", "d4", "e5"]);
    expect(busca("nadie")).toEqual([]);
  });

  it("exige todas las palabras, en cualquier orden", () => {
    expect(huellas(verCertificados(LISTA, vista({ texto: "ribera 75546719e" })))).toEqual(["b2"]);
    expect(huellas(verCertificados(LISTA, vista({ texto: "duero ribera" })))).toEqual([]);
    expect(textoBusqueda(LISTA[1])).toContain("TALLERES RIBERA SL");
  });

  it("el buscador generico conserva el orden y no toca la lista sin texto", () => {
    const l = ["Uno", "dos", "Tres"];
    expect(filtrarPorTexto(l, "  ", (x) => x)).toBe(l);
    expect(filtrarPorTexto(l, "ES", (x) => x)).toEqual(["Tres"]);
  });
});

describe("filtros rapidos", () => {
  it("cada filtro deja los que corresponden", () => {
    const con = (f: VistaLista["filtro"]) => huellas(verCertificados(LISTA, vista({ filtro: f })));
    expect(con("todos")).toEqual(["a1", "b2", "c3", "d4", "e5"]);
    expect(con("vigentes")).toEqual(["a1", "b2", "d4"]);
    expect(con("caducan")).toEqual(["b2", "d4"]);
    expect(con("caducados")).toEqual(["c3"]);
    expect(con("sin_clave")).toEqual(["b2", "c3", "e5"]);
  });

  it("cuenta cuantos hay en cada filtro", () => {
    expect(contarPorFiltro(LISTA)).toEqual({ todos: 5, vigentes: 3, caducan: 2, caducados: 1, sin_clave: 3 });
    expect(contarPorFiltro([])).toEqual({ todos: 0, vigentes: 0, caducan: 0, caducados: 0, sin_clave: 0 });
    expect(cumpleFiltro(LISTA[4], "vigentes")).toBe(false);
  });

  it("se combinan con el buscador y con «solo los de esta empresa»", () => {
    expect(huellas(verCertificados(LISTA, vista({ filtro: "caducan", texto: "bodegas" })))).toEqual(["d4"]);
    expect(huellas(verCertificados(LISTA, vista({ soloHuellas: new Set(["a1", "c3"]) })))).toEqual(["a1", "c3"]);
    expect(huellas(verCertificados(LISTA, vista({ soloHuellas: new Set(["a1", "c3"]), filtro: "caducados" })))).toEqual(["c3"]);
    expect(huellas(verCertificados(LISTA, vista({ soloHuellas: new Set() })))).toEqual([]);
  });
});

describe("orden por columna", () => {
  it("por titular ignora tildes y mayusculas, y se invierte", () => {
    const asc = ordenarCertificados(LISTA, { columna: "titular", descendente: false });
    expect(huellas(asc)).toEqual(["e5", "d4", "c3", "a1", "b2"]);
    expect(huellas(ordenarCertificados(LISTA, { columna: "titular", descendente: true }))).toEqual(["b2", "a1", "c3", "d4", "e5"]);
  });

  it("por caducidad pone primero la que vence antes", () => {
    expect(huellas(ordenarCertificados(LISTA, { columna: "caducidad", descendente: false }))).toEqual(["c3", "d4", "b2", "a1", "e5"]);
  });

  it("por estado pone primero lo mas urgente", () => {
    expect(huellas(ordenarCertificados(LISTA, { columna: "estado", descendente: false }))).toEqual(["c3", "d4", "b2", "e5", "a1"]);
  });

  it("no modifica la lista original y sin orden la devuelve tal cual", () => {
    const antes = huellas(LISTA);
    ordenarCertificados(LISTA, { columna: "estado", descendente: false });
    expect(huellas(LISTA)).toEqual(antes);
    expect(ordenarCertificados(LISTA, null)).toBe(LISTA);
  });

  it("pulsar una columna alterna ascendente, descendente y sin orden", () => {
    const a = siguienteOrden(null, "estado");
    expect(a).toEqual({ columna: "estado", descendente: false });
    const b = siguienteOrden(a, "estado");
    expect(b).toEqual({ columna: "estado", descendente: true });
    expect(siguienteOrden(b, "estado")).toBeNull();
    expect(siguienteOrden(b, "titular")).toEqual({ columna: "titular", descendente: false });
  });
});

describe("volumen", () => {
  it("buscar, filtrar y ordenar 2000 certificados (diez veces los de una gestoria grande) es instantaneo", () => {
    const muchos = Array.from({ length: 2000 }, (_, i) =>
      cert(`h${i}`, `Apellido${i % 97} Nombre${i}, Ana`, `20${26 + (i % 5)}-0${1 + (i % 9)}-15`, { tipo: i % 7 === 0 ? "caducado" : "vigente" }, { nif_titular: `${10000000 + i}X` }),
    );
    const t = performance.now();
    for (let i = 0; i < 20; i++) verCertificados(muchos, vista({ texto: "apellido5 ana", filtro: "vigentes", orden: { columna: "estado", descendente: false } }));
    const porBusqueda = (performance.now() - t) / 20;
    console.log(`2000 certificados: ${porBusqueda.toFixed(1)} ms por búsqueda`);
    expect(porBusqueda).toBeLessThan(400);
  });
});

describe("aviso de caducidad", () => {
  it("no avisa si no hay nada", () => {
    expect(textoAviso({ caducados: 0, caducan_pronto: 0, total: 200 })).toBeNull();
    expect(filtroDelAviso({ caducados: 0, caducan_pronto: 0, total: 0 })).toBeNull();
  });

  it("redacta en singular y plural", () => {
    expect(textoAviso({ caducados: 1, caducan_pronto: 0, total: 5 })).toBe("1 certificado ya ha caducado.");
    expect(textoAviso({ caducados: 4, caducan_pronto: 0, total: 5 })).toBe("4 certificados ya han caducado.");
    expect(textoAviso({ caducados: 0, caducan_pronto: 1, total: 5 })).toBe("1 certificado caduca en 30 días.");
    expect(textoAviso({ caducados: 0, caducan_pronto: 7, total: 5 })).toBe("7 certificados caducan en 30 días.");
    expect(textoAviso({ caducados: 2, caducan_pronto: 3, total: 5 })).toBe("2 certificados ya han caducado y 3 certificados caducan en 30 días.");
  });

  it("enlaza al filtro de lo mas grave", () => {
    expect(filtroDelAviso({ caducados: 2, caducan_pronto: 3, total: 9 })).toBe("caducados");
    expect(filtroDelAviso({ caducados: 0, caducan_pronto: 3, total: 9 })).toBe("caducan");
  });
});

describe("informe tras importar a mano un fichero fallido", () => {
  const informe = {
    importados: 2,
    ya_estaban: 0,
    clave_incorrecta: 2,
    ilegibles: 1,
    ficheros: [
      { ruta: "/c/a.p12", situacion: "importado" as const, huella: "a", titular: "A", motivo: null },
      { ruta: "/c/b.p12", situacion: "clave_incorrecta" as const, huella: null, titular: null, motivo: null },
      { ruta: "/c/c.p12", situacion: "clave_incorrecta" as const, huella: null, titular: null, motivo: null },
      { ruta: "/c/d.p12", situacion: "ilegible" as const, huella: null, titular: null, motivo: "roto" },
    ],
  };

  it("pasa el fichero a importado y ajusta las cuentas", () => {
    const nuevo = marcarImportado(informe, "/c/b.p12", "bb", "B");
    expect(nuevo.importados).toBe(3);
    expect(nuevo.clave_incorrecta).toBe(1);
    expect(nuevo.ficheros[1]).toMatchObject({ situacion: "importado", huella: "bb", titular: "B" });
    expect(informe.clave_incorrecta).toBe(2);
  });

  it("no cambia nada si el fichero ya estaba importado o no existe", () => {
    expect(marcarImportado(informe, "/c/a.p12", "x", "X")).toBe(informe);
    expect(marcarImportado(informe, "/c/z.p12", "x", "X")).toBe(informe);
  });

  it("saca el nombre del fichero de una ruta de Unix o de Windows", () => {
    expect(nombreDeFichero("/home/ana/certs/ana.p12")).toBe("ana.p12");
    expect(nombreDeFichero("C:\\certs\\ana.pfx")).toBe("ana.pfx");
    expect(nombreDeFichero("ana.p12")).toBe("ana.p12");
  });
});

describe("resultado de una accion en bloque", () => {
  it("cuenta lo hecho y lo omitido", () => {
    expect(textoBloque({ accion: "eliminar", correctos: 1, omitidos: 0, fallidos: [] })).toEqual({ ok: true, texto: "1 certificado eliminado." });
    expect(textoBloque({ accion: "eliminar", correctos: 12, omitidos: 0, fallidos: [] }).texto).toBe("12 certificados eliminados.");
    expect(textoBloque({ accion: "olvidar_claves", correctos: 4, omitidos: 2, fallidos: [] }).texto).toBe("Contraseña olvidada en 4 (2 no la tenían recordada).");
    expect(textoBloque({ accion: "comprobar", correctos: 5, omitidos: 3, fallidos: [] }).texto).toBe(
      "5 se pueden usar hoy; 3 sin contraseña recordada (hay que comprobarlos de uno en uno).",
    );
  });

  it("cuenta los fallos y enseña los tres primeros", () => {
    const f = (n: number) => ({ huella: `hh${n}`.padEnd(10, "0"), titular: n === 4 ? "" : `T${n}`, motivo: "caducado" });
    const r = textoBloque({ accion: "comprobar", correctos: 1, omitidos: 0, fallidos: [f(1), f(2), f(3), f(4), f(5)] });
    expect(r.ok).toBe(false);
    expect(r.texto).toBe("1 se puede usar hoy. 5 han fallado: T1: caducado; T2: caducado; T3: caducado y 2 más.");
    expect(textoBloque({ accion: "eliminar", correctos: 0, omitidos: 0, fallidos: [f(4)] }).texto).toContain("hh400000: caducado");
  });
});

describe("informe de importar una carpeta", () => {
  it("resume las cuatro situaciones", () => {
    expect(textoInforme({ importados: 190, ya_estaban: 6, clave_incorrecta: 3, ilegibles: 1 })).toBe(
      "190 importados · 6 ya estaban · 3 con otra contraseña · 1 ilegible",
    );
    expect(textoInforme({ importados: 1, ya_estaban: 1, clave_incorrecta: 0, ilegibles: 0 })).toBe("1 importado · 1 ya estaba · 0 con otra contraseña · 0 ilegibles");
  });
});
