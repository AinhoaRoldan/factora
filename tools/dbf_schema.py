"""Vuelca el esquema (y nº de registros) de ficheros DBF de FactuCont (._bf / .dbf)."""
import struct, sys, pathlib

def schema(path):
    b = pathlib.Path(path).read_bytes()
    nrec, hlen, rlen = struct.unpack_from("<IHH", b, 4)
    fields, off = [], 32
    while off < hlen - 1 and b[off] != 0x0D:
        name = b[off:off+11].split(b"\0")[0].decode("cp1252")
        ftype = chr(b[off+11]); flen = b[off+16]; fdec = b[off+17]
        fields.append((name, ftype, flen, fdec)); off += 32
    return b[0], nrec, rlen, fields

for p in sys.argv[1:]:
    ver, n, rlen, fields = schema(p)
    print(f"## {pathlib.Path(p).name}  (ver=0x{ver:02x}, registros={n}, long_reg={rlen})")
    for name, t, l, d in fields:
        print(f"  {name:<12} {t} {l}" + (f",{d}" if d else ""))
    print()
