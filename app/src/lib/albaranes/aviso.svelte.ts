// Aviso de albaranes sin facturar al abrir la empresa (Configuración → «Avisar de albaranes sin
// facturar»). App lo comprueba cada vez que se abre una empresa; el tutorial de Configuración lo
// enseña con datos de ejemplo, sin tocar la empresa.

import * as api from "../api";
import type { AvisoAlbaranes } from "../tipos";

/** Datos inventados para enseñar el aviso en el tutorial. */
const EJEMPLO: AvisoAlbaranes = {
  activo: true,
  dias: 5,
  hoy: "2026-11-12",
  albaranes: [
    { id: 0, numero: "2600031", fecha: "2026-10-06", tercero_id: null, tercero: "Ferretería Núñez", total: "363.00", limite: "2026-11-15", dias: 3 },
    { id: 0, numero: "2600034", fecha: "2026-10-28", tercero_id: null, tercero: "Construcciones Ruiz", total: "1210.00", limite: "2026-11-15", dias: 3 },
  ],
};

class EstadoAvisoAlbaranes {
  aviso = $state.raw<AvisoAlbaranes | null>(null);
  /** Se está enseñando el ejemplo del tutorial. */
  ejemplo = $state(false);

  /** Consulta el aviso de la empresa abierta y lo muestra si hay algún albarán. */
  async comprobar() {
    try {
      const aviso = await api.configuracion.avisoAlbaranes();
      if (aviso.albaranes.length > 0 && !this.ejemplo) this.aviso = aviso;
    } catch {
      // Sin aviso: no debe impedir trabajar con la empresa.
    }
  }

  mostrarEjemplo() {
    this.ejemplo = true;
    this.aviso = EJEMPLO;
  }

  cerrar() {
    this.aviso = null;
    this.ejemplo = false;
  }

  /** Cierra el aviso solo si es el ejemplo del tutorial. */
  cerrarEjemplo() {
    if (this.ejemplo) this.cerrar();
  }
}

export const avisoAlbaranes = new EstadoAvisoAlbaranes();
