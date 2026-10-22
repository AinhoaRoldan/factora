import * as api from "../api";
import type { Exportacion, Impreso, ModeloFichero, OpcionesPresentacion, PeriodoFiscal } from "../tipos";
import { nombrePeriodo } from "./formato";

/** Resultado de guardar un fichero: mensaje para el aviso y, si los hay, avisos que revisar. */
export interface Guardado {
  mensaje: string;
  avisos?: string[];
}

/** Lo que necesita el diálogo de guardar para un tipo de fichero. */
export interface Destino {
  titulo: string;
  descripcion: string;
  proponer: () => Promise<string>;
  guardar: (ruta: string) => Promise<Guardado>;
}

/** Libro en CSV para hoja de cálculo. */
export function destinoCsv(exportacion: Exportacion, periodo: PeriodoFiscal, nombre: string): Destino {
  return {
    titulo: `Exportar ${nombre.toLowerCase()}`,
    descripcion: "Fichero CSV para hoja de cálculo: separador «;», coma decimal y codificación UTF-8.",
    proponer: () => api.fiscal.rutaExportacion(exportacion, periodo),
    guardar: async (ruta) => {
      const filas = await api.fiscal.exportar(exportacion, periodo, ruta);
      return { mensaje: `Exportado ${nombre.toLowerCase()} (${filas} fila${filas === 1 ? "" : "s"}) en ${ruta}` };
    },
  };
}

const NOMBRES_IMPRESO: Record<Impreso, string> = {
  libro_emitidas: "Libro de facturas emitidas",
  libro_recibidas: "Libro de facturas recibidas",
  libro_bienes: "Libro de bienes de inversión",
  modelo_303: "Modelo 303",
  modelo_130: "Modelo 130",
  modelo_111: "Modelo 111",
  modelo_115: "Modelo 115",
  modelo_390: "Modelo 390",
  modelo_180: "Modelo 180",
  modelo_190: "Modelo 190",
  modelo_347: "Modelo 347",
};

const ANUALES: Impreso[] = ["libro_bienes", "modelo_390", "modelo_180", "modelo_190", "modelo_347"];

/** PDF de un libro o del resumen de un modelo. */
export function destinoPdf(impreso: Impreso, periodo: PeriodoFiscal): Destino {
  const nombre = NOMBRES_IMPRESO[impreso];
  const cuando = ANUALES.includes(impreso) ? String(periodo.ejercicio) : nombrePeriodo(periodo);
  return {
    titulo: `${nombre} en PDF`,
    descripcion: `Versión imprimible (${cuando}) para revisar o archivar; no es el impreso oficial.`,
    proponer: () => api.fiscal.rutaImpreso(impreso, periodo),
    guardar: async (ruta) => {
      await api.fiscal.exportarImpreso(impreso, periodo, ruta);
      return { mensaje: `${nombre} guardado en PDF en ${ruta}` };
    },
  };
}

/** Modelos que se importan en el formulario web de la Sede (los demás llevan registros de 500 posiciones). */
const DE_FORMULARIO = ["390", "303", "130", "111", "115"];

/** Fichero de presentación de un modelo con el diseño de registro de la AEAT. */
export function destinoAeat(modelo: ModeloFichero, periodo: PeriodoFiscal, opciones: OpcionesPresentacion = {}): Destino {
  const codigo = modelo.replace("modelo_", "");
  const formulario = DE_FORMULARIO.includes(codigo);
  const cuando = periodo.periodo === "0A" ? String(periodo.ejercicio) : nombrePeriodo(periodo);
  return {
    titulo: `Fichero del modelo ${codigo} para la AEAT`,
    descripcion: formulario
      ? `Fichero (${cuando}) para importar en el formulario del ${codigo} de la Sede de la AEAT (ISO-8859-1). Completa allí lo que falte.`
      : `Fichero del ${cuando} con el diseño de registro de la AEAT (registros de 500 posiciones, ISO-8859-1), para presentarlo en la Sede.`,
    proponer: () => api.fiscal.rutaFicheroModelo(modelo, periodo),
    guardar: async (ruta) => {
      const f = await api.fiscal.exportarFicheroModelo(modelo, periodo, opciones, ruta);
      const registros = formulario ? `${f.registros} página${f.registros === 1 ? "" : "s"}` : `${f.registros} registro${f.registros === 1 ? "" : "s"}`;
      return { mensaje: `Guardado el fichero del ${codigo} (${registros}) en ${ruta}`, avisos: f.avisos };
    },
  };
}
