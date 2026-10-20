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
  /** Agente comercial asignado. */
  agente_id: number | null;
  /** % de comisión del agente para este cliente (decimal en texto). */
  comision: string;
  /** Ruta comercial. */
  ruta: string;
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
    agente_id: null,
    comision: "0",
    ruta: "",
  };
}

// ---- Maestros: artículos, proveedores, agentes, formas de pago, listas y edición masiva ----

/** `factora_core::articulo::Tarifa`. Con margen, el precio sigue a la compra. */
export interface Tarifa {
  margen: string | null;
  precio: string;
}

/** `factora_core::articulo::DatosArticulo`. Los decimales van como texto ("12.50"). */
export interface DatosArticulo {
  codigo: string;
  descripcion: string;
  familia: string;
  proveedor_id: number | null;
  referencia_proveedor: string;
  precio_compra: string;
  tarifas: [Tarifa, Tarifa, Tarifa];
  /** Tipo de IVA en % (uno de los de la empresa). */
  iva: string;
  iva_incluido: boolean;
  descuento: string;
  sin_descuento: boolean;
  comision: string;
  existencias_iniciales: string;
  existencias_minimas: string;
  codigo_barras: string;
  notas: string;
}

export type CampoArticulo = keyof DatosArticulo;

/** `factora_core::articulo::Articulo`, con las existencias actuales (solo lectura). */
export interface Articulo extends DatosArticulo {
  id: number;
  existencias: string;
}

/** `factora_core::articulo::FiltroArticulos`. */
export interface FiltroArticulos {
  texto: string;
  familia: string | null;
  proveedor_id: number | null;
  bajo_minimos: boolean;
}

export function datosArticuloVacios(iva = "21"): DatosArticulo {
  return {
    codigo: "",
    descripcion: "",
    familia: "",
    proveedor_id: null,
    referencia_proveedor: "",
    precio_compra: "0",
    tarifas: [
      { margen: null, precio: "0" },
      { margen: null, precio: "0" },
      { margen: null, precio: "0" },
    ],
    iva,
    iva_incluido: false,
    descuento: "0",
    sin_descuento: false,
    comision: "0",
    existencias_iniciales: "0",
    existencias_minimas: "0",
    codigo_barras: "",
    notas: "",
  };
}

/** `factora_core::proveedor::DatosProveedor`. */
export interface DatosProveedor {
  codigo: string;
  nombre: string;
  nombre_fiscal: string;
  nif: string;
  pais: string;
  direccion: string;
  codigo_postal: string;
  poblacion: string;
  provincia: string;
  telefono: string;
  email: string;
  web: string;
  contacto: string;
  iban: string;
  bic: string;
  /** Posición del epígrafe de gasto habitual (0 a 9). */
  epigrafe: number | null;
  /** % de retención de IRPF que se practica al proveedor. */
  retencion: string;
  exento_iva: boolean;
  notas: string;
}

export type CampoProveedor = keyof DatosProveedor;

export interface Proveedor extends DatosProveedor {
  id: number;
}

export function datosProveedorVacios(): DatosProveedor {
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
    web: "",
    contacto: "",
    iban: "",
    bic: "",
    epigrafe: null,
    retencion: "0",
    exento_iva: false,
    notas: "",
  };
}

/** `factora_core::agente::DatosAgente`. */
export interface DatosAgente {
  codigo: string;
  nombre: string;
  comision: string;
  rutas: string[];
  notas: string;
}

export type CampoAgente = keyof DatosAgente;

export interface Agente extends DatosAgente {
  id: number;
}

export function datosAgenteVacios(): DatosAgente {
  return { codigo: "", nombre: "", comision: "0", rutas: [], notas: "" };
}

/** `factora_core::plazos::Vencimiento`. */
export interface Vencimiento {
  unidad: "dias" | "meses";
  cantidad: number;
}

/** `factora_core::plazos::FormaPago`. */
export interface FormaPago {
  nombre: string;
  vencimientos: Vencimiento[];
}

/** `factora_core::listas::FormaPagoGuardada`. */
export interface FormaPagoGuardada extends FormaPago {
  id: number;
}

/** `factora_core::listas::Lista`. */
export type Lista = "familias" | "rutas";

/** `factora_core::edicion::SeleccionArticulos`. */
export interface SeleccionArticulos {
  familia: string | null;
  proveedor_id: number | null;
  codigo_desde: string | null;
  codigo_hasta: string | null;
}

export function seleccionVacia(): SeleccionArticulos {
  return { familia: null, proveedor_id: null, codigo_desde: null, codigo_hasta: null };
}

export type PrecioAfectado = "compra" | "tarifa1" | "tarifa2" | "tarifa3";

/** `factora_core::edicion::ModificacionPrecios`. */
export interface ModificacionPrecios {
  seleccion: SeleccionArticulos;
  precio: PrecioAfectado;
  variacion: { tipo: "porcentaje" | "importe"; valor: string };
}

/** `factora_core::edicion::CambioPrecio`. */
export interface CambioPrecio {
  articulo_id: number;
  codigo: string;
  descripcion: string;
  antes: string;
  despues: string;
  margen_antes: string | null;
  margen_despues: string | null;
}

/** `factora_app::ResultadoEdicion`. */
export interface ResultadoEdicion {
  afectados: number;
}

/** Parte de `factora_core::empresa::DatosEmpresa` que usan los maestros. */
export interface DatosEmpresa {
  codigo: string;
  nombre: string;
  tipos_iva: string[];
  recargo_equivalencia: boolean;
  epigrafes_gasto: string[];
}
