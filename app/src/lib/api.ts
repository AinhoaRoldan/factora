// Único módulo que conoce los nombres de los comandos de Tauri.

import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type { Cliente, DatosCliente, ErrorApp } from "./tipos";
import type {
  Agente,
  Articulo,
  CambioPrecio,
  DatosAgente,
  DatosArticulo,
  DatosEmpresa,
  DatosProveedor,
  FiltroArticulos,
  FormaPago,
  FormaPagoGuardada,
  Lista,
  ModificacionPrecios,
  Proveedor,
  ResultadoEdicion,
  SeleccionArticulos,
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

export const empresa = {
  actual: () => llamar<DatosEmpresa | null>("empresa_actual"),
};

export const articulos = {
  listar: (filtro: FiltroArticulos) => llamar<Articulo[]>("listar_articulos", { filtro }),
  obtener: (id: number) => llamar<Articulo>("obtener_articulo", { id }),
  crear: (datos: DatosArticulo) => llamar<Articulo>("crear_articulo", { datos }),
  actualizar: (id: number, datos: DatosArticulo) => llamar<Articulo>("actualizar_articulo", { id, datos }),
  borrar: (id: number) => llamar<void>("borrar_articulo", { id }),
  /** Precios recalculados sin guardar; `tarifaEditada` es la tarifa (0-2) cuyo precio se ha escrito. */
  recalcular: (datos: DatosArticulo, tarifaEditada: number | null) =>
    llamar<DatosArticulo>("recalcular_articulo", { datos, tarifaEditada }),
};

export const proveedores = {
  listar: (filtro: string) => llamar<Proveedor[]>("listar_proveedores", { filtro }),
  obtener: (id: number) => llamar<Proveedor>("obtener_proveedor", { id }),
  siguienteCodigo: () => llamar<string>("siguiente_codigo_proveedor"),
  crear: (datos: DatosProveedor) => llamar<Proveedor>("crear_proveedor", { datos }),
  actualizar: (id: number, datos: DatosProveedor) => llamar<Proveedor>("actualizar_proveedor", { id, datos }),
  borrar: (id: number) => llamar<void>("borrar_proveedor", { id }),
};

export const agentes = {
  listar: (filtro: string) => llamar<Agente[]>("listar_agentes", { filtro }),
  obtener: (id: number) => llamar<Agente>("obtener_agente", { id }),
  siguienteCodigo: () => llamar<string>("siguiente_codigo_agente"),
  crear: (datos: DatosAgente) => llamar<Agente>("crear_agente", { datos }),
  actualizar: (id: number, datos: DatosAgente) => llamar<Agente>("actualizar_agente", { id, datos }),
  borrar: (id: number) => llamar<void>("borrar_agente", { id }),
};

export const formasPago = {
  listar: () => llamar<FormaPagoGuardada[]>("listar_formas_pago"),
  crear: (forma: FormaPago) => llamar<FormaPagoGuardada>("crear_forma_pago", { forma }),
  actualizar: (id: number, forma: FormaPago) => llamar<FormaPagoGuardada>("actualizar_forma_pago", { id, forma }),
  borrar: (id: number) => llamar<void>("borrar_forma_pago", { id }),
};

export const listas = {
  obtener: (lista: Lista) => llamar<string[]>("obtener_lista", { lista }),
  guardar: (lista: Lista, valores: string[]) => llamar<string[]>("guardar_lista", { lista, valores }),
};

export const edicion = {
  precios: (modificacion: ModificacionPrecios, aplicar: boolean) =>
    llamar<CambioPrecio[]>("editar_precios", { modificacion, aplicar }),
  comisiones: (seleccion: SeleccionArticulos, comision: string) =>
    llamar<ResultadoEdicion>("editar_comisiones", { seleccion, comision }),
  agentesPorRuta: (ruta: string, agenteId: number, copiarComision: boolean) =>
    llamar<ResultadoEdicion>("editar_agentes_por_ruta", { ruta, agenteId, copiarComision }),
  existenciasACero: (seleccion: SeleccionArticulos) =>
    llamar<ResultadoEdicion>("editar_existencias_a_cero", { seleccion }),
};
