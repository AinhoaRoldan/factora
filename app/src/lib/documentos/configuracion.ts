// Textos y opciones de presentación de cada tipo de documento. Las reglas (qué se puede emitir,
// convertir…) las decide el backend; aquí solo cómo se nombra cada cosa en pantalla.

import type { NombreIcono } from "../componentes/Icono.svelte";
import type { FormaPago, Situacion, TipoDocumento } from "../tipos";

export interface ConfigTipo {
  tipo: TipoDocumento;
  /** Ruta de su pantalla (#facturas…). */
  ruta: string;
  titulo: string;
  singular: string;
  /** "la" / "el" para componer frases. */
  articulo: "el" | "la";
  femenino: boolean;
  icono: NombreIcono;
  compra: boolean;
  /** Etiqueta del tercero. */
  tercero: string;
  /** Admite borrador (facturas y tiques). */
  borrador: boolean;
  /** Lleva control de cobros o pagos (columna y filtro de pendientes). */
  cobros: boolean;
  /** Texto de la columna S/F y del filtro de no convertidos. */
  sinConvertir?: string;
  /** Operación de FactuCont para convertirlos en lote. */
  facturar?: { titulo: string; destinos: TipoDocumento[] };
}

export const TIPOS: Record<TipoDocumento, ConfigTipo> = {
  presupuesto: {
    tipo: "presupuesto",
    ruta: "presupuestos",
    titulo: "Presupuestos",
    singular: "presupuesto",
    articulo: "el",
    femenino: false,
    icono: "presupuestos",
    compra: false,
    tercero: "Cliente",
    borrador: false,
    cobros: false,
    sinConvertir: "Sin aceptar",
    facturar: { titulo: "Facturar presupuestos", destinos: ["factura", "albaran"] },
  },
  albaran: {
    tipo: "albaran",
    ruta: "albaranes",
    titulo: "Albaranes",
    singular: "albarán",
    articulo: "el",
    femenino: false,
    icono: "albaranes",
    compra: false,
    tercero: "Cliente",
    borrador: false,
    cobros: true,
    sinConvertir: "Sin facturar",
    facturar: { titulo: "Facturar albaranes", destinos: ["factura"] },
  },
  factura: {
    tipo: "factura",
    ruta: "facturas",
    titulo: "Facturas",
    singular: "factura",
    articulo: "la",
    femenino: true,
    icono: "facturas",
    compra: false,
    tercero: "Cliente",
    borrador: true,
    cobros: true,
  },
  tique: {
    tipo: "tique",
    ruta: "tiques",
    titulo: "Tiques",
    singular: "tique",
    articulo: "el",
    femenino: false,
    icono: "mostrador",
    compra: false,
    tercero: "Cliente",
    borrador: true,
    cobros: true,
    sinConvertir: "Sin facturar",
    facturar: { titulo: "Facturar ventas en mostrador", destinos: ["factura"] },
  },
  gasto: {
    tipo: "gasto",
    ruta: "gastos",
    titulo: "Gastos",
    singular: "gasto",
    articulo: "el",
    femenino: false,
    icono: "gastos",
    compra: true,
    tercero: "Proveedor",
    borrador: false,
    cobros: true,
  },
  pedido_proveedor: {
    tipo: "pedido_proveedor",
    ruta: "pedidos",
    titulo: "Pedidos a proveedor",
    singular: "pedido",
    articulo: "el",
    femenino: false,
    icono: "pedidos",
    compra: true,
    tercero: "Proveedor",
    borrador: false,
    cobros: false,
    sinConvertir: "Sin facturar",
    facturar: { titulo: "Facturar pedidos", destinos: ["gasto"] },
  },
};

export const RUTAS_DOCUMENTOS: Record<string, TipoDocumento> = Object.fromEntries(
  Object.values(TIPOS).map((c) => [c.ruta, c.tipo]),
);

/** Número para mostrar, como `Documento::numero_visible` del backend: `[SERIE/]AANNNNN`. */
export function numeroVisible(serie: string, ejercicio: number, numero: number | null): string {
  if (numero === null) return "(borrador)";
  const base = `${String(ejercicio % 100).padStart(2, "0")}${String(numero).padStart(5, "0")}`;
  return serie ? `${serie}/${base}` : base;
}

/** Texto del chip de situación, concordado con el tipo ("Cobrada", "Pagado"…). */
export function textoSituacion(situacion: Situacion, config: ConfigTipo, convertido = false): string {
  const o = config.femenino ? "a" : "o";
  switch (situacion) {
    case "borrador":
      return "Borrador";
    case "emitido":
      if (convertido) return config.tipo === "presupuesto" ? "Aceptado" : `Facturad${o}`;
      return config.tipo === "presupuesto" || config.tipo === "pedido_proveedor" ? "Abierto" : `Emitid${o}`;
    case "pendiente":
      return "Pendiente";
    case "vencido":
      return `Vencid${o}`;
    case "cobrado":
      return config.compra ? `Pagad${o}` : `Cobrad${o}`;
    case "anulado":
      return `Anulad${o}`;
    case "rectificado":
      return `Rectificad${o}`;
  }
}

/**
 * Formas de pago habituales de FactuCont (Contado, 30, 60, 90 días, 30/60, 30/60/90, 4, 5, 6 meses).
 * Provisional: se sustituirá por el catálogo de formas de pago del módulo de maestros.
 */
export const FORMAS_PAGO: FormaPago[] = [
  { nombre: "Contado", vencimientos: [{ unidad: "dias", cantidad: 0 }] },
  { nombre: "30 días", vencimientos: [{ unidad: "meses", cantidad: 1 }] },
  { nombre: "60 días", vencimientos: [{ unidad: "meses", cantidad: 2 }] },
  { nombre: "90 días", vencimientos: [{ unidad: "meses", cantidad: 3 }] },
  { nombre: "30/60 días", vencimientos: [1, 2].map((cantidad) => ({ unidad: "meses" as const, cantidad })) },
  { nombre: "30/60/90 días", vencimientos: [1, 2, 3].map((cantidad) => ({ unidad: "meses" as const, cantidad })) },
  { nombre: "4 meses", vencimientos: [1, 2, 3, 4].map((cantidad) => ({ unidad: "meses" as const, cantidad })) },
  { nombre: "5 meses", vencimientos: [1, 2, 3, 4, 5].map((cantidad) => ({ unidad: "meses" as const, cantidad })) },
  { nombre: "6 meses", vencimientos: [1, 2, 3, 4, 5, 6].map((cantidad) => ({ unidad: "meses" as const, cantidad })) },
];

/** Medios de cobro al contado del mostrador. */
export const MEDIOS_MOSTRADOR: FormaPago[] = ["Efectivo", "Tarjeta", "Bizum", "Transferencia"].map((nombre) => ({
  nombre,
  vencimientos: [{ unidad: "dias", cantidad: 0 }],
}));
