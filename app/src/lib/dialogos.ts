// Ventanas del sistema para elegir ficheros (plugin de diálogo de Tauri): la interfaz no usa
// nunca <input type=file>.

import { open, save } from "@tauri-apps/plugin-dialog";

const FILTRO_COPIAS = [{ name: "Copias de Factora", extensions: ["factora", "zip"] }];

/** Fichero donde guardar una copia, o null si se cancela. */
export async function elegirDestinoCopia(nombre: string): Promise<string | null> {
  return save({ title: "Guardar copia de seguridad", defaultPath: nombre, filters: FILTRO_COPIAS });
}

/** Fichero de copia que restaurar, o null si se cancela. */
export async function elegirCopia(): Promise<string | null> {
  const elegido = await open({ title: "Restaurar copia de seguridad", multiple: false, directory: false, filters: FILTRO_COPIAS });
  return typeof elegido === "string" ? elegido : null;
}

/** Carpeta de datos de FactuCont (la que contiene EMPRESA.dbf), o null si se cancela. */
export async function elegirCarpetaFactuCont(): Promise<string | null> {
  const elegida = await open({ title: "Carpeta de datos de FactuCont (contiene EMPRESA.dbf)", multiple: false, directory: true });
  return typeof elegida === "string" ? elegida : null;
}

/** Fichero CSV que importar, o null si se cancela. */
export async function elegirCsv(): Promise<string | null> {
  const filtros = [
    { name: "Hoja de cálculo (CSV)", extensions: ["csv", "txt"] },
    { name: "Todos los ficheros", extensions: ["*"] },
  ];
  const elegido = await open({ title: "Importar un fichero CSV", multiple: false, directory: false, filters: filtros });
  return typeof elegido === "string" ? elegido : null;
}

/** Certificado electrónico (.p12, .pfx) que importar, o null si se cancela. */
export async function elegirCertificado(): Promise<string | null> {
  const filtros = [{ name: "Certificado electrónico (PKCS#12)", extensions: ["p12", "pfx"] }];
  const elegido = await open({ title: "Importar un certificado electrónico", multiple: false, directory: false, filters: filtros });
  return typeof elegido === "string" ? elegido : null;
}

/** Fichero donde guardar la declaración responsable (PDF o texto), o null si se cancela. */
export async function elegirDestinoDeclaracion(formato: "pdf" | "txt"): Promise<string | null> {
  const filtro = formato === "pdf" ? { name: "Documento PDF", extensions: ["pdf"] } : { name: "Texto", extensions: ["txt"] };
  return save({ title: "Guardar la declaración responsable", defaultPath: `declaracion-responsable-factora.${formato}`, filters: [filtro] });
}

/** Carpeta elegida por el usuario, o null si se cancela. */
export async function elegirCarpeta(titulo: string): Promise<string | null> {
  const elegido = await open({ title: titulo, multiple: false, directory: true });
  return typeof elegido === "string" ? elegido : null;
}

/** Fichero donde exportar un informe en PDF o CSV, o null si se cancela. */
export async function elegirDestinoInforme(nombre: string, formato: "pdf" | "csv"): Promise<string | null> {
  const filtro =
    formato === "pdf" ? { name: "Documento PDF", extensions: ["pdf"] } : { name: "Hoja de cálculo (CSV)", extensions: ["csv"] };
  return save({ title: "Exportar informe", defaultPath: `${nombre}.${formato}`, filters: [filtro] });
}

/** Fichero de rechazos o devoluciones del banco (XML pain.002 o camt.054), o null si se cancela. */
export async function elegirFicheroDevoluciones(): Promise<string | null> {
  const elegido = await open({
    title: "Fichero de devoluciones del banco",
    multiple: false,
    directory: false,
    filters: [{ name: "Rechazos y devoluciones SEPA (XML)", extensions: ["xml"] }],
  });
  return typeof elegido === "string" ? elegido : null;
}

/** Fichero donde guardar una remesa SEPA (XML pain.008), o null si se cancela. */
export async function elegirDestinoRemesa(nombre: string): Promise<string | null> {
  return save({ title: "Guardar remesa SEPA", defaultPath: nombre, filters: [{ name: "Remesa SEPA (XML)", extensions: ["xml"] }] });
}
