// Lógica pura de la lista de certificados: búsqueda, filtros rápidos, orden por columna y texto
// del aviso de caducidad. Sin Svelte ni llamadas al backend para poder probarla sola.

import { filtrarPorTexto } from "../empresas/busqueda";
import type { InformeCarpeta, ResultadoEnBloque, ResumenCaducidades, ResumenCertificado } from "../tipos";

export type FiltroEstado = "todos" | "vigentes" | "caducan" | "caducados" | "sin_clave";

export const FILTROS: { valor: FiltroEstado; etiqueta: string }[] = [
  { valor: "todos", etiqueta: "Todos" },
  { valor: "vigentes", etiqueta: "Vigentes" },
  { valor: "caducan", etiqueta: "Caducan pronto" },
  { valor: "caducados", etiqueta: "Caducados" },
  { valor: "sin_clave", etiqueta: "Sin contraseña recordada" },
];

/** «Vigentes» son los que se pueden usar hoy (incluye los que caducan pronto). */
export function cumpleFiltro(c: ResumenCertificado, filtro: FiltroEstado): boolean {
  switch (filtro) {
    case "todos":
      return true;
    case "vigentes":
      return c.estado.tipo === "vigente" || c.estado.tipo === "caduca_pronto";
    case "caducan":
      return c.estado.tipo === "caduca_pronto";
    case "caducados":
      return c.estado.tipo === "caducado";
    case "sin_clave":
      return !c.clave_guardada;
  }
}

/** Cuántos certificados cumplen cada filtro (para enseñarlo en las etiquetas). */
export function contarPorFiltro(lista: ResumenCertificado[]): Record<FiltroEstado, number> {
  const cuenta: Record<FiltroEstado, number> = { todos: 0, vigentes: 0, caducan: 0, caducados: 0, sin_clave: 0 };
  for (const c of lista) for (const f of FILTROS) if (cumpleFiltro(c, f.valor)) cuenta[f.valor]++;
  return cuenta;
}

/** Todo lo que se puede buscar de un certificado: titular, NIF, entidad, NIF de la entidad, emisor y nº de serie. */
export function textoBusqueda(c: ResumenCertificado): string {
  return [c.titular, c.nif_titular, c.entidad, c.nif_entidad, c.emisor, c.numero_serie].filter(Boolean).join(" ");
}

export type Columna = "titular" | "caducidad" | "estado";

export interface Orden {
  columna: Columna;
  descendente: boolean;
}

/** Cuanto menor, más urgente: caducado, caduca pronto (por días), aún no válido, vigente. */
function gravedad(c: ResumenCertificado): number {
  switch (c.estado.tipo) {
    case "caducado":
      return 0;
    case "caduca_pronto":
      return 1;
    case "futuro":
      return 2;
    case "vigente":
      return 3;
  }
}

const comparar = (a: string, b: string) => a.localeCompare(b, "es", { sensitivity: "base" });

function compararPor(columna: Columna, a: ResumenCertificado, b: ResumenCertificado): number {
  switch (columna) {
    case "titular":
      return comparar(a.titular, b.titular) || a.valido_hasta.localeCompare(b.valido_hasta);
    case "caducidad":
      return a.valido_hasta.localeCompare(b.valido_hasta) || comparar(a.titular, b.titular);
    case "estado":
      return gravedad(a) - gravedad(b) || a.valido_hasta.localeCompare(b.valido_hasta) || comparar(a.titular, b.titular);
  }
}

/** Copia ordenada; sin orden devuelve la lista tal cual (la del almacén, por titular). */
export function ordenarCertificados(lista: ResumenCertificado[], orden: Orden | null): ResumenCertificado[] {
  if (!orden) return lista;
  const signo = orden.descendente ? -1 : 1;
  return [...lista].sort((a, b) => signo * compararPor(orden.columna, a, b));
}

/** Siguiente orden al pulsar una columna: ascendente, descendente y, a la tercera, sin orden. */
export function siguienteOrden(actual: Orden | null, columna: Columna): Orden | null {
  if (actual?.columna !== columna) return { columna, descendente: false };
  return actual.descendente ? null : { columna, descendente: true };
}

export interface VistaLista {
  texto: string;
  filtro: FiltroEstado;
  /** Si se da, solo los certificados con estas huellas (los de la empresa abierta). */
  soloHuellas: Set<string> | null;
  orden: Orden | null;
}

/** Lo que se ve: restringido a la empresa, filtrado, buscado y ordenado. */
export function verCertificados(lista: ResumenCertificado[], vista: VistaLista): ResumenCertificado[] {
  const delFiltro = lista.filter((c) => (!vista.soloHuellas || vista.soloHuellas.has(c.huella)) && cumpleFiltro(c, vista.filtro));
  return ordenarCertificados(filtrarPorTexto(delFiltro, vista.texto, textoBusqueda), vista.orden);
}

const plural = (n: number, uno: string, varios: string) => `${n} ${n === 1 ? uno : varios}`;

/** Texto del aviso permanente, o null si no hay nada de lo que avisar. */
export function textoAviso(r: ResumenCaducidades): string | null {
  const { caducados, caducan_pronto: pronto } = r;
  if (caducados + pronto === 0) return null;
  const partes: string[] = [];
  if (caducados > 0) partes.push(caducados === 1 ? "1 certificado ya ha caducado" : `${caducados} certificados ya han caducado`);
  if (pronto > 0) partes.push(`${plural(pronto, "certificado caduca", "certificados caducan")} en 30 días`);
  return `${partes.join(" y ")}.`;
}

/** Filtro con el que enseñar el aviso: lo más grave primero (los caducados). */
export function filtroDelAviso(r: ResumenCaducidades): FiltroEstado | null {
  if (r.caducados > 0) return "caducados";
  return r.caducan_pronto > 0 ? "caducan" : null;
}

/** Resumen corto de un informe de importar una carpeta. */
export function textoInforme(i: { importados: number; ya_estaban: number; clave_incorrecta: number; ilegibles: number }): string {
  const partes = [
    plural(i.importados, "importado", "importados"),
    `${i.ya_estaban} ya ${i.ya_estaban === 1 ? "estaba" : "estaban"}`,
    `${i.clave_incorrecta} con otra contraseña`,
    plural(i.ilegibles, "ilegible", "ilegibles"),
  ];
  return partes.join(" · ");
}

/** Resultado de una acción en bloque, en una frase (ok = no ha fallado ninguno). */
export function textoBloque(r: ResultadoEnBloque): { ok: boolean; texto: string } {
  const sin = r.omitidos > 0 ? r.omitidos : 0;
  let texto: string;
  switch (r.accion) {
    case "eliminar":
      texto = `${plural(r.correctos, "certificado eliminado", "certificados eliminados")}.`;
      break;
    case "olvidar_claves":
      texto = `Contraseña olvidada en ${r.correctos}` + (sin ? ` (${sin} no la tenían recordada)` : "") + ".";
      break;
    case "comprobar":
      texto =
        `${plural(r.correctos, "se puede usar hoy", "se pueden usar hoy")}` +
        (sin ? `; ${sin} sin contraseña recordada (hay que comprobarlos de uno en uno)` : "") +
        ".";
      break;
  }
  if (r.fallidos.length > 0) {
    const algunos = r.fallidos
      .slice(0, 3)
      .map((f) => `${f.titular || f.huella.slice(0, 8)}: ${f.motivo}`)
      .join("; ");
    const mas = r.fallidos.length > 3 ? ` y ${r.fallidos.length - 3} más` : "";
    texto += ` ${plural(r.fallidos.length, "ha fallado", "han fallado")}: ${algunos}${mas}.`;
  }
  return { ok: r.fallidos.length === 0, texto };
}

/** El informe tras importar a mano uno de los ficheros que habían fallado (contraseña o lectura). */
export function marcarImportado(informe: InformeCarpeta, ruta: string, huella: string, titular: string): InformeCarpeta {
  const fichero = informe.ficheros.find((f) => f.ruta === ruta);
  if (!fichero || (fichero.situacion !== "clave_incorrecta" && fichero.situacion !== "ilegible")) return informe;
  const ficheros = informe.ficheros.map((f) => (f === fichero ? { ...f, situacion: "importado" as const, huella, titular, motivo: null } : f));
  return {
    ...informe,
    ficheros,
    importados: informe.importados + 1,
    clave_incorrecta: informe.clave_incorrecta - (fichero.situacion === "clave_incorrecta" ? 1 : 0),
    ilegibles: informe.ilegibles - (fichero.situacion === "ilegible" ? 1 : 0),
  };
}

/** Nombre del fichero de una ruta (con barras de Unix o de Windows). */
export function nombreDeFichero(ruta: string): string {
  return ruta.split(/[\\/]/).pop() || ruta;
}
