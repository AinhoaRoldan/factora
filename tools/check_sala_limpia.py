"""Detecta secuencias de N palabras de las specs que aparecen literalmente en la ayuda original."""
import pathlib, re, sys

N = int(sys.argv[1])
def palabras(t): return re.findall(r"\w+", t.lower())
ayuda = set()
for p in pathlib.Path(sys.argv[2]).glob("*.txt"):
    w = palabras(p.read_text())
    ayuda.update(tuple(w[i:i+N]) for i in range(len(w) - N + 1))
total = 0
for p in sorted(pathlib.Path(sys.argv[3]).glob("*.md")):
    w = palabras(p.read_text())
    hits = {" ".join(w[i:i+N]) for i in range(len(w) - N + 1) if tuple(w[i:i+N]) in ayuda}
    total += len(hits)
    for h in sorted(hits)[:5]: print(f"{p.name}: {h}")
print("coincidencias totales:", total)
