"""Resuelve conflictos de fusión conservando ambos lados (HEAD y luego la rama) en los ficheros dados.
Solo para conflictos aditivos (listas de módulos, registros); revisar el resultado."""
import re, sys
for ruta in sys.argv[1:]:
    texto = open(ruta).read()
    patron = re.compile(r"^<<<<<<< [^\n]*\n(.*?)^=======\n(.*?)^>>>>>>> [^\n]*\n", re.S | re.M)
    texto, n = patron.subn(lambda m: m.group(1) + m.group(2), texto)
    open(ruta, "w").write(texto)
    print(f"{ruta}: {n} conflictos resueltos")
