// Presentación de decimales con formato español ("1.234,56"). El backend envía y recibe los
// decimales como texto con punto ("1234.56"); aquí solo se convierte entre ambas formas, sin
// redondear, para no perder los decimales con que el usuario escribió un precio.

const CANONICO = /^-?\d+(\.\d+)?$/;

/** Texto con punto decimal y sin separador de miles a formato español, con al menos `minimo` decimales. */
export function formatear(valor: string | null | undefined, minimo = 0, miles = true): string {
  if (valor === null || valor === undefined || valor === "") return "";
  if (!CANONICO.test(valor)) return valor;
  const negativo = valor.startsWith("-");
  const [entera, fraccion = ""] = (negativo ? valor.slice(1) : valor).split(".");
  const decimales = fraccion.padEnd(minimo, "0");
  const conMiles = miles ? entera.replace(/\B(?=(\d{3})+(?!\d))/g, ".") : entera;
  return `${negativo ? "-" : ""}${conMiles}${decimales ? `,${decimales}` : ""}`;
}

/**
 * Interpreta lo que escribe el usuario y lo devuelve con punto decimal, o `null` si no es un
 * número. Con coma, los puntos son separadores de miles ("1.234,5"); sin coma, un único punto es
 * la coma decimal del teclado numérico ("12.5") y varios, separadores de miles ("1.234.567").
 */
export function interpretar(entrada: string): string | null {
  let texto = entrada.replace(/\s/g, "");
  if (texto === "") return "";
  if (texto.includes(",")) {
    texto = texto.replace(/\./g, "").replace(",", ".");
  } else if ((texto.match(/\./g) ?? []).length > 1) {
    texto = texto.replace(/\./g, "");
  }
  if (texto.startsWith(".") || texto.startsWith("-.")) texto = texto.replace(".", "0.");
  return CANONICO.test(texto) ? texto : null;
}

/** Porcentaje para mostrar en listas: "21 %", "7,5 %". */
export function porcentaje(valor: string | null | undefined): string {
  return valor === null || valor === undefined || valor === "" ? "" : `${formatear(valor)} %`;
}

/** Importe en euros para mostrar en listas: "1.234,50 €". */
export function euros(valor: string | null | undefined): string {
  return valor === null || valor === undefined || valor === "" ? "" : `${formatear(valor, 2)} €`;
}
