// Estado del envío automático a la AEAT para el aviso permanente y el panel de envío. El envío en
// sí lo hace un hilo del backend; esto solo consulta cómo va, cada pocos segundos.

import * as api from "../api";
import type { EstadoEnvioAutomatico } from "../tipos";

const PERIODO = 10_000;

class EnvioAutomatico {
  estado = $state<EstadoEnvioAutomatico | null>(null);
  private temporizador: ReturnType<typeof setInterval> | undefined;

  iniciar() {
    this.detener();
    this.refrescar();
    this.temporizador = setInterval(() => this.refrescar(), PERIODO);
  }

  detener() {
    clearInterval(this.temporizador);
    this.estado = null;
  }

  async refrescar() {
    try {
      this.estado = await api.verifactu.estadoAutomatico();
    } catch {
      this.estado = null;
    }
  }
}

export const envioAutomatico = new EnvioAutomatico();
