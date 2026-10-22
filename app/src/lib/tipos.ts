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
  /** % de descuento habitual (decimal en texto): al documento o a las líneas, según la configuración. */
  descuento: string;
  /** Ruta comercial. */
  ruta: string;
  /** Cuenta para domiciliar recibos (sin espacios). */
  iban: string;
  bic: string;
  /** Referencia única del mandato SEPA. */
  mandato_referencia: string;
  /** Fecha de firma del mandato (AAAA-MM-DD). */
  mandato_fecha: string | null;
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
    agente_id: null,
    comision: "0",
    descuento: "0",
    ruta: "",
    iban: "",
    bic: "",
    mandato_referencia: "",
    mandato_fecha: null,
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
export type Vencimiento = { unidad: "dias"; cantidad: number } | { unidad: "meses"; cantidad: number };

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
  /** Identificador de acreedor SEPA (AT-02), p. ej. «ES98ZZZ12345671F». */
  identificador_sepa: string;
}

/** Importe o porcentaje decimal tal como lo serializa el backend ("1234.50"). */
export type Decimal = string;

/** Trimestres y año completo ("0A"). */
export type Periodo = "1T" | "2T" | "3T" | "4T" | "0A";

export interface PeriodoFiscal {
  ejercicio: number;
  periodo: Periodo;
}

/** `factora_core::calculo::GrupoIva`. */
export interface GrupoIva {
  iva: string;
  base: string;
  cuota_iva: string;
  recargo: string;
  cuota_recargo: string;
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
  deducible_corrientes_tipos: BaseCuota[];
  deducible_bienes_tipos: BaseCuota[];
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
  codigo_postal: string;
  renta: "trabajo" | "actividades_economicas" | "arrendamiento";
  tipo_retencion: Decimal;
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
  codigo_postal: string;
  pais: string;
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

/** Libros y modelos imprimibles en PDF. */
export type Impreso =
  | "libro_emitidas"
  | "libro_recibidas"
  | "libro_bienes"
  | "modelo_303"
  | "modelo_130"
  | "modelo_111"
  | "modelo_115"
  | "modelo_390"
  | "modelo_180"
  | "modelo_190"
  | "modelo_347";

/** Modelos anuales con fichero de presentación de la AEAT. */
export type ModeloAnual = "modelo_347" | "modelo_180" | "modelo_190" | "modelo_390";
/** Todos los modelos con fichero de presentación (`factora_app::ModeloFichero`). */
export type ModeloFichero = ModeloAnual | "modelo_303" | "modelo_130" | "modelo_111" | "modelo_115";

/** Datos de la presentación que no están en la ficha de la empresa (todos opcionales). */
export interface OpcionesPresentacion {
  telefono?: string;
  contacto?: string;
  numero_justificante?: string;
  referencia_catastral?: string;
  /** 303: las opciones del cálculo que se ven en pantalla. */
  iva?: OpcionesIva;
  /** 130: las opciones del cálculo que se ven en pantalla. */
  irpf?: OpcionesIrpf;
}

export interface FicheroAeat {
  modelo: string;
  nombre: string;
  registros: number;
  contenido: string;
  avisos: string[];
}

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
  /** Apuntes del periodo antes de buscar por texto. */
  apuntes_periodo: number;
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

/** `factora_core::empresa::ResumenEmpresa`. */
export interface ResumenEmpresa {
  codigo: string;
  nombre: string;
  nif: string;
  /** Ejercicio en curso. */
  ejercicio: number;
  /** Última escritura en el fichero de la empresa ("AAAA-MM-DDTHH:MM:SS", hora local); puede faltar. */
  modificada?: string | null;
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
  /** La hizo la copia automática programada (las únicas que se podan solas). */
  programada?: boolean;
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

/** `factora_core::documento::TipoDocumento`. */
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
  /** Huella del certificado electrónico de la empresa (almacén de certificados). */
  certificado: string | null;
  /** Enviar solos a la AEAT (pruebas) los registros de facturación. */
  envio_automatico_aeat: boolean;
  /** Modo «represento a esta empresa»: quien envía en su nombre, con su propio certificado. */
  representante_aeat: RepresentanteAeat | null;
}

/** `factora_core::configuracion::RepresentanteAeat`: gestoría o asesor que envía en nombre de la empresa. */
export interface RepresentanteAeat {
  nombre: string;
  nif: string;
}

/** `factora_core::albaranes::AlbaranPorFacturar`. */
export interface AlbaranPorFacturar {
  id: number;
  numero: string;
  fecha: string;
  tercero_id: number | null;
  tercero: string;
  total: Importe;
  /** Último día para expedir la factura. */
  limite: string;
  /** Días hasta el límite (negativo = ya pasó). */
  dias: number;
}

/** `factora_app::AvisoAlbaranes`. */
export interface AvisoAlbaranes {
  activo: boolean;
  dias: number;
  hoy: string;
  albaranes: AlbaranPorFacturar[];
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

export type CampoEmpresa = keyof DatosEmpresa;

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
    identificador_sepa: "",
  };
}

// ------------------------------------------------------------------ documentos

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
  /** Talla (empresas con tallas); el backend la omite si está vacía. */
  talla?: string;
  color?: string;
  /** Lote (empresas con trazabilidad). */
  lote?: string;
  caducidad?: Fecha | null;
}

/** `factora_core::calculo::Condiciones`. */
export interface Condiciones {
  descuento_general: string;
  iva_incluido: boolean;
  recargo_equivalencia: boolean;
  retencion: string;
  exento: boolean;
  /** Con IVA incluido, cuota = base × tipo (tiques sin «Ajustar el IVA»). Lo fija el backend al guardar. */
  cuota_sobre_base?: boolean;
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
  /** Clientes: agente asignado y su % de comisión. */
  agente_id: number | null;
  comision: string;
  /** Clientes: tarifa (1 a 3) de las líneas; proveedores: 0 (precio de compra). */
  tarifa: number;
  /** Clientes: % de descuento habitual. */
  descuento: string;
  /** Proveedores: epígrafe de gasto habitual. */
  epigrafe: number | null;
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

// --- Importación desde FactuCont (`factora_app::importacion`) ---

export interface TablaFactuCont {
  tabla: string;
  descripcion: string;
  registros: number;
  borrados: number;
}

export interface EmpresaFactuCont {
  codigo: string;
  nombre: string;
  nif: string;
  con_clave: boolean;
  tablas: TablaFactuCont[];
  avisos: string[];
}

export interface AnalisisFactuCont {
  carpeta: string;
  empresas: EmpresaFactuCont[];
  avisos: string[];
}

export interface Omision {
  elemento: string;
  motivo: string;
}

export interface Descuadre {
  documento: string;
  concepto: string;
  factucont: Decimal;
  factora: Decimal;
}

export interface InformeImportacion {
  empresa: ResumenEmpresa;
  importados: { elemento: string; importados: number }[];
  omitidos: Omision[];
  descuadres: Descuadre[];
  avisos: string[];
}

/** Importación de CSV (`factora_core::importacion_csv` y `factora_app::importacion_csv`). */
export type DestinoCsv = "clientes" | "proveedores" | "articulos" | "formas_pago";
export type CodificacionCsv = "utf8" | "windows1252";
export type ExistentesCsv = "saltar" | "actualizar";
export type AccionFilaCsv = "nueva" | "actualiza" | "salta" | "rechazada";

export interface CampoCsv {
  campo: string;
  nombre: string;
  obligatorio: boolean;
}

export interface OpcionesCsv {
  destino: DestinoCsv;
  separador: string | null;
  codificacion: CodificacionCsv | null;
  /** Campo de cada columna ("" = no se importa); null = reconocerlas por el nombre. */
  columnas: string[] | null;
  existentes: ExistentesCsv;
}

export interface FilaCsv {
  linea: number;
  valores: string[];
  accion: AccionFilaCsv;
  clave: string;
  motivo: string;
}

export interface ResumenCsv {
  filas: number;
  nuevas: number;
  actualizadas: number;
  saltadas: number;
  rechazadas: number;
}

export interface VistaPreviaCsv {
  destino: DestinoCsv;
  codificacion: CodificacionCsv;
  separador: string;
  cabeceras: string[];
  columnas: string[];
  campos: CampoCsv[];
  filas: FilaCsv[];
  rechazadas: FilaCsv[];
  resumen: ResumenCsv;
  avisos: string[];
}

export interface InformeCsv {
  destino: DestinoCsv;
  resumen: ResumenCsv;
  rechazadas: FilaCsv[];
  avisos: FilaCsv[];
}

/** `factora_app::informes::TipoParametro`. */
export type TipoParametroInforme =
  | "fecha"
  | "texto"
  | "tipo_documento"
  | "booleano"
  | "cliente"
  | "articulo"
  | "proveedor"
  | "agente"
  | "familia"
  | "ruta"
  | "tarifa";

export interface ParametroInforme {
  nombre: string;
  etiqueta: string;
  tipo: TipoParametroInforme;
  obligatorio: boolean;
}

export type MenuInforme = "listados" | "estadistica";

export interface DescripcionInforme {
  informe: string;
  nombre: string;
  menu: MenuInforme;
  parametros: ParametroInforme[];
}

/** `factora_app::SolicitudInforme`: `informe` y los parámetros por su nombre. */
export type SolicitudInforme = { informe: string } & Record<string, string | number | boolean | null>;

export interface ColumnaInforme {
  titulo: string;
  numerica: boolean;
}

/** `factora_core::informes::Informe`: tabla ya formateada. */
export interface Informe {
  titulo: string;
  subtitulo: string;
  columnas: ColumnaInforme[];
  filas: string[][];
  totales: string[] | null;
}

export type ModoEnvio = "smtp" | "carpeta";

export type SeguridadCorreo = "start_tls" | "tls" | "ninguna";

export interface ConfiguracionCorreo {
  modo: ModoEnvio;
  servidor: string;
  puerto: number;
  seguridad: SeguridadCorreo;
  usuario: string;
  contrasena: string;
  remitente_nombre: string;
  remitente_email: string;
  carpeta: string;
  firma: string;
}

export type EstadoMensaje = "pendiente" | "enviado" | "error";

export interface AdjuntoCorreo {
  nombre: string;
  tipo_mime: string;
  tamano: number;
}

export interface DatosMensaje {
  para: string[];
  cc: string[];
  asunto: string;
  cuerpo: string;
}

export interface MensajeCorreo extends DatosMensaje {
  id: number;
  adjuntos: AdjuntoCorreo[];
  estado: EstadoMensaje;
  error: string;
  documento_id: number | null;
  creado: string;
  enviado: string | null;
}

export interface ResultadoEnvio {
  enviados: number;
  fallidos: number[];
}

export interface PlantillaCorreo {
  asunto: string;
  cuerpo: string;
}

export type TipoRegistroVerifactu = "alta" | "anulacion";

export interface RegistroFacturacion {
  id: number;
  documento_id: number;
  tipo: TipoRegistroVerifactu;
  nif_emisor: string;
  num_serie: string;
  fecha_expedicion: string;
  tipo_factura: string | null;
  cuota_total: string;
  importe_total: string;
  huella_anterior: string;
  huella: string;
  fecha_hora: string;
}

export interface QrVerifactu {
  url: string;
  svg: string;
}

/** `factora_core::recibos::RefPlazo`. */
export interface RefPlazo {
  documento_id: number;
  numero: number;
}

/** `factora_core::recibos::RefRecibo`: un plazo de un documento o un recibo manual. */
export type RefRecibo = RefPlazo | { recibo_manual: number };

/** `factora_core::recibos::FiltroRecibos`: cliente y/o vencimiento desde-hasta. */
export interface FiltroRecibos {
  cliente_id: number | null;
  desde: Fecha | null;
  hasta: Fecha | null;
}

/** `factora_app::ReciboPendiente`. */
export interface ReciboPendiente {
  plazo: RefRecibo;
  /** Nulo en los recibos manuales. */
  tipo: TipoDocumento | null;
  documento: string;
  fecha_documento: Fecha;
  plazos: number;
  cliente_id: number | null;
  cliente: string;
  nif: string;
  vencimiento: Fecha;
  importe: string;
  /** «2600007-1». */
  numero: string;
  concepto: string;
  /** El cliente tiene IBAN y mandato SEPA. */
  domiciliable: boolean;
  motivo: string | null;
  /** Solo en los recibos manuales. */
  concepto_manual?: string;
}

export interface SolicitudRemesa {
  plazos: RefRecibo[];
  fecha_cobro: Fecha | null;
  omitir_no_domiciliables: boolean;
  /** Cuenta bancaria donde apuntar el abono de la remesa. */
  cuenta_id: number | null;
}

export interface ResumenRemesa {
  id: number;
  identificador: string;
  fecha: Fecha;
  recibos: number;
  total: string;
  deshecha: boolean;
  cuenta_id: number | null;
  devueltos: number;
  importe_devuelto: string;
}

/** `factora_app::ReciboRemesado`. */
export interface ReciboRemesado {
  plazo: RefRecibo;
  numero: string;
  cliente_id: number;
  cliente: string;
  vencimiento: Fecha;
  fecha_cobro: Fecha;
  importe: string;
}

/** `factora_app::Remesa`. */
export interface Remesa {
  id: number;
  identificador: string;
  fecha: Fecha;
  recibos: ReciboRemesado[];
  total: string;
  xml: string;
  cuenta_id: number | null;
  apunte_id: number | null;
  deshecha: boolean;
}

/** `factora_core::recibos::DatosReciboManual`: cuenta y mandato vacíos = los del cliente. */
export interface DatosReciboManual {
  cliente_id: number;
  fecha: Fecha | null;
  vencimiento: Fecha | null;
  importe: string;
  concepto: string;
  iban: string;
  bic: string;
  mandato_referencia: string;
  mandato_fecha: Fecha | null;
}

export interface ReciboManual extends DatosReciboManual {
  id: number;
  cobrado: boolean;
}

/** `factora_app::ReciboManualDetallado`. */
export interface ReciboManualDetallado extends ReciboManual {
  /** «RM00003». */
  numero: string;
  cliente: string;
}

export type ClaseDevolucion = "rechazo" | "devolucion";

/** `factora_app::Devolucion`. */
export interface Devolucion {
  id: number;
  remesa_id: number;
  recibo: ReciboRemesado;
  fecha: Fecha;
  /** Código SEPA (AT-R3): AM04, MD06… */
  motivo: string;
  clase: ClaseDevolucion;
  fichero: string;
  apunte_id: number | null;
}

/** `factora_app::DevolucionDetallada`. */
export interface DevolucionDetallada extends Devolucion {
  remesa: string;
  descripcion: string;
}

export interface SolicitudDevolucion {
  remesa_id: number;
  numero: string;
  motivo: string;
  fecha: Fecha | null;
  clase: ClaseDevolucion | null;
}

/** `factora_app::LineaDevolucion`. */
export interface LineaDevolucion {
  referencia: string;
  importe: string | null;
  motivo: string;
  descripcion: string;
  clase: ClaseDevolucion;
  remesa: string | null;
  cliente: string | null;
  aplicable: boolean;
  aviso: string | null;
}

/** `factora_app::ResultadoFicheroDevoluciones`. */
export interface ResultadoFicheroDevoluciones {
  formato: string;
  identificador: string;
  fecha: Fecha;
  lineas: LineaDevolucion[];
  registradas: Devolucion[];
}

export interface ReciboOmitido {
  numero: string;
  cliente: string;
  motivo: string;
}

export interface ResultadoRemesa {
  remesa: ResumenRemesa;
  xml: string;
  omitidos: ReciboOmitido[];
}

export type OrigenEtiquetas = "clientes" | "proveedores";

/** Elemento elegido y sus etiquetas (0 = las copias generales). */
export interface Seleccion {
  id: number;
  copias: number;
  /** Etiquetas por talla y color: la combinación elegida (sin ellas, todas las del artículo). */
  talla?: string;
  color?: string;
}

/** `factora_core::etiquetas::FormatoHoja` (medidas en mm). */
export interface FormatoHoja {
  filas: number;
  columnas: number;
  margen_superior: number;
  margen_inferior: number;
  margen_izquierdo: number;
  margen_derecho: number;
  separacion_horizontal: number;
  separacion_vertical: number;
  /** Primera posición libre de la hoja (1 = arriba a la izquierda). */
  primera: number;
}

/** Hoja habitual de 3 × 8 etiquetas de 70 × 37 mm. */
export function formatoHojaPorOmision(): FormatoHoja {
  return {
    filas: 8,
    columnas: 3,
    margen_superior: 0.5,
    margen_inferior: 0.5,
    margen_izquierdo: 0,
    margen_derecho: 0,
    separacion_horizontal: 0,
    separacion_vertical: 0,
    primera: 1,
  };
}

export interface SolicitudCorrespondencia {
  origen: OrigenEtiquetas;
  seleccion: Seleccion[];
  texto: string;
  codigo_postal: string;
  agente_id: number | null;
  ruta: string | null;
  copias: number;
  formato: FormatoHoja;
}

export interface EtiquetaCorrespondencia {
  id: number;
  codigo: string;
  lineas: string[];
  copias: number;
}

export interface SolicitudEtiquetasArticulos {
  seleccion: Seleccion[];
  texto: string;
  familia: string | null;
  proveedor_id: number | null;
  copias: number;
  tarifa: number;
  con_iva: boolean;
  simbologia: Simbologia;
  /** Una etiqueta por combinación talla × color (empresas con tallas o colores). */
  por_variantes: boolean;
  formato: FormatoHoja;
}

export interface EtiquetaArticuloElegida {
  articulo_id: number;
  codigo: string;
  descripcion: string;
  precio: string;
  codigo_barras: string | null;
  simbologia: Simbologia;
  /** Por qué saldría sin barras. */
  aviso: string | null;
  /** Talla y color de la combinación (solo en las etiquetas por talla y color). */
  talla?: string;
  color?: string;
  copias: number;
}

/** `factora_core::variantes::PatronColor`. */
export type PatronColor = "liso" | "listas_horizontales" | "listas_verticales" | "cuadros" | "estampado";

export interface Talla {
  nombre: string;
  /** Equivalencia en los códigos de barras compuestos. */
  codigo: string;
}

export interface Color {
  nombre: string;
  /** `#RRGGBB`. */
  principal: string;
  secundario: string;
  patron: PatronColor;
  codigo: string;
}

export interface PatronCodigoBarras {
  nombre: string;
  /** A = artículo, T = talla, C = color; las cifras son fijas. */
  plantilla: string;
}

/** `factora_core::variantes::ConfiguracionVariantes`. */
export interface ConfiguracionVariantes {
  usar_tallas: boolean;
  usar_colores: boolean;
  usar_trazabilidad: boolean;
  tallas: Talla[];
  colores: Color[];
  patrones: PatronCodigoBarras[];
}

export interface Combinacion {
  talla: string;
  color: string;
  existencias_iniciales: string;
  existencias_minimas: string;
}

export interface VariantesArticulo {
  tallas: string[];
  colores: string[];
  combinaciones: Combinacion[];
}

export interface FiltroExistenciasVariantes {
  articulo_id: number | null;
  familia: string | null;
  bajo_minimos: boolean;
}

export interface ExistenciaVariante {
  articulo_id: number;
  codigo: string;
  descripcion: string;
  familia: string;
  talla: string;
  color: string;
  iniciales: string;
  entradas: string;
  salidas: string;
  existencias: string;
  minimas: string;
  fuera_de_uso: boolean;
}

export interface LecturaCodigo {
  articulo_id: number;
  codigo: string;
  descripcion: string;
  talla: string;
  color: string;
  patron: string;
}

export type EstadoLote = "vigente" | "caducado" | "obsoleto";

export interface LoteDefinido {
  articulo_id: number;
  lote: string;
  caducidad: Fecha | null;
  existencias_iniciales: string;
}

export interface ExistenciaLote {
  articulo_id: number;
  codigo: string;
  descripcion: string;
  familia: string;
  lote: string;
  caducidad: Fecha | null;
  iniciales: string;
  entradas: string;
  salidas: string;
  existencias: string;
  estado: EstadoLote;
  definido: boolean;
}

export interface MovimientoLote {
  documento_id: number;
  tipo: TipoDocumento;
  numero: string;
  fecha: Fecha;
  lado: "venta" | "compra";
  tercero_id: number | null;
  tercero: string;
  nif: string;
  cantidad: string;
}

export interface TrazaLote {
  articulo_id: number | null;
  codigo: string;
  descripcion: string;
  lote: string;
  caducidad: Fecha | null;
  entradas: string;
  salidas: string;
  movimientos: MovimientoLote[];
}

/** `factora_core::certificado::EstadoCertificado`. */
export type EstadoCertificado =
  | { tipo: "futuro" }
  | { tipo: "vigente" }
  | { tipo: "caduca_pronto"; dias: number }
  | { tipo: "caducado" };

/** `factora_app::ResumenCertificado`: datos públicos del certificado y su situación hoy. */
export interface ResumenCertificado {
  huella: string;
  titular: string;
  nif_titular: string | null;
  entidad: string | null;
  nif_entidad: string | null;
  emisor: string;
  numero_serie: string;
  valido_desde: Fecha;
  valido_hasta: Fecha;
  autenticacion_cliente: boolean;
  estado: EstadoCertificado;
  clave_guardada: boolean;
}

/** `factora_core::envio_aeat::EntornoAeat`. Producción está bloqueada en esta versión. */
export type EntornoAeat = "pruebas" | "produccion";

export type EstadoEnvioAeat = "correcto" | "parcialmente_correcto" | "incorrecto";

export type EstadoRegistroAeat = "correcto" | "aceptado_con_errores" | "incorrecto";

/** `factora_core::envio_aeat::EnvioAeat`: un envío a la AEAT (de uno a mil registros). */
export interface EnvioAeat {
  id: number;
  entorno: EntornoAeat;
  fecha_hora: string;
  registros: number;
  /** `null` si no llegó respuesta (fallo de conexión). */
  estado: EstadoEnvioAeat | null;
  csv: string | null;
  /** Segundos que pidió esperar la AEAT antes del siguiente envío. */
  tiempo_espera: number;
  error: string | null;
}

/** `factora_core::envio_aeat::EstadoEnvioFiltro`: estado de un envío para filtrar «Envíos hechos». */
export type EstadoEnvioFiltro = "correcto" | "parcial" | "rechazado" | "sin_respuesta";

/** `factora_core::envio_aeat::FiltroEnvios`. */
export interface FiltroEnvios {
  entorno: EntornoAeat;
  estado: EstadoEnvioFiltro | null;
  limite: number | null;
  desplazamiento: number;
}

/** `factora_core::envio_aeat::PaginaEnvios`: una página y cuántos envíos cumplen el filtro. */
export interface PaginaEnvios {
  total: number;
  envios: EnvioAeat[];
}

/** `factora_core::verifactu::EstadoAeatFiltro`: lo que dice la AEAT de un registro (pendiente = sin enviar). */
export type EstadoAeatFiltro = "pendiente" | "aceptado" | "con_errores" | "rechazado";

/** `factora_core::verifactu::FiltroRegistros`. */
export interface FiltroRegistros {
  desde: string | null;
  hasta: string | null;
  /** Texto del número de factura o del importe. */
  texto: string | null;
  estado: EstadoAeatFiltro | null;
  entorno: EntornoAeat;
  limite: number | null;
  desplazamiento: number;
}

/** `factora_core::verifactu::PaginaRegistros`: los más recientes primero y el total que cumple el filtro. */
export interface PaginaRegistros {
  total: number;
  registros: RegistroFacturacion[];
  /** Lo que dijo la AEAT de los registros de la página; sin fila = pendiente. */
  situaciones: SituacionRegistro[];
}

/** `factora_core::envio_aeat::SituacionRegistro`: lo último que dijo la AEAT de un registro. */
export interface SituacionRegistro {
  registro_id: number;
  entorno: EntornoAeat;
  envio_id: number;
  estado: EstadoRegistroAeat;
  codigo_error: number | null;
  descripcion_error: string | null;
}

/** `factora_app::VistaPreviaEnvio`. */
export interface VistaPreviaEnvio {
  entorno: EntornoAeat;
  url: string;
  registros: number;
  /** Registros anteriores a Veri*factu, sin datos para enviar. */
  sin_datos: number;
  /** Segundos que faltan para poder enviar (0 = ya se puede). */
  espera: number;
  xml: string;
}

/** `factora_app::ResultadoEnvioAeat`. */
export interface ResultadoEnvioAeat {
  envio: EnvioAeat;
  situaciones: SituacionRegistro[];
  sin_datos: number;
}

/** `factora_core::declaracion::Apartado`: un dato de la declaración con el texto que lo describe. */
export interface ApartadoDeclaracion {
  clave: string;
  rotulo: string;
  valor: string;
}

/** `factora_core::declaracion::Declaracion`. */
export interface DeclaracionResponsable {
  titulo: string;
  apartados: ApartadoDeclaracion[];
  anexo: ApartadoDeclaracion[];
  /** Datos que el productor debe completar. */
  datos_pendientes: string[];
  /** Requisitos que el programa aún no cumple: mientras haya alguno no se debe firmar. */
  requisitos_pendientes: string[];
}

/** `factora_core::envio_aeat::DecisionEnvio`: qué toca hacer ahora con el envío automático. */
export type DecisionEnvio =
  | { tipo: "desactivado" }
  | { tipo: "al_dia" }
  | { tipo: "bloqueado"; motivo: string }
  | { tipo: "esperar"; segundos: number }
  | { tipo: "enviar" };

/** `factora_app::EstadoEnvioAutomatico`. */
export interface EstadoEnvioAutomatico {
  entorno: EntornoAeat;
  activado: boolean;
  /** Registros pendientes de remitir. */
  pendientes: number;
  decision: DecisionEnvio;
  /** Los últimos envíos han fallado: los siguientes irán marcados como incidencia técnica. */
  incidencia: boolean;
  ultimo_error: string | null;
  /** Registros que la AEAT rechazó o aceptó con errores y están por subsanar. */
  por_subsanar: number;
  /** Quien envía en nombre de la empresa, si tiene representante. */
  representante: RepresentanteAeat | null;
}

/** `factora_app::SituacionCertificado`: cómo está el certificado con el que enviaría una empresa. */
export type SituacionCertificado =
  | { tipo: "no_disponible" }
  | { tipo: "sin_certificado" }
  | { tipo: "no_encontrado" }
  | { tipo: "caducado" }
  | { tipo: "futuro" }
  | { tipo: "ajeno" }
  | { tipo: "sin_contrasena" }
  | { tipo: "caduca_pronto"; dias: number }
  | { tipo: "vigente" };

/** `factora_app::ResumenEnvioEmpresa`: una fila de «Todas las empresas». */
export interface ResumenEnvioEmpresa {
  codigo: string;
  nombre: string;
  nif: string;
  activado: boolean;
  pendientes: number;
  por_subsanar: number;
  incidencia: boolean;
  ultimo_error: string | null;
  /** `null` si no se pudo leer la empresa. */
  decision: DecisionEnvio | null;
  certificado: SituacionCertificado | null;
  titular_certificado: string | null;
  representante: RepresentanteAeat | null;
  ultima_respuesta: EnvioAeat | null;
  /** Algo requiere atención. */
  con_problemas: boolean;
  /** No se pudo leer la empresa. */
  error: string | null;
}

/** `factora_core::verifactu_xml::IdPersona` (enumeración con etiqueta externa). */
export type IdPersona = { nif: string } | { otro: { pais: string; tipo: string; id: string } };

/** `factora_core::verifactu_xml::Persona`. */
export interface PersonaRegistro {
  nombre: string;
  id: IdPersona;
}

/** `factora_app::RegistroConProblema`: un registro rechazado o aceptado con errores sin corregir. */
export interface RegistroConProblema {
  registro: RegistroFacturacion;
  situacion: SituacionRegistro;
  /** Se puede subsanar desde Factora. */
  subsanable: boolean;
  destinatarios: PersonaRegistro[];
  descripcion: string | null;
}

/** `factora_app::CorreccionRegistro`: lo que no se indique se queda como estaba. */
export interface CorreccionRegistro {
  descripcion: string | null;
  destinatario: PersonaRegistro | null;
}

/** `factora_core::certificado::ResumenCaducidades`: cuántos certificados piden atención hoy. */
export interface ResumenCaducidades {
  caducados: number;
  caducan_pronto: number;
  total: number;
}

/** `factora_app::UsoCertificado`: empresas que tienen elegido un certificado. */
export interface UsoCertificado {
  huella: string;
  empresas: ResumenEmpresa[];
}

export type SituacionFichero = "importado" | "ya_estaba" | "clave_incorrecta" | "ilegible";

/** `factora_app::ResultadoFichero`: qué pasó con un fichero de la carpeta. */
export interface ResultadoFichero {
  ruta: string;
  situacion: SituacionFichero;
  huella: string | null;
  titular: string | null;
  motivo: string | null;
}

/** `factora_app::InformeCarpeta`: informe final de importar una carpeta de certificados. */
export interface InformeCarpeta {
  importados: number;
  ya_estaban: number;
  clave_incorrecta: number;
  ilegibles: number;
  ficheros: ResultadoFichero[];
}

export type AccionEnBloque = "eliminar" | "olvidar_claves" | "comprobar";

/** `factora_app::ResultadoEnBloque`. */
export interface ResultadoEnBloque {
  accion: AccionEnBloque;
  correctos: number;
  omitidos: number;
  fallidos: { huella: string; titular: string; motivo: string }[];
}

// --- Varias empresas a la vez (gestoría) ---

/** Evento `avance-multiempresa` mientras avanza una operación sobre varias empresas. */
export interface AvanceMultiempresa {
  tarea: "copias" | "csv-empresas" | "factucont" | "impuestos" | "cierre" | "configuracion";
  hecho: number;
  total: number;
  /** «00001 · Nombre» de la empresa en curso; vacío al terminar. */
  empresa: string;
}

export interface ResultadoCopiaEmpresa {
  empresa: ResumenEmpresa;
  copia: InfoCopia | null;
  error: string | null;
}

export interface InformeCopiaMasiva {
  programada: boolean;
  empresas: ResultadoCopiaEmpresa[];
  correctas: number;
  fallidas: number;
  podadas: string[];
  errores_poda: string[];
}

export type FrecuenciaCopia = "diaria" | "semanal";

export interface AjustesCopias {
  activadas: boolean;
  frecuencia: FrecuenciaCopia;
  hora: number;
  conservar: number;
  ultima: string | null;
  ultima_correctas: number;
  ultima_fallidas: number;
}

export interface OpcionesEmpresasCsv {
  separador: string | null;
  codificacion: CodificacionCsv | null;
  columnas: string[] | null;
  ejercicio: number | null;
}

export type AccionEmpresaCsv = "nueva" | "duplicada" | "rechazada";

export interface FilaEmpresaCsv {
  linea: number;
  nombre: string;
  nif: string;
  codigo: string;
  accion: AccionEmpresaCsv;
  motivo: string;
}

export interface ResumenEmpresasCsv {
  filas: number;
  nuevas: number;
  duplicadas: number;
  rechazadas: number;
}

export interface VistaPreviaEmpresasCsv {
  codificacion: CodificacionCsv;
  separador: string;
  cabeceras: string[];
  columnas: string[];
  campos: CampoCsv[];
  filas: FilaEmpresaCsv[];
  problemas: FilaEmpresaCsv[];
  resumen: ResumenEmpresasCsv;
}

export interface InformeEmpresasCsv {
  resumen: ResumenEmpresasCsv;
  creadas: ResumenEmpresa[];
  problemas: FilaEmpresaCsv[];
}

export interface OpcionesImportacionMasiva {
  carpeta: string;
  /** Códigos de FactuCont; null = todas. */
  empresas: string[] | null;
  incluir_existentes: boolean;
}

export type EstadoImportacionEmpresa = "importada" | "saltada" | "fallida";

export interface ResultadoImportacionEmpresa {
  origen: EmpresaFactuCont;
  estado: EstadoImportacionEmpresa;
  empresa: ResumenEmpresa | null;
  cifras: { registros: number; omitidos: number; descuadres: number; avisos: number } | null;
  motivo: string;
}

export interface InformeImportacionMasiva {
  carpeta: string;
  empresas: ResultadoImportacionEmpresa[];
  importadas: number;
  saltadas: number;
  fallidas: number;
}

export interface ImpuestoTrimestre {
  modelo: "303" | "130" | "111" | "115";
  aplica: boolean;
  a_ingresar: Decimal;
  a_compensar: Decimal;
  a_devolver: Decimal;
  con_importe: boolean;
  guardado: boolean;
  nota: string;
}

export interface ImpuestosEmpresa {
  empresa: ResumenEmpresa;
  impuestos: ImpuestoTrimestre[];
  total_a_ingresar: Decimal;
  error: string | null;
}

export interface SolicitudImpuestos {
  ejercicio: number;
  periodo: "1T" | "2T" | "3T" | "4T";
  empresas: string[] | null;
}

export interface InformeImpuestos {
  periodo: { ejercicio: number; periodo: string };
  empresas: ImpuestosEmpresa[];
  con_importe: number;
  con_error: number;
}

export interface SolicitudCierre {
  ejercicio: number;
  empresas: string[];
  confirmar: boolean;
  avanzar_en_curso: boolean;
}

export type EstadoCierre = "archivable" | "archivado" | "ya_archivado" | "no_archivable" | "fallido";

export interface ResultadoCierreEmpresa {
  empresa: ResumenEmpresa;
  estado: EstadoCierre;
  motivo: string;
  copia: string | null;
}

export interface InformeCierre {
  ejercicio: number;
  simulado: boolean;
  empresas: ResultadoCierreEmpresa[];
  archivadas: number;
  fallidas: number;
}

export type ElementoConfiguracion =
  | "tipos_iva"
  | "epigrafes"
  | "formas_pago"
  | "familias"
  | "rutas"
  | "conceptos_bancarios"
  | "funcionamiento"
  | "textos";

export interface SolicitudCopiaConfiguracion {
  origen: string;
  destinos: string[];
  elementos: ElementoConfiguracion[];
  actualizar_formas_pago: boolean;
  confirmar: boolean;
}

export type EstadoCopiaConfiguracion = "cambiaria" | "aplicada" | "sin_cambios" | "fallida";

export interface ResultadoCopiaConfiguracion {
  empresa: ResumenEmpresa;
  estado: EstadoCopiaConfiguracion;
  cambios: { elemento: ElementoConfiguracion; detalle: string }[];
  error: string | null;
}

export interface InformeCopiaConfiguracion {
  origen: ResumenEmpresa;
  simulado: boolean;
  empresas: ResultadoCopiaConfiguracion[];
  aplicadas: number;
  sin_cambios: number;
  fallidas: number;
}
