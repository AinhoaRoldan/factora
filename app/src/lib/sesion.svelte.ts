// Empresa abierta en esta ventana. Sin empresa, la aplicación muestra la bienvenida.

import * as api from "./api";
import type { DatosEmpresa } from "./tipos";

class Sesion {
  /** `undefined` mientras se consulta al arrancar; `null` = ninguna empresa abierta. */
  empresa = $state<DatosEmpresa | null | undefined>(undefined);
  error = $state<string | null>(null);

  async cargar() {
    try {
      this.empresa = await api.empresas.actual();
      this.error = null;
    } catch (e) {
      this.empresa = null;
      this.error = String(e);
    }
  }

  async abrir(codigo: string) {
    this.empresa = await api.empresas.abrir(codigo);
  }

  async crear(datos: DatosEmpresa) {
    this.empresa = await api.empresas.crear(datos);
  }

  async cerrar() {
    await api.empresas.cerrar();
    this.empresa = null;
  }

  /** Tras guardar los datos de la empresa (tipos de IVA, epígrafes…). */
  actualizada(datos: DatosEmpresa) {
    this.empresa = datos;
  }

  /** Tipos de IVA de la empresa abierta (el primero es el habitual). */
  get tiposIva(): string[] {
    return this.empresa?.tipos_iva ?? ["21", "10", "4", "0"];
  }
}

export const sesion = new Sesion();
