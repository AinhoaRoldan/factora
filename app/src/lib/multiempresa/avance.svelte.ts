// Avance de las operaciones sobre varias empresas: el backend emite el evento `avance-multiempresa`
// por cada empresa que va procesando. Si no hay Tauri (pruebas en el navegador) no avisa y ya está.

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { onDestroy } from "svelte";
import type { AvanceMultiempresa } from "../tipos";

class SeguimientoAvance {
  actual = $state<AvanceMultiempresa | null>(null);
  #quitar: UnlistenFn | null = null;
  #destruido = false;

  constructor(tarea: AvanceMultiempresa["tarea"]) {
    listen<AvanceMultiempresa>("avance-multiempresa", (e) => {
      if (e.payload.tarea === tarea) this.actual = e.payload;
    })
      .then((quitar) => {
        if (this.#destruido) quitar();
        else this.#quitar = quitar;
      })
      .catch(() => {});
  }

  /** Antes de empezar una operación: borra el avance de la anterior. */
  reiniciar() {
    this.actual = null;
  }

  detener() {
    this.#destruido = true;
    this.#quitar?.();
  }
}

/** Sigue el avance de una tarea mientras el componente está montado. Llamar al crear el componente. */
export function seguirAvance(tarea: AvanceMultiempresa["tarea"]): SeguimientoAvance {
  const seguimiento = new SeguimientoAvance(tarea);
  onDestroy(() => seguimiento.detener());
  return seguimiento;
}

/** Porcentaje (0 a 100) de un avance. */
export function porcentaje(avance: AvanceMultiempresa | null): number {
  return avance && avance.total > 0 ? Math.round((avance.hecho / avance.total) * 100) : 0;
}
