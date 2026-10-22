import { describe, expect, it } from "vitest";
import type { EnvioAeat, EstadoEnvioAutomatico, SituacionRegistro } from "../tipos";
import { avisoAutomatico, estadoEnvio, estadoRegistro, formatearXml, situacionesPorRegistro, textoErrorRegistro, textoEspera } from "./envio";

const envio = (estado: EnvioAeat["estado"]): EnvioAeat => ({
  id: 1,
  entorno: "pruebas",
  fecha_hora: "2026-10-22T12:00:00+02:00",
  registros: 1,
  estado,
  csv: null,
  tiempo_espera: 60,
  error: null,
});

describe("envio", () => {
  it("resume el estado de un envío", () => {
    expect(estadoEnvio(envio("correcto"))).toEqual({ texto: "Correcto", tono: "bien" });
    expect(estadoEnvio(envio("parcialmente_correcto"))).toEqual({ texto: "Parcial", tono: "aviso" });
    expect(estadoEnvio(envio("incorrecto"))).toEqual({ texto: "Rechazado", tono: "mal" });
    expect(estadoEnvio(envio(null))).toEqual({ texto: "Sin respuesta", tono: "mal" });
  });

  it("resume el estado de un registro, pendiente si la AEAT no dijo nada", () => {
    expect(estadoRegistro("correcto").texto).toBe("Aceptado");
    expect(estadoRegistro("aceptado_con_errores").tono).toBe("aviso");
    expect(estadoRegistro("incorrecto").tono).toBe("mal");
    expect(estadoRegistro(undefined)).toEqual({ texto: "Pendiente", tono: "neutro" });
  });

  it("indexa las situaciones y formatea errores y esperas", () => {
    const s: SituacionRegistro = { registro_id: 7, entorno: "pruebas", envio_id: 1, estado: "incorrecto", codigo_error: 3000, descripcion_error: "Registro duplicado" };
    expect(situacionesPorRegistro([s]).get(7)).toBe(s);
    expect(textoErrorRegistro(s)).toBe("Error 3000: Registro duplicado");
    expect(textoErrorRegistro({ ...s, codigo_error: null, descripcion_error: null })).toBe("");
    expect(textoEspera(0)).toBe("ya se puede enviar");
    expect(textoEspera(45)).toBe("45 s");
    expect(textoEspera(60)).toBe("1 min");
    expect(textoEspera(90)).toBe("1 min 30 s");
  });

  it("da sangría al XML sin tocar el texto de los elementos", () => {
    const xml = '<?xml version="1.0"?><a x="1"><b>texto</b><c/><d><e>1</e></d></a>';
    expect(formatearXml(xml)).toBe('<?xml version="1.0"?>\n<a x="1">\n  <b>texto</b>\n  <c/>\n  <d>\n    <e>1</e>\n  </d>\n</a>');
  });

  it("avisa del envío automático solo cuando hay registros sin remitir y algo va mal", () => {
    const base: EstadoEnvioAutomatico = { entorno: "pruebas", activado: true, pendientes: 3, decision: { tipo: "enviar" }, incidencia: false, ultimo_error: null, por_subsanar: 0, representante: null };
    expect(avisoAutomatico({ ...base, activado: false })).toBeNull();
    expect(avisoAutomatico({ ...base, pendientes: 0 })).toBeNull();
    expect(avisoAutomatico({ ...base, decision: { tipo: "esperar", segundos: 30 } })).toBeNull();
    expect(avisoAutomatico({ ...base, decision: { tipo: "bloqueado", motivo: "la empresa no tiene certificado" } })).toEqual({
      texto: "3 registros de facturación sin remitir a la AEAT: la empresa no tiene certificado.",
      grave: true,
    });
    const incidencia = avisoAutomatico({ ...base, pendientes: 1, incidencia: true, ultimo_error: "sin red", decision: { tipo: "esperar", segundos: 120 } });
    expect(incidencia?.texto).toBe("Incidencia en el envío a la AEAT: faltan 1 registro de facturación por remitir. sin red Se reintentará en 2 min.");
    // Lo devuelto por la AEAT se avisa aunque el envío automático esté apagado.
    expect(avisoAutomatico({ ...base, activado: false, pendientes: 0, por_subsanar: 1 })?.texto).toBe(
      "La AEAT ha devuelto 1 registro rechazado o con errores: corrígelo en Veri*factu → Envío a la AEAT.",
    );
    expect(avisoAutomatico({ ...base, por_subsanar: 2, decision: { tipo: "bloqueado", motivo: "sin certificado" } })?.texto).toBe(
      "La AEAT ha devuelto 2 registros rechazados o con errores: corrígelo en Veri*factu → Envío a la AEAT. 3 registros de facturación sin remitir a la AEAT: sin certificado.",
    );
  });
});
