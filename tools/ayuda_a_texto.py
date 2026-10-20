"""Convierte la ayuda CHM extraída en un .txt por sección de primer nivel del índice."""
import html, pathlib, re, sys

src, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
toc = (src / "toc.hhc").read_text(encoding="cp1252")

def texto(rel):
    p = src / rel.split("#")[0]
    if not p.exists():
        return ""
    t = p.read_text(encoding="cp1252", errors="replace")
    t = re.sub(r"(?is)<(script|style).*?</\1>", "", t)
    t = re.sub(r"(?i)<br\s*/?>|</p>|</li>|</tr>|</h\d>", "\n", t)
    t = re.sub(r"<[^>]+>", " ", t)
    t = html.unescape(t)
    return "\n".join(l.strip() for l in t.splitlines() if l.strip())

depth, seccion, n, vistos = 0, None, 0, set()
for m in re.finditer(r'<UL>|</UL>|<OBJECT[^>]*>(.*?)</OBJECT>', toc, re.I | re.S):
    tok = m.group(0)[:4].upper()
    if tok == "<UL>": depth += 1; continue
    if tok == "</UL": depth -= 1; continue
    nombre = re.search(r'name="Name" value="([^"]*)"', m.group(1), re.I)
    local = re.search(r'name="Local" value="([^"]*)"', m.group(1), re.I)
    nombre = html.unescape(nombre.group(1)) if nombre else "?"
    if depth == 1:
        n += 1
        slug = re.sub(r"[^a-z0-9]+", "-", nombre.lower().encode("ascii", "ignore").decode()).strip("-")
        seccion = (out / f"{n:02d}-{slug}.txt").open("w")
    if local and local.group(1) not in vistos:
        vistos.add(local.group(1))
        seccion.write(f"\n{'#' * depth} {nombre}\n{texto(local.group(1))}\n")
