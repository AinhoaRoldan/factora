// Espejo de los tipos serializados por el backend (crates factora-core y factora-app).

/** `factora_core::cliente::DatosCliente`. */
export interface DatosCliente {
  codigo: string;
  nombre: string;
  /** Razón social; si está vacía se usa `nombre`. */
  nombre_fiscal: string;
  nif: string;
  /** Código ISO del país; el NIF solo se valida para "ES". */
  pais: string;
  direccion: string;
  codigo_postal: string;
  poblacion: string;
  provincia: string;
  telefono: string;
  email: string;
  /** Tarifa de precios (1 a 3). */
  tarifa: number;
  recargo_equivalencia: boolean;
  retiene: boolean;
  exento_iva: boolean;
  notas: string;
}

/** `factora_core::cliente::Cliente`: los datos van aplanados junto al `id`. */
export interface Cliente extends DatosCliente {
  id: number;
}

export type CampoCliente = keyof DatosCliente;

/** `factora_core::cliente::ErrorCampo`. */
export interface ErrorCampo {
  campo: string;
  mensaje: string;
}

/**
 * `factora_app::ErrorApp`. La variante `interno` no existe en Rust: la usa `api.ts` para
 * fallos que no vienen de un caso de uso (comando inexistente, argumentos mal formados…).
 */
export type ErrorApp =
  | { tipo: "validacion"; errores: ErrorCampo[] }
  | { tipo: "no_encontrado"; entidad: string; id: number }
  | { tipo: "duplicado"; entidad: string; campo: string; valor: string }
  | { tipo: "almacenamiento"; mensaje: string }
  | { tipo: "interno"; mensaje: string };

/** Valores de un cliente nuevo antes de que el usuario escriba nada. */
export function datosClienteVacios(): DatosCliente {
  return {
    codigo: "",
    nombre: "",
    nombre_fiscal: "",
    nif: "",
    pais: "ES",
    direccion: "",
    codigo_postal: "",
    poblacion: "",
    provincia: "",
    telefono: "",
    email: "",
    tarifa: 1,
    recargo_equivalencia: false,
    retiene: false,
    exento_iva: false,
    notas: "",
  };
}

// ----- Contabilidad fiscal (`factora_core::fiscal`, `factora_app::fiscal`) -----

/** Importe o porcentaje decimal tal como lo serializa el backend ("1234.50"). */
export type Decimal = string;

/** Trimestres y año completo ("0A"). */
export type Periodo = "1T" | "2T" | "3T" | "4T" | "0A";

export interface PeriodoFiscal {
  ejercicio: number;
  periodo: Periodo;
}

export interface GrupoIva {
  iva: Decimal;
  base: Decimal;
  cuota_iva: Decimal;
  recargo: Decimal;
  cuota_recargo: Decimal;
}

/** `factora_core::fiscal::registro::Apunte`. */
export interface Apunte {
  documento_id: number;
  tipo: string;
  fecha: string;
  fecha_operacion: string | null;
  serie: string;
  numero: number | null;
  numero_visible: string;
  referencia_externa: string;
  tercero_id: number | null;
  tercero: string;
  nif: string;
  epigrafe: number | null;
  deducible: boolean;
  rectificativa: boolean;
  grupos: GrupoIva[];
  base_imponible: Decimal;
  cuota_iva: Decimal;
  cuota_recargo: Decimal;
  tipo_retencion: Decimal;
  retencion: Decimal;
  total: Decimal;
}

export type LibroFiscal = "emitidas" | "recibidas";

export interface LibroRegistro {
  libro: LibroFiscal;
  periodo: PeriodoFiscal;
  apuntes: Apunte[];
  por_tipo: GrupoIva[];
  sumas: {
    documentos: number;
    base_imponible: Decimal;
    cuota_iva: Decimal;
    cuota_recargo: Decimal;
    retencion: Decimal;
    total: Decimal;
  };
  no_deducible: Decimal;
}

export interface BaseCuota {
  tipo: Decimal;
  base: Decimal;
  cuota: Decimal;
}

export interface OpcionesIva {
  computar_tiques: boolean;
  computar_bienes: boolean;
  cuotas_a_compensar: Decimal | null;
  solicitar_devolucion: boolean;
}

export interface Modelo303 {
  periodo: PeriodoFiscal;
  opciones: OpcionesIva;
  devengado: BaseCuota[];
  recargo_equivalencia: BaseCuota[];
  base_exenta: Decimal;
  base_tiques: Decimal;
  total_devengado: Decimal;
  deducible_corrientes: BaseCuota;
  deducible_bienes_inversion: BaseCuota;
  total_deducir: Decimal;
  diferencia: Decimal;
  compensar_pendiente: Decimal;
  compensar_aplicado: Decimal;
  resultado: Decimal;
  a_ingresar: Decimal;
  a_devolver: Decimal;
  a_compensar: Decimal;
  avisos: string[];
}

export interface OpcionesIrpf {
  incluir_tiques: boolean;
  pagos_anteriores: Decimal | null;
}

export interface Modelo130 {
  periodo: PeriodoFiscal;
  ingresos: Decimal;
  ingresos_tiques: Decimal;
  gastos: Decimal;
  gastos_facturas: Decimal;
  amortizaciones: Decimal;
  rendimiento: Decimal;
  porcentaje: Decimal;
  cuota: Decimal;
  pagos_anteriores: Decimal;
  retenciones: Decimal;
  resultado: Decimal;
  a_ingresar: Decimal;
  avisos: string[];
}

export type ModeloLiquidacion = "303" | "130";

export interface Liquidacion {
  modelo: ModeloLiquidacion;
  periodo: PeriodoFiscal;
  resultado: Decimal;
  a_compensar: Decimal;
  fecha: string;
}

export interface BloqueRetenciones {
  perceptores: number;
  base: Decimal;
  retenciones: Decimal;
}

export interface Perceptor {
  nif: string;
  nombre: string;
  renta: "trabajo" | "actividades_economicas" | "arrendamiento";
  clave: string;
  documentos: number;
  base: Decimal;
  retenciones: Decimal;
}

export interface Modelo111 {
  periodo: PeriodoFiscal;
  trabajo: BloqueRetenciones;
  actividades: BloqueRetenciones;
  total_retenciones: Decimal;
  a_ingresar: Decimal;
  perceptores: Perceptor[];
}

export interface Modelo115 {
  periodo: PeriodoFiscal;
  arrendamientos: BloqueRetenciones;
  a_ingresar: Decimal;
  perceptores: Perceptor[];
}

export interface ResumenAnualRetenciones {
  ejercicio: number;
  modelo: string;
  perceptores: Perceptor[];
  total_perceptores: number;
  total_base: Decimal;
  total_retenciones: Decimal;
  trimestres: Decimal[];
}

export interface OperacionesTercero {
  nif: string;
  nombre: string;
  lado: "venta" | "compra";
  clave: string;
  documentos: number;
  importe: Decimal;
  trimestres: Decimal[];
}

export interface Modelo347 {
  ejercicio: number;
  umbral: Decimal;
  declarados: OperacionesTercero[];
  total_clientes: Decimal;
  total_proveedores: Decimal;
}

export interface Modelo390 {
  ejercicio: number;
  anual: Modelo303;
  volumen_operaciones: Decimal;
  trimestres: {
    periodo: PeriodoFiscal;
    total_devengado: Decimal;
    total_deducir: Decimal;
    resultado: Decimal;
    guardado: boolean;
  }[];
  suma_resultados: Decimal;
}

export interface CambioNumero {
  id: number;
  anterior: string;
  nuevo: string;
}

export type Exportacion =
  | "libro_emitidas"
  | "libro_recibidas"
  | "libro_bienes"
  | "contable_emitidas"
  | "contable_recibidas";

export interface DatosBien {
  descripcion: string;
  fecha_adquisicion: string;
  fecha_inicio_uso: string | null;
  valor_adquisicion: Decimal;
  iva: Decimal;
  porcentaje_anual: Decimal;
  anios: number | null;
  proveedor: string;
  referencia_factura: string;
  gasto_id: number | null;
  fecha_baja: string | null;
  importe_venta: Decimal;
  motivo_baja: string;
  notas: string;
}

export interface Bien extends DatosBien {
  id: number;
}

export interface FilaAmortizacion {
  ejercicio: number;
  dias: number;
  cuota: Decimal;
  acumulada: Decimal;
  pendiente: Decimal;
}

export interface CuadroAmortizacion {
  bien: Bien;
  porcentaje_anual: Decimal;
  cuota_anual: Decimal;
  filas: FilaAmortizacion[];
  variacion_patrimonial: Decimal | null;
}

export interface FilaLibroBienes {
  id: number;
  descripcion: string;
  referencia_factura: string;
  proveedor: string;
  fecha_adquisicion: string;
  inicio_uso: string;
  valor_adquisicion: Decimal;
  iva: Decimal;
  cuota_iva: Decimal;
  porcentaje_anual: Decimal;
  amortizacion_anterior: Decimal;
  amortizacion_ejercicio: Decimal;
  amortizacion_acumulada: Decimal;
  pendiente: Decimal;
  fecha_baja: string | null;
  importe_venta: Decimal;
  variacion_patrimonial: Decimal | null;
}

export interface LibroBienes {
  ejercicio: number;
  solo_amortizaciones: boolean;
  filas: FilaLibroBienes[];
  sumas: {
    valor_adquisicion: Decimal;
    amortizacion_ejercicio: Decimal;
    amortizacion_acumulada: Decimal;
    pendiente: Decimal;
  };
}

/** Parte de `ResumenDocumento` que usa el editor de bienes para elegir el gasto de origen. */
export interface GastoResumido {
  id: number;
  numero_visible: string;
  fecha: string;
  tercero: string;
  base_imponible: Decimal;
}

/** Bien nuevo antes de que el usuario escriba nada. */
export function datosBienVacios(fecha: string): DatosBien {
  return {
    descripcion: "",
    fecha_adquisicion: fecha,
    fecha_inicio_uso: null,
    valor_adquisicion: "",
    iva: "21",
    porcentaje_anual: "",
    anios: null,
    proveedor: "",
    referencia_factura: "",
    gasto_id: null,
    fecha_baja: null,
    importe_venta: "0",
    motivo_baja: "",
    notas: "",
  };
}
