// Formato español de números, importes y fechas. Los decimales viajan del backend como texto
// ("1234.5") y aquí se tratan como texto: nunca pasan por coma flotante.

/** Normaliza lo tecleado ("1.234,5", "1234.5", "-3,") a decimal canónico ("1234.5"), o `null`. */
export function leerDecimal(texto: string): string | null {
  let t = texto.trim().replace(/\s/g, "");
  if (t === "") return null;
  // Con coma, los puntos son separadores de miles; sin coma, el punto es el decimal (como en FactuCont).
  if (t.includes(",")) t = t.replace(/\./g, "").replace(",", ".");
  if (!/^[-+]?(\d+\.?\d*|\.\d+)$/.test(t)) return null;
  const negativo = t.startsWith("-");
  t = t.replace(/^[-+]/, "");
  let [entera, fraccion = ""] = t.split(".");
  entera = entera.replace(/^0+(?=\d)/, "") || "0";
  fraccion = fraccion.replace(/0+$/, "");
  const valor = fraccion ? `${entera}.${fraccion}` : entera;
  return negativo && valor !== "0" ? `-${valor}` : valor;
}

/** Agrupa los miles con punto (siempre, también en números de 4 cifras: 1.234). */
function agrupar(entera: string): string {
  return entera.replace(/\B(?=(\d{3})+(?!\d))/g, ".");
}

/**
 * Formatea un decimal canónico con coma decimal y miles con punto.
 * `decimales` fija los decimales (redondeando hacia arriba la mitad); sin él se conservan los que haya.
 */
export function formatearNumero(valor: string | null | undefined, decimales?: number): string {
  if (valor === null || valor === undefined || valor === "") return "";
  const canonico = leerDecimal(valor);
  if (canonico === null) return valor;
  const negativo = canonico.startsWith("-");
  let [entera, fraccion = ""] = canonico.replace("-", "").split(".");
  if (decimales !== undefined) {
    [entera, fraccion] = redondear(entera, fraccion, decimales);
  }
  const texto = agrupar(entera) + (fraccion ? `,${fraccion}` : "");
  return negativo && /[1-9]/.test(entera + fraccion) ? `-${texto}` : texto;
}

function redondear(entera: string, fraccion: string, decimales: number): [string, string] {
  if (fraccion.length <= decimales) return [entera, fraccion.padEnd(decimales, "0")];
  const subir = fraccion.charCodeAt(decimales) >= "5".charCodeAt(0);
  let digitos = (entera + fraccion.slice(0, decimales)).split("").map(Number);
  if (subir) {
    let i = digitos.length - 1;
    while (i >= 0 && digitos[i] === 9) digitos[i--] = 0;
    if (i < 0) digitos = [1, ...digitos];
    else digitos[i] += 1;
  }
  const texto = digitos.join("");
  const corte = texto.length - decimales;
  return [texto.slice(0, corte) || "0", texto.slice(corte)];
}

/** Importe en euros: "1.234,56 €". */
export function formatearImporte(valor: string | null | undefined): string {
  if (valor === null || valor === undefined || valor === "") return "";
  return `${formatearNumero(valor, 2)} €`;
}

/** Porcentaje sin decimales sobrantes: "21 %", "5,2 %". */
export function formatearPorcentaje(valor: string | null | undefined): string {
  if (valor === null || valor === undefined || valor === "") return "";
  return `${formatearNumero(valor)} %`;
}

/** Suma exacta de importes con hasta 2 decimales (para los totales de un listado). */
export function sumarImportes(valores: string[]): string {
  let centimos = 0n;
  for (const v of valores) {
    const canonico = leerDecimal(v);
    if (canonico === null) continue;
    const negativo = canonico.startsWith("-");
    const [entera, fraccion = ""] = canonico.replace("-", "").split(".");
    const c = BigInt(entera) * 100n + BigInt((fraccion + "00").slice(0, 2));
    centimos += negativo ? -c : c;
  }
  const negativo = centimos < 0n;
  const absoluto = negativo ? -centimos : centimos;
  const texto = `${absoluto / 100n}.${(absoluto % 100n).toString().padStart(2, "0")}`;
  return negativo ? `-${texto}` : texto;
}

/** Diferencia exacta a − b de importes (p. ej. el cambio en el mostrador). */
export function restarImportes(a: string, b: string): string {
  const negado = leerDecimal(b);
  if (negado === null) return sumarImportes([a]);
  return sumarImportes([a, negado.startsWith("-") ? negado.slice(1) : `-${negado}`]);
}

export function esCero(valor: string | null | undefined): boolean {
  const c = leerDecimal(valor ?? "");
  return c === null || c === "0";
}

export function esNegativo(valor: string | null | undefined): boolean {
  return (leerDecimal(valor ?? "") ?? "").startsWith("-");
}

// ---------------------------------------------------------------- fechas (ISO "aaaa-mm-dd")

export function fechaIso(fecha: Date): string {
  const m = String(fecha.getMonth() + 1).padStart(2, "0");
  const d = String(fecha.getDate()).padStart(2, "0");
  return `${fecha.getFullYear()}-${m}-${d}`;
}

export function deIso(iso: string): Date {
  const [a, m, d] = iso.split("-").map(Number);
  return new Date(a, m - 1, d);
}

/** Fecha de hoy del equipo (solo para proponer valores en la interfaz). */
export function hoyIso(): string {
  return fechaIso(new Date());
}

/** "20/10/2026". */
export function formatearFecha(iso: string | null | undefined): string {
  if (!iso) return "";
  const [a, m, d] = iso.split("-");
  return `${d}/${m}/${a}`;
}

/**
 * Interpreta una fecha tecleada como en FactuCont: `d/m/aaaa`, `d/m/aa`, `d/m` (año de
 * `referencia`) o `d` (mes y año de `referencia`). Separadores `/`, `.` o `-`; también seguida
 * (`0103`, `010326`, `01032026`). `null` si no es válida.
 */
export function leerFecha(texto: string, referencia: string = hoyIso()): string | null {
  const t = texto.trim();
  if (t === "") return null;
  const seguida = /^\d{4}$|^\d{6}$|^\d{8}$/.test(t);
  const partes = seguida ? [t.slice(0, 2), t.slice(2, 4), t.slice(4)].filter(Boolean) : t.split(/[/.-]/);
  if (partes.length > 3 || partes.some((p) => !/^\d{1,4}$/.test(p))) return null;
  const ref = deIso(referencia);
  const dia = Number(partes[0]);
  const mes = partes.length > 1 ? Number(partes[1]) : ref.getMonth() + 1;
  let anio = partes.length > 2 ? Number(partes[2]) : ref.getFullYear();
  if (partes.length > 2 && partes[2].length <= 2) anio += 2000;
  const fecha = new Date(anio, mes - 1, dia);
  if (fecha.getFullYear() !== anio || fecha.getMonth() !== mes - 1 || fecha.getDate() !== dia) return null;
  return fechaIso(fecha);
}

export function sumarDias(iso: string, dias: number): string {
  const f = deIso(iso);
  f.setDate(f.getDate() + dias);
  return fechaIso(f);
}

/** Suma meses conservando el día si existe (31/01 + 1 → 28/02). */
export function sumarMeses(iso: string, meses: number): string {
  const f = deIso(iso);
  const dia = f.getDate();
  f.setDate(1);
  f.setMonth(f.getMonth() + meses);
  const ultimo = new Date(f.getFullYear(), f.getMonth() + 1, 0).getDate();
  f.setDate(Math.min(dia, ultimo));
  return fechaIso(f);
}

/** "2026-03-01T10:05:00" → "01/03/2026 10:05". */
export function formatearFechaHora(iso: string): string {
  return `${formatearFecha(iso.slice(0, 10))} ${iso.slice(11, 16)}`.trim();
}

// ---------------------------------------------------------------- campos de importe y tamaños

/** Importe tecleado ("1.234,5", "-3,50", "12.5 €") → decimal canónico para el backend, o `null`. */
export function leerImporte(texto: string): string | null {
  return leerDecimal(texto.replace(/€/g, ""));
}

/** Decimal → como se escribe en un campo de importe, sin miles ("1234.5" → "1234,50"). */
export function importeEditable(valor: string): string {
  return formatearNumero(valor, 2).replace(/\./g, "");
}

/** Tamaño de un fichero: "512 B", "1,5 KB", "2,3 MB". */
export function formatearTamano(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1).replace(".", ",")} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1).replace(".", ",")} MB`;
}
