import { describe, expect, it } from "vitest";
import type { EnvioAeat, ResumenEnvioEmpresa } from "../tipos";
import { certificadoSirvePara, normalizarNif } from "./envio";
import { contarProblemas, filtrarFilas, ordenarFilas, textoCertificado, textoEnvioEmpresa, ultimaRespuesta } from "./todasEmpresas";

const fila = (codigo: string, nombre: string, extra: Partial<ResumenEnvioEmpresa> = {}): ResumenEnvioEmpresa => ({
  codigo,
  nombre,
  nif: "B12345674",
  activado: true,
  pendientes: 0,
  por_subsanar: 0,
  incidencia: false,
  ultimo_error: null,
  decision: { tipo: "al_dia" },
  certificado: { tipo: "vigente" },
  titular_certificado: null,
  representante: null,
  ultima_respuesta: null,
  con_problemas: false,
  error: null,
  ...extra,
});

const filas = [
  fila("00001", "Zapatería Ruiz", { pendientes: 3 }),
  fila("00002", "Álvarez Hermanos", { por_subsanar: 2, con_problemas: true }),
  fila("00003", "Bar Paco", { incidencia: true, con_problemas: true, decision: { tipo: "esperar", segundos: 120 } }),
  fila("00004", "Carpintería Gil", { pendientes: 10, decision: { tipo: "bloqueado", motivo: "x" }, con_problemas: true }),
];

describe("todas las empresas", () => {
  it("busca como el buscador de empresas y filtra los problemas", () => {
    expect(filtrarFilas(filas, "alvarez", false).map((f) => f.codigo)).toEqual(["00002"]);
    expect(filtrarFilas(filas, "", false)).toHaveLength(4);
    expect(filtrarFilas(filas, "", true).map((f) => f.codigo)).toEqual(["00002", "00003", "00004"]);
    expect(filtrarFilas(filas, "paco", true).map((f) => f.codigo)).toEqual(["00003"]);
    expect(filtrarFilas(filas, "zapa", true)).toEqual([]);
    expect(filtrarFilas(filas, "zzz", false)).toEqual([]);
    expect(contarProblemas(filas)).toBe(3);
  });

  it("ordena sin tocar el original, con tildes en orden de español y desempate por código", () => {
    expect(ordenarFilas(filas, "empresa", true).map((f) => f.nombre)).toEqual(["Álvarez Hermanos", "Bar Paco", "Carpintería Gil", "Zapatería Ruiz"]);
    expect(ordenarFilas(filas, "empresa", false)[0].nombre).toBe("Zapatería Ruiz");
    expect(ordenarFilas(filas, "pendientes", false).map((f) => f.codigo)).toEqual(["00004", "00001", "00002", "00003"]);
    expect(ordenarFilas(filas, "por_subsanar", false)[0].codigo).toBe("00002");
    expect(ordenarFilas(filas, "problemas", false).map((f) => f.codigo)).toEqual(["00002", "00003", "00004", "00001"]);
    expect(ordenarFilas(filas, "codigo", false)[0].codigo).toBe("00004");
    expect(filas[0].codigo).toBe("00001");
  });

  it("resume el certificado y el envío de cada empresa", () => {
    expect(textoCertificado({ tipo: "caduca_pronto", dias: 5 })).toEqual({ texto: "Caduca en 5 días", tono: "aviso" });
    expect(textoCertificado({ tipo: "caduca_pronto", dias: 1 }).texto).toBe("Caduca mañana");
    expect(textoCertificado({ tipo: "ajeno" }).tono).toBe("mal");
    expect(textoCertificado({ tipo: "sin_certificado" }).tono).toBe("neutro");
    expect(textoCertificado(null).texto).toBe("–");
    expect(textoEnvioEmpresa(filas[0]).texto).toBe("Al día");
    expect(textoEnvioEmpresa(filas[2]).texto).toBe("Incidencia en el envío");
    expect(textoEnvioEmpresa(filas[3])).toEqual({ texto: "No puede enviar solo", tono: "mal" });
    expect(textoEnvioEmpresa(fila("9", "x", { activado: false, decision: { tipo: "desactivado" }, pendientes: 2 })).texto).toBe("Apagado, con pendientes");
    expect(textoEnvioEmpresa(fila("9", "x", { decision: { tipo: "esperar", segundos: 90 } })).texto).toBe("Enviará en 1 min 30 s");
    expect(textoEnvioEmpresa(fila("9", "x", { decision: null, error: "dañada" })).tono).toBe("mal");
  });

  it("dice qué contestó la AEAT la última vez", () => {
    expect(ultimaRespuesta(filas[0])).toBeNull();
    const envio: EnvioAeat = { id: 1, entorno: "pruebas", fecha_hora: "2026-10-22T12:00:05+02:00", registros: 2, estado: "correcto", csv: null, tiempo_espera: 60, error: null };
    expect(ultimaRespuesta(fila("1", "x", { ultima_respuesta: envio }))).toEqual({ fecha: "2026-10-22T12:00:05", texto: "Correcto", tono: "bien" });
    expect(ultimaRespuesta(fila("1", "x", { ultima_respuesta: { ...envio, estado: null } }))?.texto).toBe("Sin respuesta");
  });

  it("compara el NIF del certificado y el del representante sin fijarse en el formato", () => {
    expect(normalizarNif(" b-12.345.674 ")).toBe("B12345674");
    const c = { nif_titular: "12345671F", nif_entidad: "B12345674" };
    expect(certificadoSirvePara(c, "b-12345674")).toBe(true);
    expect(certificadoSirvePara(c, "12345671f")).toBe(true);
    expect(certificadoSirvePara(c, "75546719E")).toBe(false);
    expect(certificadoSirvePara(c, "")).toBe(false);
    expect(certificadoSirvePara({ nif_titular: null, nif_entidad: null }, "B12345674")).toBe(false);
  });
});
