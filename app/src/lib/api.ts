// Único módulo que conoce los nombres de los comandos de Tauri.

import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type {
  Agente,
  Apunte,
  Articulo,
  CambioPrecio,
  Cliente,
  CodigoBarras,
  Configuracion,
  Cuenta,
  CuentaConSaldo,
  DatosAgente,
  DatosApunte,
  DatosArticulo,
  DatosCliente,
  DatosCuenta,
  DatosEmpresa,
  DatosProveedor,
  EjercicioCerrado,
  ErrorApp,
  EstadoEjercicios,
  Extracto,
  Fecha,
  FiltroArticulos,
  FormaPago,
  FormaPagoGuardada,
  InfoCopia,
  InformeBorrado,
  InformeOptimizacion,
  Lista,
  ModificacionPrecios,
  OpcionesRestauracion,
  OpcionesSvg,
  Proveedor,
  RangoDocumentos,
  ResultadoEdicion,
  ResumenEmpresa,
  Saldo,
  SeleccionArticulos,
  Simbologia,
} from "./tipos";
import type * as T from "./tipos";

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

export const fiscal = {
  libro: (libro: T.LibroFiscal, periodo: T.PeriodoFiscal) => llamar<T.LibroRegistro>("libro_fiscal", { libro, periodo }),
  modelo303: (periodo: T.PeriodoFiscal, opciones: T.OpcionesIva) =>
    llamar<T.Modelo303>("modelo_303", { periodo, opciones }),
  guardar303: (periodo: T.PeriodoFiscal, opciones: T.OpcionesIva) =>
    llamar<T.Liquidacion>("guardar_303", { periodo, opciones }),
  modelo130: (periodo: T.PeriodoFiscal, opciones: T.OpcionesIrpf) =>
    llamar<T.Modelo130>("modelo_130", { periodo, opciones }),
  guardar130: (periodo: T.PeriodoFiscal, opciones: T.OpcionesIrpf) =>
    llamar<T.Liquidacion>("guardar_130", { periodo, opciones }),
  liquidaciones: (ejercicio: number) => llamar<T.Liquidacion[]>("liquidaciones_fiscales", { ejercicio }),
  borrarLiquidacion: (modelo: T.ModeloLiquidacion, periodo: T.PeriodoFiscal) =>
    llamar<void>("borrar_liquidacion", { modelo, periodo }),
  modelo111: (periodo: T.PeriodoFiscal) => llamar<T.Modelo111>("modelo_111", { periodo }),
  modelo115: (periodo: T.PeriodoFiscal) => llamar<T.Modelo115>("modelo_115", { periodo }),
  modelo347: (ejercicio: number) => llamar<T.Modelo347>("modelo_347", { ejercicio }),
  tercerosSuperan: (desde: string, hasta: string, umbral: string) =>
    llamar<T.OperacionesTercero[]>("terceros_superan", { desde, hasta, umbral }),
  modelo390: (ejercicio: number) => llamar<T.Modelo390>("modelo_390", { ejercicio }),
  modelo180: (ejercicio: number) => llamar<T.ResumenAnualRetenciones>("modelo_180", { ejercicio }),
  modelo190: (ejercicio: number) => llamar<T.ResumenAnualRetenciones>("modelo_190", { ejercicio }),
  reordenarGastos: (ejercicio: number, serie: string, numeroInicial: number, simular: boolean) =>
    llamar<T.CambioNumero[]>("reordenar_gastos", { ejercicio, serie, numeroInicial, simular }),
  rutaExportacion: (exportacion: T.Exportacion, periodo: T.PeriodoFiscal) =>
    llamar<string>("ruta_exportacion", { exportacion, periodo }),
  exportar: (exportacion: T.Exportacion, periodo: T.PeriodoFiscal, ruta: string) =>
    llamar<number>("exportar_libro_fiscal", { exportacion, periodo, ruta }),
};

export const bienes = {
  listar: () => llamar<T.Bien[]>("listar_bienes"),
  crear: (datos: T.DatosBien) => llamar<T.Bien>("crear_bien", { datos }),
  actualizar: (id: number, datos: T.DatosBien) => llamar<T.Bien>("actualizar_bien", { id, datos }),
  borrar: (id: number) => llamar<void>("borrar_bien", { id }),
  cuadro: (id: number) => llamar<T.CuadroAmortizacion>("cuadro_bien", { id }),
  libro: (ejercicio: number, soloAmortizaciones: boolean) =>
    llamar<T.LibroBienes>("libro_bienes", { ejercicio, soloAmortizaciones }),
  /** Gastos que pueden ser el origen de un bien. */
  gastos: (ejercicio: number) =>
    llamar<T.GastoResumido[]>("listar_documentos", { filtro: { tipo: "gasto", ejercicio } }),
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
