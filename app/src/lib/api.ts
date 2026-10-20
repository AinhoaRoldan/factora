// Único módulo que conoce los nombres de los comandos de Tauri.

import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type {
  Acciones,
  Cliente,
  Condiciones,
  DatosCliente,
  DatosDocumento,
  DatosEmpresa,
  Documento,
  ErrorApp,
  FiltroDocumentos,
  Linea,
  OpcionesConversion,
  PropuestaTercero,
  ResumenDocumento,
  ResumenEmpresa,
  TipoDocumento,
  Totales,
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

export const empresas = {
  listar: () => llamar<ResumenEmpresa[]>("listar_empresas"),
  siguienteCodigo: () => llamar<string>("siguiente_codigo_empresa"),
  crear: (datos: DatosEmpresa) => llamar<DatosEmpresa>("crear_empresa", { datos }),
  abrir: (codigo: string) => llamar<DatosEmpresa>("abrir_empresa", { codigo }),
  cerrar: () => llamar<void>("cerrar_empresa"),
  actual: () => llamar<DatosEmpresa | null>("empresa_actual"),
  actualizar: (datos: DatosEmpresa) => llamar<DatosEmpresa>("actualizar_empresa", { datos }),
};

export const documentos = {
  listar: (filtro: FiltroDocumentos) => llamar<ResumenDocumento[]>("listar_documentos", { filtro }),
  obtener: (id: number) => llamar<Documento>("obtener_documento", { id }),
  acciones: (id: number) => llamar<Acciones>("acciones_documento", { id }),
  crear: (datos: DatosDocumento, emitir: boolean) => llamar<Documento>("crear_documento", { datos, emitir }),
  actualizar: (id: number, datos: DatosDocumento) => llamar<Documento>("actualizar_documento", { id, datos }),
  emitir: (id: number) => llamar<Documento>("emitir_documento", { id }),
  borrar: (id: number) => llamar<void>("borrar_documento", { id }),
  anular: (id: number, motivo: string) => llamar<Documento>("anular_documento", { id, motivo }),
  convertir: (ids: number[], destino: TipoDocumento, opciones: OpcionesConversion = {}) =>
    llamar<Documento>("convertir_documentos", { ids, destino, opciones }),
  facturar: (ids: number[], destino: TipoDocumento, opciones: OpcionesConversion = {}) =>
    llamar<Documento[]>("facturar_documentos", { ids, destino, opciones }),
  rectificar: (id: number, motivo: string, lineas: Linea[] | null) =>
    llamar<Documento>("rectificar_documento", { id, motivo, lineas }),
  marcarPlazo: (id: number, numero: number, pagado: boolean) =>
    llamar<Documento>("marcar_plazo", { id, numero, pagado }),
  recibirPedido: (id: number, recibido: boolean) => llamar<Documento>("recibir_pedido", { id, recibido }),
  series: (tipo: TipoDocumento) => llamar<string[]>("series_documento", { tipo }),
  siguienteNumero: (tipo: TipoDocumento, serie: string, ejercicio: number) =>
    llamar<number>("siguiente_numero_documento", { tipo, serie, ejercicio }),
  propuestaCliente: (clienteId: number) => llamar<PropuestaTercero>("propuesta_cliente", { clienteId }),
  calcularTotales: (lineas: Linea[], condiciones: Condiciones) =>
    llamar<Totales>("calcular_totales", { lineas, condiciones }),
};
