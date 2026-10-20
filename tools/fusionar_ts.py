"""Fusiona un módulo TypeScript de declaraciones exportadas (p. ej. tipos.ts, api.ts) a partir de
las versiones base (:1), nuestra (:2) y suya (:3) del índice de git. Une las declaraciones por nombre;
si un nombre cambió en ambos lados respecto a la base, informa del conflicto y conserva la nuestra
(o la suya si se pasa en --suyas)."""
import re, subprocess, sys

ruta = sys.argv[1]
suyas = set(sys.argv[2].split(",")) if len(sys.argv) > 2 else set()

def version(etapa):
    try:
        return subprocess.run(["git", "show", f":{etapa}:{ruta}"], capture_output=True, text=True, check=True).stdout
    except subprocess.CalledProcessError:
        return ""

def bloques(texto):
    """Lista de (nombre, texto) en orden; el preámbulo (imports…) tiene nombre None."""
    lineas = texto.split("\n")
    inicios = []
    for i, l in enumerate(lineas):
        if re.match(r"^export (default )?(interface|type|function|const|class|async function|let) ", l):
            j = i
            while j > 0 and (lineas[j - 1].startswith("//") or lineas[j - 1].startswith("/**") or lineas[j - 1].startswith(" *") or lineas[j - 1].startswith(" */")):
                j -= 1
            inicios.append(j)
    resultado = [(None, "\n".join(lineas[: inicios[0]] if inicios else lineas))]
    for k, ini in enumerate(inicios):
        fin = inicios[k + 1] if k + 1 < len(inicios) else len(lineas)
        trozo = "\n".join(lineas[ini:fin]).rstrip("\n")
        nombre = re.search(r"^export (?:default )?(?:interface|type|function|const|class|async function|let) (\w+)", trozo, re.M).group(1)
        resultado.append((nombre, trozo))
    return resultado

base = dict(bloques(version(1)))
nuestra = bloques(version(2))
suya = bloques(version(3))
dic_suya = dict(suya)
salida = [nuestra[0][1].rstrip("\n")]
vistos = set()
for nombre, trozo in nuestra[1:]:
    vistos.add(nombre)
    if nombre in dic_suya and dic_suya[nombre] != trozo:
        if base.get(nombre) == trozo or nombre in suyas:
            trozo = dic_suya[nombre]
        elif base.get(nombre) != dic_suya[nombre]:
            print(f"CONFLICTO {nombre}: cambiado en ambos lados; se conserva el nuestro", file=sys.stderr)
    salida.append(trozo)
for nombre, trozo in suya[1:]:
    if nombre not in vistos:
        salida.append(trozo)
open(ruta, "w").write("\n\n".join(salida) + "\n")
