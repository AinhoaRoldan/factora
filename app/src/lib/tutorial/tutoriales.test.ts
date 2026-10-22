import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { DefinicionTutorial } from "./tutorial.svelte";

// Cada paso de cada tutorial debe señalar algo que exista en la interfaz: si se renombra un campo
// o un botón, el tutorial se saltaría ese paso sin avisar.

const RAIZ = join(__dirname, "..");

function ficherosSvelte(carpeta: string): string[] {
  return readdirSync(carpeta, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? ficherosSvelte(join(carpeta, e.name)) : e.name.endsWith(".svelte") ? [join(carpeta, e.name)] : [],
  );
}

const fuente = ficherosSvelte(RAIZ)
  .map((f) => readFileSync(f, "utf8"))
  .join("\n");

/** Un id del DOM aparece en el código, literal o generado desde una plantilla
 * (`id="proveedor-{campo}"` + `texto("nombre", …)`). `control` limita a qué etiqueta pertenece. */
function existeId(id: string, control = "[\\w-]+"): boolean {
  if (new RegExp(`<(${control})[^>]*\\sid="${id}"`).test(fuente)) return true;
  // Ids con el prefijo de una propiedad (`id="{id}-titulo"` en Dialogo.svelte): vale si algún
  // componente da ese prefijo, con `id="prefijo"` o como valor por omisión (`id = "prefijo"`).
  const sufijo = id.match(/^(.+)-(titulo|descripcion)$/);
  if (sufijo && fuente.includes(`id="{id}-${sufijo[2]}"`)) {
    if (fuente.includes(`id="${sufijo[1]}"`) || fuente.includes(`id = "${sufijo[1]}"`)) return true;
  }
  return [...id.matchAll(/-/g)].some((m) => {
    const prefijo = id.slice(0, m.index! + 1);
    const resto = id.slice(m.index! + 1);
    return new RegExp(`<(${control})[^>]*\\sid="${prefijo}\\{`).test(fuente) && fuente.includes(`"${resto}"`);
  });
}

/** Lo que el selector exige encontrar en el código de los componentes. */
function requisitos(selector: string): { texto: string; cumple: boolean }[] {
  const ids = [
    ...[...selector.matchAll(/\[data-campo="([^"]+)"\]/g)].map((m) => m[1]),
    ...[...selector.matchAll(/#([\w-]+)/g)].map((m) => m[1]),
    ...[...selector.matchAll(/\[aria-labelledby="([^"]+)"\]/g)].map((m) => m[1]),
  ];
  const marcas = [...selector.matchAll(/\[data-tutorial="([^"]+)"\]/g)].map((m) => `data-tutorial="${m[1]}"`);
  return [
    ...ids.map((id) => ({ texto: `id="${id}"`, cumple: existeId(id) })),
    ...marcas.map((texto) => ({ texto, cumple: fuente.includes(texto) })),
  ];
}

const modulos = import.meta.glob<Record<string, unknown>>("../**/tutorial.ts", { eager: true });
const tutoriales = Object.entries(modulos).flatMap(([fichero, modulo]) =>
  Object.entries(modulo)
    .filter((e): e is [string, DefinicionTutorial] => typeof e[1] === "object" && e[1] !== null && "pasos" in e[1])
    .map(([nombre, definicion]) => ({ nombre: `${fichero} · ${nombre}`, definicion })),
);

describe("tutoriales", () => {
  it("hay al menos un tutorial registrado", () => {
    expect(tutoriales.length).toBeGreaterThan(0);
  });

  for (const { nombre, definicion } of tutoriales) {
    describe(nombre, () => {
      it("tiene título y pasos con texto", () => {
        expect(definicion.titulo).not.toBe("");
        expect(definicion.pasos.length).toBeGreaterThan(0);
        for (const paso of definicion.pasos) {
          expect(paso.titulo.trim(), JSON.stringify(paso)).not.toBe("");
          expect(paso.texto.trim(), paso.titulo).not.toBe("");
        }
      });

      it("cada paso señala elementos que existen", () => {
        for (const paso of definicion.pasos.filter((p) => p.elemento)) {
          for (const requisito of requisitos(paso.elemento!)) {
            expect(requisito.cumple, `${paso.titulo}: falta ${requisito.texto}`).toBe(true);
          }
        }
      });

      it("solo escribe en campos de texto", () => {
        for (const paso of definicion.pasos.filter((p) => p.escribir)) {
          const id = paso.elemento?.match(/data-campo="([^"]+)"/)?.[1];
          if (id) {
            // CampoDecimal, CampoImporte y CampoSugerencias pintan un <input id={id}> de texto.
            expect(existeId(id, "input|textarea|CampoDecimal|CampoImporte|CampoSugerencias|CampoNumero"), `${paso.titulo}: ${id} no es un campo de texto`).toBe(true);
          } else {
            expect(paso.elemento, `${paso.titulo}: escribir necesita un campo`).toMatch(/\b(input|textarea)$/);
          }
        }
      });
    });
  }

  it("la comprobación detecta un elemento inexistente", () => {
    expect(requisitos('[data-campo="no-existe"]').every((r) => r.cumple)).toBe(false);
    expect(existeId("proveedor-no_existe")).toBe(false);
  });
});
