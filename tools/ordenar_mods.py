"""Ordena y quita duplicados en los bloques contiguos de líneas `mod x;` / `pub mod x;` / `pub use …;` de una línea."""
import re, sys
for ruta in sys.argv[1:]:
    lineas = open(ruta).read().split("\n")
    salida, bloque, tipo = [], [], None
    def volcar():
        global bloque
        vistos = []
        for l in bloque:
            if l not in vistos: vistos.append(l)
        salida.extend(sorted(vistos)); bloque.clear()
    for l in lineas:
        t = "mod" if re.match(r"^(pub )?mod \w+;$", l) else ("use" if re.match(r"^pub use [^{]*;$|^pub use .*\};$", l) else None)
        if t and (t == tipo or not bloque):
            bloque.append(l); tipo = t
        else:
            volcar(); tipo = t
            if t: bloque.append(l)
            else: salida.append(l)
    volcar()
    open(ruta, "w").write("\n".join(salida))
    print(ruta)
