"""Vuelca los registros (no borrados) de ficheros DBF, campo=valor, omitiendo vacíos."""
import struct, sys, pathlib

for p in sys.argv[1:]:
    b = pathlib.Path(p).read_bytes()
    nrec, hlen, rlen = struct.unpack_from("<IHH", b, 4)
    fields, off = [], 32
    while b[off] != 0x0D:
        fields.append((b[off:off+11].split(b"\0")[0].decode("cp1252"), b[off+16])); off += 32
    print(f"## {pathlib.Path(p).name} ({nrec} registros)")
    for r in range(nrec):
        rec = b[hlen + r*rlen: hlen + (r+1)*rlen]
        if not rec: break
        pos, vals = 1, []
        for name, ln in fields:
            v = rec[pos:pos+ln].decode("cp1252").strip(); pos += ln
            if v: vals.append(f"{name}={v}")
        print(("  [BORRADO] " if rec[:1] == b"*" else "  ") + " | ".join(vals))
