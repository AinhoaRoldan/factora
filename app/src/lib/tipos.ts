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
  | { tipo: "sin_empresa" }
  | { tipo: "no_permitido"; mensaje: string }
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

// ------------------------------------------------------------------ empresas

/** `factora_core::empresa::DatosEmpresa`. Decimales como texto ("21", "15.5"). */
export interface DatosEmpresa {
  codigo: string;
  nombre: string;
  nombre_fiscal: string;
  nif: string;
  direccion: string;
  codigo_postal: string;
  poblacion: string;
  provincia: string;
  telefono: string;
  email: string;
  web: string;
  iban: string;
  bic: string;
  recargo_equivalencia: boolean;
  retencion: string;
  tipos_iva: string[];
  ejercicio: number;
  epigrafes_gasto: string[];
}

export type CampoEmpresa = keyof DatosEmpresa;

/** `factora_core::empresa::ResumenEmpresa`. */
export interface ResumenEmpresa {
  codigo: string;
  nombre: string;
  nif: string;
}

/** Valores de una empresa nueva (los mismos que `DatosEmpresa::default` en Rust). */
export function datosEmpresaVacios(ejercicio: number): DatosEmpresa {
  return {
    codigo: "",
    nombre: "",
    nombre_fiscal: "",
    nif: "",
    direccion: "",
    codigo_postal: "",
    poblacion: "",
    provincia: "",
    telefono: "",
    email: "",
    web: "",
    iban: "",
    bic: "",
    recargo_equivalencia: false,
    retencion: "15",
    tipos_iva: ["21", "10", "4", "0"],
    ejercicio,
    epigrafes_gasto: [
      "Compras y servicios",
      "Sueldos y salarios",
      "Seguridad Social",
      "Suministros",
      "Alquileres",
      "Gastos financieros y seguros",
      "Tributos no estatales",
      "Amortizaciones",
      "Servicios profesionales",
      "Otros gastos",
    ],
  };
}

// ------------------------------------------------------------------ documentos

/** `factora_core::documento::TipoDocumento`. */
export type TipoDocumento = "presupuesto" | "albaran" | "factura" | "tique" | "gasto" | "pedido_proveedor";

/** `factora_core::documento::Estado`. */
export type EstadoDocumento = "borrador" | "emitido" | "anulado";

/** `factora_core::documento::Situacion`: estado combinado con cobros y vencimientos. */
export type Situacion = "borrador" | "emitido" | "pendiente" | "vencido" | "cobrado" | "anulado" | "rectificado";

/** `factora_core::documento::Tercero`. */
export interface Tercero {
  id: number | null;
  nombre: string;
  nif: string;
  direccion: string;
  codigo_postal: string;
  poblacion: string;
  provincia: string;
  pais: string;
}

/** `factora_core::documento::Linea`. */
export interface Linea {
  articulo_id: number | null;
  codigo: string;
  descripcion: string;
  cantidad: string;
  precio: string;
  descuento: string;
  iva: string;
  comentario: boolean;
  mueve_stock: boolean;
}

/** `factora_core::calculo::Condiciones`. */
export interface Condiciones {
  descuento_general: string;
  iva_incluido: boolean;
  recargo_equivalencia: boolean;
  retencion: string;
  exento: boolean;
}

/** `factora_core::plazos::Vencimiento`. */
export type Vencimiento = { unidad: "dias"; cantidad: number } | { unidad: "meses"; cantidad: number };

/** `factora_core::plazos::FormaPago`. */
export interface FormaPago {
  nombre: string;
  vencimientos: Vencimiento[];
}

/** `factora_core::plazos::Plazo`. */
export interface Plazo {
  numero: number;
  vencimiento: string;
  importe: string;
  pagado: boolean;
}

/** `factora_core::documento::DatosDocumento`. */
export interface DatosDocumento {
  tipo: TipoDocumento;
  serie: string;
  fecha: string;
  fecha_operacion: string | null;
  tercero: Tercero;
  condiciones: Condiciones;
  lineas: Linea[];
  forma_pago: FormaPago | null;
  plazos: Plazo[];
  agente_id: number | null;
  comision: string;
  notas: string;
  referencia_externa: string;
  epigrafe: number | null;
  deducible: boolean;
  recibido: boolean;
}

/** `factora_core::calculo::GrupoIva`. */
export interface GrupoIva {
  iva: string;
  base: string;
  cuota_iva: string;
  recargo: string;
  cuota_recargo: string;
}

/** `factora_core::calculo::Totales`. */
export interface Totales {
  importes_linea: string[];
  grupos: GrupoIva[];
  base_imponible: string;
  cuota_iva: string;
  cuota_recargo: string;
  retencion: string;
  total: string;
}

/** `factora_core::documento::Documento`: los datos van aplanados. */
export interface Documento extends DatosDocumento {
  id: number;
  ejercicio: number;
  numero: number | null;
  estado: EstadoDocumento;
  totales: Totales;
  pendiente: string;
  origenes: number[];
  destino: number | null;
  rectifica: number | null;
  motivo: string;
}

/** `factora_core::documento::ResumenDocumento`. */
export interface ResumenDocumento {
  id: number;
  tipo: TipoDocumento;
  serie: string;
  ejercicio: number;
  numero: number | null;
  numero_visible: string;
  fecha: string;
  tercero_id: number | null;
  tercero: string;
  nif: string;
  base_imponible: string;
  total: string;
  pendiente: string;
  estado: EstadoDocumento;
  convertido: boolean;
  vencimiento_pendiente: string | null;
  rectificada: boolean;
  rectifica: number | null;
  situacion: Situacion;
}

/** `factora_core::documento::FiltroDocumentos`. */
export interface FiltroDocumentos {
  tipo?: TipoDocumento | null;
  serie?: string | null;
  ejercicio?: number | null;
  tercero_id?: number | null;
  texto?: string;
  desde?: string | null;
  hasta?: string | null;
  estado?: EstadoDocumento | null;
  pendientes?: boolean;
  sin_convertir?: boolean;
  vencidos?: boolean;
}

/** `factora_core::documento::Acciones`. */
export interface Acciones {
  bloqueo_modificar: string | null;
  bloqueo_borrar: string | null;
  emitir: boolean;
  anular: boolean;
  rectificar: boolean;
  convertir_a: TipoDocumento[];
  marcar_plazos: boolean;
  recibir: boolean;
}

/** `factora_app::OpcionesConversion`. */
export interface OpcionesConversion {
  fecha?: string | null;
  serie?: string | null;
  sin_cabeceras?: boolean;
  tercero?: Tercero | null;
}

/** `factora_app::PropuestaTercero`. */
export interface PropuestaTercero {
  tercero: Tercero;
  condiciones: Condiciones;
}

export function terceroVacio(): Tercero {
  return { id: null, nombre: "", nif: "", direccion: "", codigo_postal: "", poblacion: "", provincia: "", pais: "ES" };
}

export function condicionesVacias(): Condiciones {
  return { descuento_general: "0", iva_incluido: false, recargo_equivalencia: false, retencion: "0", exento: false };
}

export function lineaVacia(iva: string): Linea {
  return {
    articulo_id: null,
    codigo: "",
    descripcion: "",
    cantidad: "1",
    precio: "0",
    descuento: "0",
    iva,
    comentario: false,
    mueve_stock: true,
  };
}

export function datosDocumentoVacios(tipo: TipoDocumento, fecha: string): DatosDocumento {
  return {
    tipo,
    serie: "",
    fecha,
    fecha_operacion: null,
    tercero: terceroVacio(),
    condiciones: condicionesVacias(),
    lineas: [],
    forma_pago: null,
    plazos: [],
    agente_id: null,
    comision: "0",
    notas: "",
    referencia_externa: "",
    epigrafe: null,
    deducible: true,
    recibido: false,
  };
}
