// Textos y colores del envío a la AEAT (puros, para poder probarlos).

import type { EnvioAeat, EstadoEnvioAeat, EstadoEnvioAutomatico, EstadoRegistroAeat, SituacionRegistro } from "../tipos";

export type Tono = "bien" | "aviso" | "mal" | "neutro";

export const COLOR_TONO: Record<Tono, string> = {
  bien: "var(--estado-cobrada)",
  aviso: "var(--estado-pendiente)",
  mal: "var(--estado-vencida)",
  neutro: "var(--estado-borrador)",
};

export function estadoEnvio(envio: EnvioAeat): { texto: string; tono: Tono } {
  const estado: EstadoEnvioAeat | null = envio.estado;
  if (estado === null) return { texto: "Sin respuesta", tono: "mal" };
  if (estado === "correcto") return { texto: "Correcto", tono: "bien" };
  if (estado === "parcialmente_correcto") return { texto: "Parcial", tono: "aviso" };
  return { texto: "Rechazado", tono: "mal" };
}

export function estadoRegistro(estado: EstadoRegistroAeat | undefined): { texto: string; tono: Tono } {
  switch (estado) {
    case "correcto":
      return { texto: "Aceptado", tono: "bien" };
    case "aceptado_con_errores":
      return { texto: "Con errores", tono: "aviso" };
    case "incorrecto":
      return { texto: "Rechazado", tono: "mal" };
    default:
      return { texto: "Pendiente", tono: "neutro" };
  }
}

/** Situación de cada registro por id, para pintar la columna «AEAT» de la lista. */
export function situacionesPorRegistro(situaciones: SituacionRegistro[]): Map<number, SituacionRegistro> {
  return new Map(situaciones.map((s) => [s.registro_id, s]));
}

/** «1 min 30 s», «45 s»… para la espera entre envíos. */
export function textoEspera(segundos: number): string {
  if (segundos <= 0) return "ya se puede enviar";
  const minutos = Math.floor(segundos / 60);
  const resto = segundos % 60;
  return minutos === 0 ? `${resto} s` : resto === 0 ? `${minutos} min` : `${minutos} min ${resto} s`;
}

/** Texto del error de un registro rechazado o aceptado con errores. */
export function textoErrorRegistro(s: SituacionRegistro): string {
  const partes = [s.codigo_error !== null ? `Error ${s.codigo_error}` : null, s.descripcion_error].filter(Boolean);
  return partes.join(": ");
}

/** XML con sangría para leerlo (solo presentación: no se envía así). */
export function formatearXml(xml: string): string {
  const lineas: string[] = [];
  let nivel = 0;
  for (const trozo of xml.replace(/>\s*</g, ">\n<").split("\n")) {
    const cierre = /^<\//.test(trozo);
    if (cierre) nivel = Math.max(0, nivel - 1);
    lineas.push("  ".repeat(nivel) + trozo);
    const apertura = /^<[^/?!][^>]*>$/.test(trozo) && !/\/>$/.test(trozo) && !/<\/[^>]+>$/.test(trozo);
    if (apertura) nivel += 1;
  }
  return lineas.join("\n");
}

/** NIF sin espacios, guiones ni puntos y en mayúsculas, para compararlos. */
export function normalizarNif(nif: string): string {
  return nif.replace(/[\s.-]/g, "").toUpperCase();
}

/** El certificado es de ese NIF, como persona o como entidad representada (igual que el backend). */
export function certificadoSirvePara(c: { nif_titular: string | null; nif_entidad: string | null }, nif: string): boolean {
  const buscado = normalizarNif(nif);
  return buscado !== "" && [c.nif_titular, c.nif_entidad].some((n) => n !== null && normalizarNif(n) === buscado);
}

/** Qué decir (y con qué tono) del envío a la AEAT; `null` = no hace falta avisar de nada. */
export function avisoAutomatico(e: EstadoEnvioAutomatico): { texto: string; grave: boolean } | null {
  const partes: string[] = [];
  if (e.por_subsanar > 0) {
    const registros = e.por_subsanar === 1 ? "1 registro rechazado o con errores" : `${e.por_subsanar} registros rechazados o con errores`;
    partes.push(`La AEAT ha devuelto ${registros}: corrígelo en Veri*factu → Envío a la AEAT.`);
  }
  if (e.activado && e.pendientes > 0) {
    const registros = `${e.pendientes} ${e.pendientes === 1 ? "registro de facturación" : "registros de facturación"}`;
    if (e.decision.tipo === "bloqueado") {
      partes.push(`${registros} sin remitir a la AEAT: ${e.decision.motivo}.`);
    } else if (e.incidencia) {
      const reintento = e.decision.tipo === "esperar" ? ` Se reintentará en ${textoEspera(e.decision.segundos)}.` : "";
      partes.push(`Incidencia en el envío a la AEAT: faltan ${registros} por remitir.${e.ultimo_error ? ` ${e.ultimo_error}` : ""}${reintento}`);
    }
  }
  return partes.length > 0 ? { texto: partes.join(" "), grave: true } : null;
}
