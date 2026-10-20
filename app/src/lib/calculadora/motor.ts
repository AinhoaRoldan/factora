// Motor de la calculadora: evalúa una expresión con + − × ÷ y paréntesis (aunque falte cerrarlos,
// como en FactuCont). Es una ayuda de escritorio: no calcula ninguna regla de negocio.

export type Operador = "+" | "-" | "*" | "/";
export type Elemento = { tipo: "num"; valor: number } | { tipo: "op"; op: Operador } | { tipo: "abre" } | { tipo: "cierra" };

const PRIORIDAD: Record<Operador, number> = { "+": 1, "-": 1, "*": 2, "/": 2 };

/** Quita el ruido de coma flotante (0,1 + 0,2 = 0,3). */
export function limpiar(valor: number): number {
  return Number(valor.toPrecision(15));
}

/** Resultado de la expresión, o `NaN` si no es válida (p. ej. división por cero). */
export function evaluar(elementos: Elemento[]): number {
  const salida: Elemento[] = [];
  const pila: Elemento[] = [];
  for (const e of elementos) {
    if (e.tipo === "num") salida.push(e);
    else if (e.tipo === "abre") pila.push(e);
    else if (e.tipo === "cierra") {
      while (pila.length && pila[pila.length - 1].tipo !== "abre") salida.push(pila.pop()!);
      pila.pop();
    } else {
      while (pila.length) {
        const cima = pila[pila.length - 1];
        if (cima.tipo !== "op" || PRIORIDAD[cima.op] < PRIORIDAD[e.op]) break;
        salida.push(pila.pop()!);
      }
      pila.push(e);
    }
  }
  // Los paréntesis sin cerrar se cierran solos.
  while (pila.length) {
    const e = pila.pop()!;
    if (e.tipo === "op") salida.push(e);
  }
  const valores: number[] = [];
  for (const e of salida) {
    if (e.tipo === "num") {
      valores.push(e.valor);
      continue;
    }
    if (e.tipo !== "op") continue;
    const b = valores.pop();
    const a = valores.pop();
    if (a === undefined || b === undefined) return Number.NaN;
    if (e.op === "/" && b === 0) return Number.NaN;
    valores.push(limpiar(e.op === "+" ? a + b : e.op === "-" ? a - b : e.op === "*" ? a * b : a / b));
  }
  return valores.length === 1 ? valores[0] : Number.NaN;
}

/** Número para la pantalla, con coma decimal y sin ceros sobrantes. */
export function mostrar(valor: number): string {
  if (!Number.isFinite(valor)) return "Error";
  return String(limpiar(valor)).replace(".", ",");
}

/** Texto de la pantalla ("-12,5") → número. */
export function leer(texto: string): number {
  const n = Number.parseFloat(texto.replace(",", "."));
  return Number.isFinite(n) ? n : 0;
}

export function simbolo(op: Operador): string {
  return { "+": "+", "-": "−", "*": "×", "/": "÷" }[op];
}

export function textoExpresion(elementos: Elemento[]): string {
  return elementos
    .map((e) => (e.tipo === "num" ? mostrar(e.valor) : e.tipo === "op" ? simbolo(e.op) : e.tipo === "abre" ? "(" : ")"))
    .join(" ");
}
