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

/** Fichero donde guardar una remesa SEPA (XML pain.008), o null si se cancela. */
export async function elegirDestinoRemesa(nombre: string): Promise<string | null> {
  return save({ title: "Guardar remesa SEPA", defaultPath: nombre, filters: [{ name: "Remesa SEPA (XML)", extensions: ["xml"] }] });
}
