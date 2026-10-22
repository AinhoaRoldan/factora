// Pantalla «Todas las empresas» de Veri*factu: filtrar, ordenar y resumir en texto el envío a la AEAT
// de cada empresa (puro, para poder probarlo).

import { filtrarEmpresas } from "../empresas/busqueda";
import type { ResumenEnvioEmpresa, SituacionCertificado } from "../tipos";
import { estadoEnvio, textoEspera, type Tono } from "./envio";

export type ClaveOrden = "empresa" | "codigo" | "pendientes" | "por_subsanar" | "problemas";

/** Filtra por nombre, código o NIF (como el buscador de empresas) y, si se pide, deja solo las que necesitan atención. */
export function filtrarFilas(filas: ResumenEnvioEmpresa[], texto: string, soloProblemas: boolean): ResumenEnvioEmpresa[] {
  const encontradas = filtrarEmpresas(filas, texto);
  return soloProblemas ? encontradas.filter((f) => f.con_problemas) : encontradas;
}

/** Cuánto pesa una fila en el orden «problemas»: lo peor primero. */
function gravedad(f: ResumenEnvioEmpresa): number {
  return (f.error ? 8 : 0) + (f.por_subsanar > 0 ? 4 : 0) + (f.incidencia ? 2 : 0) + (f.con_problemas ? 1 : 0);
}

/** Ordena una copia. Con `ascendente` falso, los números van de mayor a menor y los textos de Z a A. */
export function ordenarFilas(filas: ResumenEnvioEmpresa[], clave: ClaveOrden, ascendente: boolean): ResumenEnvioEmpresa[] {
  const valor = (f: ResumenEnvioEmpresa): number | string => {
    switch (clave) {
      case "empresa":
        return f.nombre.toLocaleLowerCase("es");
      case "codigo":
        return f.codigo;
      case "pendientes":
        return f.pendientes;
      case "por_subsanar":
        return f.por_subsanar;
      case "problemas":
        return gravedad(f);
    }
  };
  const signo = ascendente ? 1 : -1;
  return [...filas].sort((a, b) => {
    const x = valor(a);
    const y = valor(b);
    const orden = typeof x === "string" && typeof y === "string" ? x.localeCompare(y, "es") : (x as number) - (y as number);
    return orden * signo || a.codigo.localeCompare(b.codigo);
  });
}

export function textoCertificado(c: SituacionCertificado | null): { texto: string; tono: Tono } {
  switch (c?.tipo) {
    case undefined:
      return { texto: "–", tono: "neutro" };
    case "vigente":
      return { texto: "Vigente", tono: "bien" };
    case "caduca_pronto":
      return { texto: c.dias <= 0 ? "Caduca hoy" : c.dias === 1 ? "Caduca mañana" : `Caduca en ${c.dias} días`, tono: "aviso" };
    case "caducado":
      return { texto: "Caducado", tono: "mal" };
    case "futuro":
      return { texto: "Aún no vale", tono: "mal" };
    case "ajeno":
      return { texto: "No es del titular", tono: "mal" };
    case "no_encontrado":
      return { texto: "Ya no está", tono: "mal" };
    case "sin_contrasena":
      return { texto: "Sin contraseña", tono: "aviso" };
    case "sin_certificado":
      return { texto: "Sin certificado", tono: "neutro" };
    case "no_disponible":
      return { texto: "No disponible", tono: "neutro" };
  }
}

/** Qué hace el envío automático de la empresa, en una frase corta y con su tono. */
export function textoEnvioEmpresa(f: ResumenEnvioEmpresa): { texto: string; tono: Tono } {
  if (f.error || !f.decision) return { texto: "No se pudo leer la empresa", tono: "mal" };
  if (f.incidencia) return { texto: "Incidencia en el envío", tono: "mal" };
  const d = f.decision;
  switch (d.tipo) {
    case "desactivado":
      return { texto: f.pendientes > 0 ? "Apagado, con pendientes" : "Apagado", tono: "neutro" };
    case "al_dia":
      return { texto: "Al día", tono: "bien" };
    case "esperar":
      return { texto: `Enviará en ${textoEspera(d.segundos)}`, tono: "aviso" };
    case "bloqueado":
      return { texto: "No puede enviar solo", tono: "mal" };
    case "enviar":
      return { texto: "Enviando", tono: "aviso" };
  }
}

/** Fecha y estado de lo último que contestó (o no) la AEAT, o `null` si no ha enviado nunca. */
export function ultimaRespuesta(f: ResumenEnvioEmpresa): { fecha: string; texto: string; tono: Tono } | null {
  const e = f.ultima_respuesta;
  if (!e) return null;
  return { fecha: e.fecha_hora.slice(0, 19), ...estadoEnvio(e) };
}

/** Cuántas empresas necesitan atención, para el contador. */
export function contarProblemas(filas: ResumenEnvioEmpresa[]): number {
  return filas.filter((f) => f.con_problemas).length;
}
