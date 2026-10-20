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
  | { tipo: "no_permitido"; mensaje: string }
  | { tipo: "sin_empresa" }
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

// --- Bancos (factora_core::banco, factora_app::bancos) ---

/** Importe decimal tal como lo serializa el backend ("1234.50"). */
export type Importe = string;
/** Fecha ISO "AAAA-MM-DD". */
export type Fecha = string;

export interface DatosCuenta {
  nombre: string;
  iban: string;
  bic: string;
  saldo_inicial: Importe;
  fecha_saldo_inicial: Fecha | null;
  activa: boolean;
  notas: string;
}

export interface Cuenta extends DatosCuenta {
  id: number;
}

export interface CuentaConSaldo extends Cuenta {
  saldo: Importe;
  apuntes: number;
}

export interface DatosApunte {
  fecha: Fecha;
  concepto: string;
  /** Positivo = ingreso; negativo = cargo. */
  importe: Importe;
  documento_id: number | null;
  notas: string;
}

export interface Apunte extends DatosApunte {
  id: number;
  cuenta_id: number;
}

export interface LineaExtracto extends Apunte {
  saldo: Importe;
}

export interface Extracto {
  cuenta: Cuenta;
  desde: Fecha | null;
  hasta: Fecha | null;
  saldo_anterior: Importe;
  lineas: LineaExtracto[];
  ingresos: Importe;
  cargos: Importe;
  saldo_final: Importe;
}

export interface Saldo {
  cuenta_id: number;
  fecha: Fecha;
  saldo: Importe;
}

export function datosCuentaVacios(): DatosCuenta {
  return { nombre: "", iban: "", bic: "", saldo_inicial: "0", fecha_saldo_inicial: null, activa: true, notas: "" };
}

// --- Copias, ejercicios y borrado por rango (factora_app::copias, ejercicios, borrado) ---

export interface ResumenEmpresa {
  codigo: string;
  nombre: string;
  nif: string;
}

export interface ManifiestoCopia {
  formato: string;
  version_formato: number;
  version_aplicacion: string;
  version_esquema: number;
  /** Fecha y hora local "AAAA-MM-DDTHH:MM:SS". */
  creada: string;
  empresa: ResumenEmpresa;
  ejercicio: number | null;
}

export interface InfoCopia {
  ruta: string;
  tamano: number;
  manifiesto: ManifiestoCopia;
}

export interface OpcionesRestauracion {
  origen: string;
  /** Vacío = empresa nueva con el siguiente código libre. */
  codigo: string;
  sobrescribir: boolean;
}

export interface InformeOptimizacion {
  integra: boolean;
  mensajes: string[];
  tamano_antes: number;
  tamano_despues: number;
  paginas_libres: number;
}

export interface EjercicioCerrado {
  ejercicio: number;
  fecha: Fecha;
  copia: string;
}

export interface EstadoEjercicios {
  en_curso: number;
  con_documentos: number[];
  cerrados: EjercicioCerrado[];
}

export type TipoDocumento = "presupuesto" | "albaran" | "factura" | "tique" | "gasto" | "pedido_proveedor";

export interface RangoDocumentos {
  tipo: TipoDocumento;
  serie: string;
  ejercicio: number | null;
  desde_numero: number | null;
  hasta_numero: number | null;
  desde: Fecha | null;
  hasta: Fecha | null;
  simular: boolean;
}

/** `factora_core::documento::ResumenDocumento`. */
export interface ResumenDocumento {
  id: number;
  tipo: TipoDocumento;
  serie: string;
  ejercicio: number;
  numero: number | null;
  numero_visible: string;
  fecha: Fecha;
  tercero_id: number | null;
  tercero: string;
  nif: string;
  base_imponible: Importe;
  total: Importe;
  pendiente: Importe;
  estado: "borrador" | "emitido" | "anulado";
  convertido: boolean;
}

export interface DocumentoOmitido extends ResumenDocumento {
  motivo: string;
}

export interface InformeBorrado {
  simulado: boolean;
  borrados: ResumenDocumento[];
  omitidos: DocumentoOmitido[];
}

// --- Configuración (factora_core::configuracion) ---

export interface Configuracion {
  resumir_articulos: boolean;
  descuento_cliente: "general" | "lineas";
  aviso_existencias: boolean;
  borrar_plazos_pagados: boolean;
  actualizar_precio_compra: boolean;
  ajustar_iva_tiques: boolean;
  concatenar_comentarios: boolean;
  limitar_tiques: boolean;
  limite_tique: Importe;
  aviso_albaranes: boolean;
  dias_aviso_albaranes: number;
  sufijo_recibos: string;
  texto_copia: string;
  texto_duplicado: string;
  conceptos_bancarios: string[];
}

// --- Códigos de barras (factora_core::codigo_barras) ---

export type Simbologia = "ean13" | "ean8" | "code39" | "optima";

export interface CodigoBarras {
  simbologia: Simbologia;
  codigo: string;
  modulos: number;
  control_code39: string | null;
}

export interface OpcionesSvg {
  modulo_mm: number;
  alto_mm: number;
  texto: boolean;
}
