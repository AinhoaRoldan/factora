// Estado del aviso permanente de caducidad de certificados. Consulta el almacén (común a todas las
// empresas) al abrir una empresa, cada diez minutos y cuando el panel de certificados cambia algo.

import * as api from "../api";
import type { ResumenCaducidades } from "../tipos";
import type { FiltroEstado } from "./lista";

const PERIODO = 10 * 60_000;

class AvisoCaducidad {
  resumen = $state<ResumenCaducidades | null>(null);
  private temporizador: ReturnType<typeof setInterval> | undefined;

  iniciar() {
    this.detener();
    this.refrescar();
    this.temporizador = setInterval(() => this.refrescar(), PERIODO);
  }

  detener() {
    clearInterval(this.temporizador);
    this.resumen = null;
  }

  async refrescar() {
    try {
      this.resumen = await api.certificados.resumenCaducidades();
    } catch {
      this.resumen = null;
    }
  }
}

export const avisoCaducidad = new AvisoCaducidad();

/** Petición de abrir Utilidades → Certificados con un filtro puesto (la hace el aviso). */
class EnlaceCertificados {
  filtro = $state<FiltroEstado | null>(null);
  /** Cambia en cada petición, para que Utilidades cambie de apartado aunque ya esté abierta. */
  peticion = $state(0);

  pedir(filtro: FiltroEstado) {
    this.filtro = filtro;
    this.peticion++;
  }

  /** El panel recoge el filtro pedido (una sola vez). */
  recoger(): FiltroEstado | null {
    const f = this.filtro;
    this.filtro = null;
    return f;
  }
}

export const enlaceCertificados = new EnlaceCertificados();
