// Único módulo que conoce los nombres de los comandos de Tauri.

import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type {
  Acciones,
  Agente,
  Apunte,
  Articulo,
  CambioPrecio,
  Cliente,
  CodigoBarras,
  Condiciones,
  Configuracion,
  Cuenta,
  CuentaConSaldo,
  DatosAgente,
  DatosApunte,
  DatosArticulo,
  DatosCliente,
  DatosCuenta,
  DatosDocumento,
  DatosEmpresa,
  DatosProveedor,
  Documento,
  EjercicioCerrado,
  ErrorApp,
  EstadoEjercicios,
  Extracto,
  Fecha,
  FiltroArticulos,
  FiltroDocumentos,
  FormaPago,
  FormaPagoGuardada,
  InfoCopia,
  InformeBorrado,
  InformeOptimizacion,
  Linea,
  Lista,
  ModificacionPrecios,
  OpcionesConversion,
  OpcionesRestauracion,
  OpcionesSvg,
  PropuestaTercero,
  Proveedor,
  RangoDocumentos,
  ResultadoEdicion,
  ResumenDocumento,
  ResumenEmpresa,
  Saldo,
  SeleccionArticulos,
  Simbologia,
  TipoDocumento,
  Totales,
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
  rutaImpreso: (impreso: T.Impreso, periodo: T.PeriodoFiscal) => llamar<string>("ruta_impreso_fiscal", { impreso, periodo }),
  /** PDF de un libro o del resumen de un modelo, escrito en `ruta`. */
  exportarImpreso: (impreso: T.Impreso, periodo: T.PeriodoFiscal, ruta: string) =>
    llamar<void>("exportar_impreso_fiscal", { impreso, periodo, ruta }),
  rutaFicheroModelo: (modelo: T.ModeloFichero, periodo: T.PeriodoFiscal) => llamar<string>("ruta_fichero_modelo", { modelo, periodo }),
  /** Fichero de presentación de la AEAT escrito en `ruta` (ISO-8859-1); devuelve registros y avisos. */
  exportarFicheroModelo: (modelo: T.ModeloFichero, periodo: T.PeriodoFiscal, opciones: T.OpcionesPresentacion, ruta: string) =>
    llamar<T.FicheroAeat>("exportar_fichero_modelo", { modelo, periodo, opciones, ruta }),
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
  /** Con `texto`, solo las cuentas que lo contienen en el nombre, el IBAN, el BIC o las notas. */
  listarCuentas: (texto: string | null = null) => llamar<CuentaConSaldo[]>("listar_cuentas_bancarias", { texto }),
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
  /** Con `texto`, solo los apuntes que lo contienen en el concepto, las notas o el importe. */
  extracto: (cuenta_id: number, desde: Fecha | null, hasta: Fecha | null, texto: string | null = null) =>
    llamar<Extracto>("extracto_cuenta", { cuenta_id, desde, hasta, texto }),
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

/** Almacén de certificados electrónicos, común a todas las empresas. */
export const certificados = {
  listar: () => llamar<T.ResumenCertificado[]>("listar_certificados"),
  /** Los que tienen como titular (persona o entidad) a la empresa abierta. */
  deEmpresa: () => llamar<T.ResumenCertificado[]>("certificados_empresa"),
  llaveroDisponible: () => llamar<boolean>("llavero_disponible"),
  importar: (ruta: string, clave: string, recordar: boolean) =>
    llamar<T.ResumenCertificado>("importar_certificado", { ruta, clave, recordar }),
  eliminar: (huella: string) => llamar<void>("eliminar_certificado", { huella }),
  /** Recuerda la contraseña en el llavero del sistema, o la olvida con `null`. */
  recordarClave: (huella: string, clave: string | null) =>
    llamar<T.ResumenCertificado>("recordar_clave_certificado", { huella, clave }),
  /** Abre la clave privada (con la contraseña dada o la recordada) y comprueba la vigencia. */
  comprobar: (huella: string, clave: string | null) => llamar<T.ResumenCertificado>("comprobar_certificado", { huella, clave }),
  /** Cuántos han caducado o caducan pronto (aviso permanente; no consulta el llavero). */
  resumenCaducidades: () => llamar<T.ResumenCaducidades>("resumen_caducidades_certificados"),
  /** Empresas que usan cada certificado. La primera vez (o al reconstruir) abre todas las empresas. */
  usos: (reconstruir = false) => llamar<T.UsoCertificado[]>("usos_certificados", { reconstruir }),
  /** Importa los .p12/.pfx de una carpeta probando una contraseña común. */
  importarCarpeta: (carpeta: string, clave: string, recordar: boolean) =>
    llamar<T.InformeCarpeta>("importar_carpeta_certificados", { carpeta, clave, recordar }),
  /** Eliminar, olvidar la contraseña o comprobar varios certificados a la vez. */
  enBloque: (accion: T.AccionEnBloque, huellas: string[]) => llamar<T.ResultadoEnBloque>("certificados_en_bloque", { accion, huellas }),
};

export const configuracion = {
  obtener: () => llamar<Configuracion>("obtener_configuracion"),
  actualizar: (configuracion: Configuracion) => llamar<Configuracion>("actualizar_configuracion", { configuracion }),
  restablecer: () => llamar<Configuracion>("restablecer_configuracion"),
  /** Albaranes sin facturar próximos al plazo legal (vacío si el aviso está desactivado). */
  avisoAlbaranes: () => llamar<T.AvisoAlbaranes>("aviso_albaranes"),
};

export const codigosBarras = {
  normalizar: (simbologia: Simbologia, codigo: string) =>
    llamar<CodigoBarras>("normalizar_codigo_barras", { simbologia, codigo }),
  svg: (simbologia: Simbologia, codigo: string, opciones?: Partial<OpcionesSvg>) =>
    llamar<string>("svg_codigo_barras", { simbologia, codigo, opciones: opciones ?? null }),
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
  propuestaProveedor: (proveedorId: number) => llamar<PropuestaTercero>("propuesta_proveedor", { proveedorId }),
  /** Línea con un artículo: `tarifa` 1 a 3 (ventas) o 0 (precio de compra). */
  propuestaLinea: (articuloId: number, tarifa: number, ivaIncluido: boolean) =>
    llamar<Linea>("propuesta_linea", { articuloId, tarifa, ivaIncluido }),
  calcularTotales: (lineas: Linea[], condiciones: Condiciones) =>
    llamar<Totales>("calcular_totales", { lineas, condiciones }),
};

export const importacion = {
  analizar: (carpeta: string) => llamar<T.AnalisisFactuCont>("analizar_factucont", { carpeta }),
  importar: (carpeta: string, empresa: string, codigoDestino: string | null) =>
    llamar<T.InformeImportacion>("importar_factucont", { carpeta, empresa, codigoDestino }),
  /** CSV en la empresa abierta: vista previa (no guarda nada) e importación con las mismas opciones. */
  analizarCsv: (ruta: string, opciones: T.OpcionesCsv) => llamar<T.VistaPreviaCsv>("analizar_csv", { ruta, opciones }),
  importarCsv: (ruta: string, opciones: T.OpcionesCsv) => llamar<T.InformeCsv>("importar_csv", { ruta, opciones }),
};

/** Operaciones sobre varias empresas a la vez (gestoría). Avisan de su avance con el evento `avance-multiempresa`. */
export const multiempresa = {
  copiarTodas: (empresas: string[] | null = null) => llamar<T.InformeCopiaMasiva>("copiar_todas_empresas", { empresas }),
  ajustesCopias: () => llamar<T.AjustesCopias>("ajustes_copias"),
  guardarAjustesCopias: (ajustes: T.AjustesCopias) => llamar<T.AjustesCopias>("guardar_ajustes_copias", { ajustes }),
  ejecutarCopiaProgramada: () => llamar<T.InformeCopiaMasiva>("ejecutar_copia_programada"),
  camposCsvEmpresas: () => llamar<T.CampoCsv[]>("campos_csv_empresas"),
  analizarCsvEmpresas: (ruta: string, opciones: T.OpcionesEmpresasCsv) =>
    llamar<T.VistaPreviaEmpresasCsv>("analizar_csv_empresas", { ruta, opciones }),
  importarCsvEmpresas: (ruta: string, opciones: T.OpcionesEmpresasCsv) =>
    llamar<T.InformeEmpresasCsv>("importar_csv_empresas", { ruta, opciones }),
  importarTodasFactuCont: (opciones: T.OpcionesImportacionMasiva) =>
    llamar<T.InformeImportacionMasiva>("importar_todas_factucont", { opciones }),
  impuestosPendientes: (solicitud: T.SolicitudImpuestos) => llamar<T.InformeImpuestos>("impuestos_pendientes", { solicitud }),
  cerrarEjercicio: (solicitud: T.SolicitudCierre) => llamar<T.InformeCierre>("cerrar_ejercicio_en_empresas", { solicitud }),
  copiarConfiguracion: (solicitud: T.SolicitudCopiaConfiguracion) =>
    llamar<T.InformeCopiaConfiguracion>("copiar_configuracion", { solicitud }),
};

export const impresion = {
  /** Genera el PDF (el backend decide original, copia o duplicado) y lo abre con el visor del sistema. */
  imprimir: (id: number, copias: number, abrir = true) => llamar<string>("imprimir_documento", { id, copias, abrir }),
  plantilla: (tipo: TipoDocumento) => llamar<string>("plantilla_impresion", { tipo }),
  guardarPlantilla: (tipo: TipoDocumento, contenido: string) => llamar<void>("guardar_plantilla_impresion", { tipo, contenido }),
  restablecerPlantilla: (tipo: TipoDocumento) => llamar<void>("restablecer_plantilla_impresion", { tipo }),
  /** PDF de prueba con la plantilla sin guardarla (documento `id` o de ejemplo), abierto en el visor. */
  vistaPrevia: (tipo: TipoDocumento, contenido: string, id: number | null) =>
    llamar<string>("vista_previa_plantilla", { tipo, contenido, id }),
  abrirFichero: (ruta: string) => llamar<void>("abrir_fichero", { ruta }),
};

export const informes = {
  catalogo: () => llamar<T.DescripcionInforme[]>("catalogo_informes"),
  generar: (solicitud: T.SolicitudInforme) => llamar<T.Informe>("generar_informe", { solicitud }),
  /** PDF o CSV según la extensión de `ruta`. */
  exportar: (solicitud: T.SolicitudInforme, ruta: string) => llamar<void>("exportar_informe", { solicitud, ruta }),
};

export const correo = {
  configuracion: () => llamar<T.ConfiguracionCorreo>("configuracion_correo"),
  configurar: (configuracion: T.ConfiguracionCorreo) => llamar<T.ConfiguracionCorreo>("configurar_correo", { configuracion }),
  /** Deja en la bandeja de salida el documento en PDF para su cliente (o para `para`). */
  enviarDocumento: (id: number, para: string[] | null) => llamar<T.MensajeCorreo>("enviar_documento_correo", { id, para }),
  redactar: (datos: T.DatosMensaje) => llamar<T.MensajeCorreo>("redactar_correo", { datos }),
  /** Con `texto`, solo los que lo contienen en un destinatario (para o copia) o en el asunto. */
  mensajes: (filtro: T.EstadoMensaje | null, texto: string | null = null) =>
    llamar<T.MensajeCorreo[]>("mensajes_correo", { filtro, texto }),
  enviarPendientes: () => llamar<T.ResultadoEnvio>("enviar_pendientes_correo"),
  borrar: (id: number) => llamar<void>("borrar_mensaje_correo", { id }),
  plantilla: (tipo: TipoDocumento) => llamar<T.PlantillaCorreo>("plantilla_correo", { tipo }),
  /** `null` vuelve a la plantilla incorporada. */
  guardarPlantilla: (tipo: TipoDocumento, plantilla: T.PlantillaCorreo | null) =>
    llamar<void>("guardar_plantilla_correo", { tipo, plantilla }),
};

export const verifactu = {
  registros: (desde: Fecha | null, hasta: Fecha | null) =>
    llamar<T.RegistroFacturacion[]>("registros_verifactu", { desde, hasta }),
  /** Una página de registros con filtro (lo resuelve la base de datos), los más recientes primero. */
  buscarRegistros: (filtro: T.FiltroRegistros) => llamar<T.PaginaRegistros>("buscar_registros_verifactu", { filtro }),
  /** Ids de los registros alterados (vacío = cadena íntegra). */
  verificar: () => llamar<number[]>("verificar_verifactu"),
  qr: (id: number) => llamar<T.QrVerifactu | null>("qr_verifactu", { id }),
  /** Qué se enviaría a la AEAT (sin enviar nada). */
  vistaPreviaEnvio: (entorno: T.EntornoAeat) => llamar<T.VistaPreviaEnvio>("vista_previa_envio_aeat", { entorno, limite: null }),
  /** Envía los pendientes. `clave` es la contraseña del certificado; sin ella, la recordada. */
  enviar: (entorno: T.EntornoAeat, clave: string | null) =>
    llamar<T.ResultadoEnvioAeat>("enviar_registros_aeat", { entorno, limite: null, clave }),
  envios: (entorno: T.EntornoAeat) => llamar<T.EnvioAeat[]>("envios_aeat", { entorno, limite: 50 }),
  /** «Envíos hechos»: una página filtrada por estado, el más reciente primero. */
  buscarEnvios: (filtro: T.FiltroEnvios) => llamar<T.PaginaEnvios>("buscar_envios_aeat", { filtro }),
  situaciones: (entorno: T.EntornoAeat) => llamar<T.SituacionRegistro[]>("situaciones_aeat", { entorno }),
  /** Registros rechazados o aceptados con errores que siguen sin corregir. */
  conProblemas: (entorno: T.EntornoAeat) => llamar<T.RegistroConProblema[]>("registros_con_problemas_aeat", { entorno }),
  /** Genera un registro nuevo que corrige el indicado (queda pendiente de enviar). */
  subsanar: (entorno: T.EntornoAeat, registroId: number, correccion: T.CorreccionRegistro) =>
    llamar<T.RegistroFacturacion>("subsanar_registro_aeat", { entorno, registroId, correccion }),
  /** Cómo va el envío automático (el aviso permanente lo consulta cada pocos segundos). */
  estadoAutomatico: () => llamar<T.EstadoEnvioAutomatico>("estado_envio_automatico"),
  /** Cómo va el envío de cada empresa (pantalla «Todas las empresas»); no envía nada. */
  todasEmpresas: () => llamar<T.ResumenEnvioEmpresa[]>("envio_todas_empresas"),
  declaracion: () => llamar<T.DeclaracionResponsable>("declaracion_responsable"),
  exportarDeclaracion: (ruta: string, formato: "pdf" | "txt") => llamar<void>("exportar_declaracion_responsable", { ruta, formato }),
};

export const remesas = {
  recibosPendientes: (filtro: T.FiltroRecibos) => llamar<T.ReciboPendiente[]>("recibos_pendientes", { filtro }),
  /** PDF de los recibos (no los cobra); devuelve la ruta del PDF. */
  imprimirRecibos: (plazos: T.RefRecibo[], abrir: boolean) => llamar<string>("imprimir_recibos", { plazos, abrir }),
  generar: (solicitud: T.SolicitudRemesa, ruta: string) => llamar<T.ResultadoRemesa>("generar_remesa", { solicitud, ruta }),
  listar: () => llamar<T.ResumenRemesa[]>("listar_remesas"),
  /** Remesa completa: recibos incluidos y XML. */
  obtener: (id: number) => llamar<T.Remesa>("obtener_remesa", { id }),
  guardarXml: (id: number, ruta: string) => llamar<void>("guardar_xml_remesa", { id, ruta }),
  deshacer: (id: number) => llamar<T.ResumenRemesa>("deshacer_remesa", { id }),
  identificadorAcreedor: (nif: string, sufijo: string) => llamar<string>("identificador_acreedor", { nif, sufijo }),
  recibosManuales: () => llamar<T.ReciboManualDetallado[]>("recibos_manuales"),
  crearReciboManual: (datos: T.DatosReciboManual) => llamar<T.ReciboManual>("crear_recibo_manual", { datos }),
  actualizarReciboManual: (id: number, datos: T.DatosReciboManual) =>
    llamar<T.ReciboManual>("actualizar_recibo_manual", { id, datos }),
  borrarReciboManual: (id: number) => llamar<void>("borrar_recibo_manual", { id }),
  /** Códigos de motivo SEPA con su descripción. */
  motivosDevolucion: () => llamar<[string, string][]>("motivos_devolucion"),
  devoluciones: () => llamar<T.DevolucionDetallada[]>("listar_devoluciones"),
  registrarDevolucion: (solicitud: T.SolicitudDevolucion) => llamar<T.Devolucion>("registrar_devolucion", { solicitud }),
  /** Lee el fichero del banco (pain.002 o camt.054); con `registrar` falso solo lo analiza. */
  importarDevoluciones: (ruta: string, registrar: boolean) =>
    llamar<T.ResultadoFicheroDevoluciones>("importar_devoluciones", { ruta, registrar }),
  anularDevolucion: (id: number) => llamar<void>("anular_devolucion", { id }),
};

export const etiquetas = {
  correspondencia: (solicitud: T.SolicitudCorrespondencia) =>
    llamar<T.EtiquetaCorrespondencia[]>("etiquetas_correspondencia", { solicitud }),
  articulos: (solicitud: T.SolicitudEtiquetasArticulos) =>
    llamar<T.EtiquetaArticuloElegida[]>("etiquetas_articulos", { solicitud }),
  imprimirCorrespondencia: (solicitud: T.SolicitudCorrespondencia, abrir: boolean) =>
    llamar<string>("imprimir_etiquetas_correspondencia", { solicitud, abrir }),
  imprimirArticulos: (solicitud: T.SolicitudEtiquetasArticulos, abrir: boolean) =>
    llamar<string>("imprimir_etiquetas_articulos", { solicitud, abrir }),
};

export const variantes = {
  configuracion: () => llamar<T.ConfiguracionVariantes>("obtener_configuracion_variantes"),
  configurar: (configuracion: T.ConfiguracionVariantes) =>
    llamar<T.ConfiguracionVariantes>("actualizar_configuracion_variantes", { configuracion }),
  delArticulo: (articuloId: number) => llamar<T.VariantesArticulo>("obtener_variantes_articulo", { articuloId }),
  guardarDelArticulo: (articuloId: number, variantes: T.VariantesArticulo) =>
    llamar<T.VariantesArticulo>("guardar_variantes_articulo", { articuloId, variantes }),
  existencias: (filtro: T.FiltroExistenciasVariantes) =>
    llamar<T.ExistenciaVariante[]>("existencias_variantes", { filtro }),
  componerCodigo: (articuloId: number, talla: string, color: string) =>
    llamar<string>("componer_codigo_variante", { articuloId, talla, color }),
  leerCodigo: (codigo: string) => llamar<T.LecturaCodigo | null>("leer_codigo_variante", { codigo }),
};

export const lotes = {
  /** Sin `activa`, consulta; con ella, la cambia. Devuelve si el artículo lleva trazabilidad. */
  trazabilidad: (articuloId: number, activa: boolean | null = null) =>
    llamar<boolean>("trazabilidad_articulo", { articuloId, activa }),
  listar: (articuloId: number | null) => llamar<T.ExistenciaLote[]>("listar_lotes", { articuloId }),
  guardar: (lote: T.LoteDefinido) => llamar<T.LoteDefinido>("guardar_lote", { lote }),
  borrar: (articuloId: number, lote: string) => llamar<void>("borrar_lote", { articuloId, lote }),
  siguiente: (articuloId: number) => llamar<string>("siguiente_lote", { articuloId }),
  /** Lotes con existencias del artículo por orden FEFO (los caducados, al final). */
  disponibles: (articuloId: number, documentoId: number | null = null) =>
    llamar<T.ExistenciaLote[]>("lotes_disponibles", { articuloId, documentoId }),
  caducidades: (hasta: T.Fecha | null, familia: string | null) =>
    llamar<T.ExistenciaLote[]>("caducidades_lotes", { hasta, familia }),
  trazar: (codigo: string, lote: string) => llamar<T.TrazaLote>("trazar_lote", { codigo, lote }),
};
