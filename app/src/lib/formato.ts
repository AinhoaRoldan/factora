// Presentación de importes, fechas y tamaños (solo formato: los cálculos los hace el backend).

/** "1234.5" → "1.234,50" (siempre con separador de miles, también en 4 cifras). */
export function importe(valor: string | number | null | undefined): string {
  const numero = typeof valor === "number" ? valor : Number.parseFloat(valor ?? "");
  if (!Number.isFinite(numero)) return "";
  const [entero, decimales] = Math.abs(numero).toFixed(2).split(".");
  const miles = entero.replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  return `${numero < 0 && Number(entero + decimales) !== 0 ? "-" : ""}${miles},${decimales}`;
}

/** "1234.5" → "1.234,50 €". */
export function euros(valor: string | number | null | undefined): string {
  const texto = importe(valor);
  return texto ? `${texto} €` : "";
}

export function esNegativo(valor: string): boolean {
  return valor.trim().startsWith("-");
}

/** Importe tecleado ("1.234,5", "-3,50", "12.5") → texto decimal para el backend ("1234.5"). */
export function leerImporte(texto: string): string | null {
  let limpio = texto.trim().replace(/\s|€/g, "");
  if (!limpio) return null;
  // Con coma, los puntos son separadores de miles; sin coma, el punto es el decimal.
  if (limpio.includes(",")) limpio = limpio.replace(/\./g, "").replace(",", ".");
  return /^-?\d+(\.\d+)?$/.test(limpio) ? limpio : null;
}

/** Texto decimal → como se escribe en un campo ("1234.5" → "1234,50"). */
export function importeEditable(valor: string): string {
  const numero = Number.parseFloat(valor);
  return Number.isFinite(numero) ? numero.toFixed(2).replace(".", ",") : "";
}

/** "2026-03-01" → "01/03/2026". */
export function fecha(iso: string | null | undefined): string {
  if (!iso) return "";
  const [a, m, d] = iso.slice(0, 10).split("-");
  return `${d}/${m}/${a}`;
}

/** "2026-03-01T10:05:00" → "01/03/2026 10:05". */
export function fechaHora(iso: string): string {
  return `${fecha(iso)} ${iso.slice(11, 16)}`.trim();
}

/** Fecha local de hoy en ISO. */
export function hoy(): string {
  const d = new Date();
  return isoDe(d.getFullYear(), d.getMonth() + 1, d.getDate());
}

export function isoDe(anio: number, mes: number, dia: number): string {
  return `${anio}-${String(mes).padStart(2, "0")}-${String(dia).padStart(2, "0")}`;
}

/** "1/3/26", "01-03-2026", "1032026"… → ISO, o null si no es una fecha válida. */
export function leerFecha(texto: string, anioPorOmision = new Date().getFullYear()): string | null {
  const t = texto.trim();
  if (!t) return null;
  let partes = t.split(/[/.\-\s]+/).filter(Boolean);
  if (partes.length === 1 && /^\d{4}$|^\d{6}$|^\d{8}$/.test(t)) partes = [t.slice(0, 2), t.slice(2, 4), t.slice(4)].filter(Boolean);
  if (partes.length < 2 || partes.length > 3 || partes.some((p) => !/^\d+$/.test(p))) return null;
  const dia = Number(partes[0]);
  const mes = Number(partes[1]);
  let anio = partes[2] === undefined ? anioPorOmision : Number(partes[2]);
  if (partes[2] !== undefined && partes[2].length <= 2) anio += 2000;
  const d = new Date(anio, mes - 1, dia);
  if (d.getFullYear() !== anio || d.getMonth() !== mes - 1 || d.getDate() !== dia) return null;
  return isoDe(anio, mes, dia);
}

export function tamano(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1).replace(".", ",")} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1).replace(".", ",")} MB`;
}
