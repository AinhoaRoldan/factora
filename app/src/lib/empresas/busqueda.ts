// Búsqueda de empresas por nombre, código o NIF (para elegir entre decenas o cientos) y lista de
// las últimas usadas. Todo puro salvo leer y guardar las recientes, que usa localStorage y no falla
// si no está disponible.

import type { ResumenEmpresa } from "../tipos";

/** Minúsculas, sin tildes y sin signos que no ayudan a buscar (puntos, guiones, barras). */
export function normalizar(texto: string): string {
  return texto
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/[.\-_/]/g, "")
    .replace(/\s+/g, " ")
    .trim();
}

/** ¿`paja` contiene todas las palabras de `texto` (en cualquier orden, sin tildes ni mayúsculas)? Sin texto, sí. */
export function contieneTodas(paja: string, texto: string): boolean {
  const buscado = normalizar(texto);
  if (buscado === "") return true;
  const normalizada = normalizar(paja);
  return buscado.split(" ").every((p) => normalizada.includes(p));
}

/** 0: coincide exactamente con el código o el NIF; 1: el nombre empieza por lo escrito; 2: el resto. */
function puntuar(e: Pick<ResumenEmpresa, "codigo" | "nombre" | "nif">, palabras: string[], texto: string): number {
  const codigo = normalizar(e.codigo);
  const nif = normalizar(e.nif);
  const nombre = normalizar(e.nombre);
  if (texto === codigo || texto === nif || (/^\d+$/.test(texto) && Number(texto) === Number(e.codigo))) return 0;
  return nombre.startsWith(palabras[0]) ? 1 : 2;
}

/**
 * Empresas que contienen todas las palabras escritas (en cualquier orden) en su nombre, código o NIF.
 * Sin texto devuelve todas. Las mejores coincidencias van primero y, a igualdad, se conserva el orden.
 */
export function filtrarEmpresas<T extends Pick<ResumenEmpresa, "codigo" | "nombre" | "nif">>(empresas: T[], texto: string): T[] {
  const buscado = normalizar(texto);
  if (buscado === "") return empresas;
  const palabras = buscado.split(" ");
  return empresas
    .map((e, i) => ({ e, i, paja: normalizar(`${e.codigo} ${e.nombre} ${e.nif}`) }))
    .filter(({ paja }) => palabras.every((p) => paja.includes(p)))
    .map((x) => ({ ...x, puntos: puntuar(x.e, palabras, buscado) }))
    .sort((a, b) => a.puntos - b.puntos || a.i - b.i)
    .map((x) => x.e);
}

export type OrdenEmpresas = "codigo" | "nombre" | "recientes";

export const ORDENES_EMPRESAS: { valor: OrdenEmpresas; etiqueta: string }[] = [
  { valor: "codigo", etiqueta: "Código" },
  { valor: "nombre", etiqueta: "Nombre" },
  { valor: "recientes", etiqueta: "Recientes" },
];

/**
 * Copia ordenada de las empresas: por código, por nombre (sin tildes ni mayúsculas) o por la última
 * vez que se escribió en ellas (la más reciente primero; las que no tienen fecha, al final).
 */
export function ordenarEmpresas(empresas: ResumenEmpresa[], orden: OrdenEmpresas): ResumenEmpresa[] {
  const porCodigo = (a: ResumenEmpresa, b: ResumenEmpresa) => a.codigo.localeCompare(b.codigo);
  const copia = [...empresas];
  switch (orden) {
    case "nombre":
      return copia.sort((a, b) => normalizar(a.nombre).localeCompare(normalizar(b.nombre), "es") || porCodigo(a, b));
    case "recientes":
      return copia.sort((a, b) => (b.modificada ?? "").localeCompare(a.modificada ?? "") || porCodigo(a, b));
    default:
      return copia.sort(porCodigo);
  }
}

const CLAVE_ORDEN = "factora.empresas.orden";

export function leerOrden(): OrdenEmpresas {
  try {
    const valor = localStorage.getItem(CLAVE_ORDEN);
    return ORDENES_EMPRESAS.some((o) => o.valor === valor) ? (valor as OrdenEmpresas) : "codigo";
  } catch {
    return "codigo";
  }
}

export function guardarOrden(orden: OrdenEmpresas) {
  try {
    localStorage.setItem(CLAVE_ORDEN, orden);
  } catch {
    // Sin almacenamiento: el orden solo vale mientras la ventana está abierta.
  }
}

const MAXIMO_RECIENTES = 5;
const CLAVE = "factora.empresas.recientes";

/** Pone `codigo` el primero de los recientes, sin repetirlo y con un máximo. */
export function anotarReciente(recientes: string[], codigo: string): string[] {
  return [codigo, ...recientes.filter((c) => c !== codigo)].slice(0, MAXIMO_RECIENTES);
}

/** Las empresas recientes, en orden, ignorando las que ya no existen. */
export function empresasRecientes(empresas: ResumenEmpresa[], recientes: string[]): ResumenEmpresa[] {
  return recientes.flatMap((c) => empresas.filter((e) => e.codigo === c));
}

export function leerRecientes(): string[] {
  try {
    const valor: unknown = JSON.parse(localStorage.getItem(CLAVE) ?? "[]");
    return Array.isArray(valor) ? valor.filter((c): c is string => typeof c === "string").slice(0, MAXIMO_RECIENTES) : [];
  } catch {
    return [];
  }
}

export function guardarReciente(codigo: string) {
  try {
    localStorage.setItem(CLAVE, JSON.stringify(anotarReciente(leerRecientes(), codigo)));
  } catch {
    // Sin almacenamiento (ventana privada…): simplemente no se recuerdan.
  }
}

/**
 * Elementos que contienen todas las palabras escritas (en cualquier orden, sin tildes ni
 * mayúsculas ni signos) en el texto que da `paja`. Sin texto devuelve la lista tal cual y
 * conserva el orden. Sirve para cualquier lista (certificados, copias…).
 */
export function filtrarPorTexto<T>(elementos: T[], texto: string, paja: (elemento: T) => string): T[] {
  const buscado = normalizar(texto);
  if (buscado === "") return elementos;
  const palabras = buscado.split(" ");
  return elementos.filter((e) => {
    const p = normalizar(paja(e));
    return palabras.every((palabra) => p.includes(palabra));
  });
}
