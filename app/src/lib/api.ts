// Único módulo que conoce los nombres de los comandos de Tauri.

import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type {
  Apunte,
  Cliente,
  CodigoBarras,
  Configuracion,
  Cuenta,
  CuentaConSaldo,
  DatosApunte,
  DatosCliente,
  DatosCuenta,
  EjercicioCerrado,
  ErrorApp,
  EstadoEjercicios,
  Extracto,
  Fecha,
  InfoCopia,
  InformeBorrado,
  InformeOptimizacion,
  OpcionesRestauracion,
  OpcionesSvg,
  RangoDocumentos,
  ResumenEmpresa,
  Saldo,
  Simbologia,
} from "./tipos";

/** Error lanzado por cualquier llamada de la API; `error` es el `ErrorApp` del backend. */
export class FalloApp extends Error {
  readonly error: ErrorApp;

  constructor(error: ErrorApp) {
    super("mensaje" in error ? error.mensaje : error.tipo);
    this.name = "FalloApp";
    this.error = error;
  }
}

function esErrorApp(valor: unknown): valor is ErrorApp {
  return typeof valor === "object" && valor !== null && typeof (valor as { tipo?: unknown }).tipo === "string";
}

async function llamar<T>(comando: string, args?: InvokeArgs): Promise<T> {
  try {
    return await invoke<T>(comando, args);
  } catch (e) {
    throw new FalloApp(esErrorApp(e) ? e : { tipo: "interno", mensaje: String(e) });
  }
}

export const clientes = {
  listar: (filtro: string) => llamar<Cliente[]>("listar_clientes", { filtro }),
  obtener: (id: number) => llamar<Cliente>("obtener_cliente", { id }),
  siguienteCodigo: () => llamar<string>("siguiente_codigo_cliente"),
  crear: (datos: DatosCliente) => llamar<Cliente>("crear_cliente", { datos }),
  actualizar: (id: number, datos: DatosCliente) => llamar<Cliente>("actualizar_cliente", { id, datos }),
  borrar: (id: number) => llamar<void>("borrar_cliente", { id }),
};

export const bancos = {
  listarCuentas: () => llamar<CuentaConSaldo[]>("listar_cuentas_bancarias"),
  obtenerCuenta: (id: number) => llamar<Cuenta>("obtener_cuenta_bancaria", { id }),
  crearCuenta: (datos: DatosCuenta) => llamar<Cuenta>("crear_cuenta_bancaria", { datos }),
  actualizarCuenta: (id: number, datos: DatosCuenta) => llamar<Cuenta>("actualizar_cuenta_bancaria", { id, datos }),
  borrarCuenta: (id: number) => llamar<void>("borrar_cuenta_bancaria", { id }),
  apuntes: (cuenta_id: number, desde: Fecha | null, hasta: Fecha | null) =>
    llamar<Apunte[]>("listar_apuntes", { cuenta_id, desde, hasta }),
  crearApunte: (cuenta_id: number, datos: DatosApunte) => llamar<Apunte>("crear_apunte", { cuenta_id, datos }),
  actualizarApunte: (id: number, datos: DatosApunte) => llamar<Apunte>("actualizar_apunte", { id, datos }),
  borrarApunte: (id: number) => llamar<void>("borrar_apunte", { id }),
  saldo: (cuenta_id: number, fecha: Fecha | null) => llamar<Saldo>("saldo_cuenta", { cuenta_id, fecha }),
  extracto: (cuenta_id: number, desde: Fecha | null, hasta: Fecha | null) =>
    llamar<Extracto>("extracto_cuenta", { cuenta_id, desde, hasta }),
  conceptos: () => llamar<string[]>("conceptos_bancarios"),
};

export const utilidades = {
  /** Empresas del almacén (para elegir dónde restaurar una copia). */
  listarEmpresas: () => llamar<ResumenEmpresa[]>("listar_empresas"),
  hacerCopia: (destino: string | null) => llamar<InfoCopia>("hacer_copia", { destino }),
  listarCopias: (directorio: string | null) => llamar<InfoCopia[]>("listar_copias", { directorio }),
  leerCopia: (origen: string) => llamar<InfoCopia>("leer_copia", { origen }),
  restaurarCopia: (opciones: OpcionesRestauracion) => llamar<ResumenEmpresa>("restaurar_copia", { opciones }),
  optimizar: () => llamar<InformeOptimizacion>("optimizar_base"),
  borrarRango: (rango: RangoDocumentos) => llamar<InformeBorrado>("borrar_rango_documentos", { rango }),
  ejercicios: () => llamar<EstadoEjercicios>("estado_ejercicios"),
  archivarEjercicio: (ejercicio: number, destino: string | null) =>
    llamar<EjercicioCerrado>("archivar_ejercicio", { ejercicio, destino }),
  cambiarEjercicio: (ejercicio: number) =>
    llamar<ResumenEmpresa & { ejercicio: number }>("cambiar_ejercicio_en_curso", { ejercicio }),
};

export const configuracion = {
  obtener: () => llamar<Configuracion>("obtener_configuracion"),
  actualizar: (configuracion: Configuracion) => llamar<Configuracion>("actualizar_configuracion", { configuracion }),
  restablecer: () => llamar<Configuracion>("restablecer_configuracion"),
};

export const codigosBarras = {
  normalizar: (simbologia: Simbologia, codigo: string) =>
    llamar<CodigoBarras>("normalizar_codigo_barras", { simbologia, codigo }),
  svg: (simbologia: Simbologia, codigo: string, opciones?: Partial<OpcionesSvg>) =>
    llamar<string>("svg_codigo_barras", { simbologia, codigo, opciones: opciones ?? null }),
};
