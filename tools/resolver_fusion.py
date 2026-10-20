"""Resuelve los conflictos de un fichero: por defecto une ambos lados (HEAD y luego la rama);
con --especial N=fichero sustituye el conflicto N (desde 1) por el contenido de ese fichero."""
import re, sys
ruta = sys.argv[1]
especiales = dict(a.split("=", 1) for a in sys.argv[2:])
texto = open(ruta).read()
patron = re.compile(r"^<<<<<<< [^\n]*\n(.*?)^=======\n(.*?)^>>>>>>> [^\n]*\n", re.S | re.M)
contador = [0]
def resolver(m):
    contador[0] += 1
    n = str(contador[0])
    return open(especiales[n]).read() if n in especiales else m.group(1) + m.group(2)
texto = patron.sub(resolver, texto)
open(ruta, "w").write(texto)
print(f"{ruta}: {contador[0]} conflictos")
